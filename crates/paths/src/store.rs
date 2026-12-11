//! Writing MyXterm's own files (F-SEC-1): `sessions.toml`, `tunnels.toml`, `settings.toml`, `workspaces.toml`,
//! `last-session.toml` and `credentials.toml` all go through here, so the rules are written once.
//!
//! [`write_atomic`] / [`save_checked`]:
//! 1. Take the writers' lock: an in-process mutex plus an exclusive OS lock on `.<name>.lock` beside the file
//!    (bounded wait, [`LOCK_WAIT`]). The lock file holds no data and is never deleted (deleting it would let two
//!    writers lock two different files). A file system without locks (some USB sticks) is written without one.
//! 2. Remove temp files a crashed writer left behind (only while holding the lock, so never a live writer's).
//! 3. [`save_checked`] only: read the file and compare it with the [`Fingerprint`] of what this process loaded or
//!    last wrote. A difference means another MyXterm (or the user, by hand) changed it: the caller is handed the
//!    current bytes to merge or to refuse with a message. Nothing is ever overwritten silently.
//! 4. Write a new temp file in the same folder: a unique name created exclusively (`O_CREAT|O_EXCL`: a planted file
//!    or link at that name is never written through), mode 0600 on Unix; `fsync` it.
//! 5. Keep the previous file as `<name>.bak` (hard link, so no second full write; a copy, synced, where the file
//!    system has no hard links).
//! 6. Rename the temp file over the file (Windows: retried for about two seconds while another program holds the
//!    file open), then `fsync` the folder on Unix. After a crash at any point the file is either the old or the new
//!    version, never empty or torn.
//!
//! [`save_checked`] with a backup also keeps dated snapshots (APP-104). Before the first save of a UTC day, the file
//! as it is goes to `backups/<name>/<time>-<sha256>.<ext>` beside it: written to a temp file, read back and checked
//! against that SHA-256, then renamed into place. A file identical to the newest snapshot is not copied again, and
//! only the newest [`SNAPSHOTS_KEPT`] stay. [`snapshots`] lists the ones whose bytes still match their name. A
//! snapshot that fails (a full disk, a file where the folder should be) never stops the save: the `.bak` still
//! guards it. [`write_atomic`] files (the last session, environment labels) keep no snapshots.
//!
//! [`replace_damaged`] puts a good copy in place of a file that can't be read (APP-104 restore): under the writers'
//! lock, and only while the file is still damaged, the file is first kept as `<name>.damaged-<time>` beside it, then
//! replaced like any save. [`replace_keeping`] does the same for a copy chosen over a file that reads, keeping it as
//! `<name>.before-restore-<time>`.
//!
//! Limits: the `.bak` is one generation deep (it protects against a torn write, not a bad change two saves ago: the
//! snapshots are for that);
//! right after a backup, until the rename, `<name>` and `<name>.bak` are one file (a hard link), harmless since
//! nothing edits them in place. On Windows there is no folder flush: "durable" means after NTFS commits its
//! journal. A store file that is a link keeps its lock, temp and backup files beside the link's target, whose folder
//! is the user's own choice and is not narrowed.
//!
//! The folder is created 0700 on Unix, and an existing one that others can read is narrowed to 0700 (only a real
//! folder: a link is never followed for the chmod, F-SEC-5). A file that is a link (a dotfiles repository) is written
//! at its target, so the link stays.

use std::hash::{Hash, Hasher};
use std::io::{self, ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime};

/// How long a save waits for another MyXterm that is saving the same file.
pub const LOCK_WAIT: Duration = Duration::from_secs(5);
/// Largest store file read back for the change check (a 10,000-session file is a few MB).
pub const MAX_READ: u64 = 64 * 1024 * 1024;
/// A temp file older than this is a crash leftover even where the file system has no locks.
const STALE_UNLOCKED: Duration = Duration::from_secs(600);
/// Dated snapshots kept per store file (APP-104); MobaXterm keeps 16 versions of its settings too.
pub const SNAPSHOTS_KEPT: usize = 16;
/// The folder beside the store files that holds their snapshots, one subfolder per file.
pub const SNAPSHOTS_DIR: &str = "backups";

/// Serialises writers inside this process (an OS file lock may be per process on some systems).
static WRITERS: Mutex<()> = Mutex::new(());

/// What a store file looked like when this process last read or wrote it: missing, or its length and a hash of its
/// bytes. Compared before every save.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Fingerprint(Option<(u64, u64)>);

impl Fingerprint {
    /// The file does not exist.
    pub const MISSING: Fingerprint = Fingerprint(None);

    /// The fingerprint of `bytes` (`None` = no file).
    pub fn of(bytes: Option<&[u8]>) -> Fingerprint {
        Fingerprint(bytes.map(|b| {
            // `DefaultHasher::new()` is the same hasher every time within a process, which is all a comparison with
            // our own earlier read needs.
            let mut h = std::hash::DefaultHasher::new();
            b.hash(&mut h);
            (b.len() as u64, h.finish())
        }))
    }
}

/// What [`save_checked`] found on disk.
#[derive(Debug)]
pub enum OnDisk {
    /// The file is as this process last saw it.
    Unchanged,
    /// Someone else changed it since: its current bytes (`None` = it was deleted).
    Changed(Option<Vec<u8>>),
}

/// Reads `path` (at most [`MAX_READ`] bytes): `Ok(None)` when it does not exist.
pub fn read(path: &Path) -> io::Result<Option<Vec<u8>>> {
    match std::fs::File::open(path) {
        Ok(f) => {
            let mut v = Vec::new();
            f.take(MAX_READ + 1).read_to_end(&mut v)?;
            if v.len() as u64 > MAX_READ {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    format!("{} is larger than {MAX_READ} bytes", path.display()),
                ));
            }
            Ok(Some(v))
        }
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

/// [`read`] for loading a store at start: a missing file with a `<name>.bak` beside it is an error, not an empty
/// store. That is what an interrupted save leaves on a file system whose rename is not atomic (FAT/exFAT sticks),
/// and starting empty would let the next saves replace the only good copy.
pub fn read_for_load(path: &Path) -> io::Result<Option<Vec<u8>>> {
    let bytes = read(path)?;
    if bytes.is_none() {
        let bak = backup_path(path);
        if std::fs::symlink_metadata(&bak).is_ok() {
            return Err(io::Error::new(
                ErrorKind::NotFound,
                format!(
                    "{} is missing but its backup {} exists (an interrupted save?); nothing was changed. Rename the backup to {} to restore it, or delete it to start empty",
                    path.display(),
                    bak.display(),
                    path.file_name()
                        .map_or_else(String::new, |n| n.to_string_lossy().into_owned())
                ),
            ));
        }
    }
    Ok(bytes)
}

/// `<name>.bak` beside `path`.
pub fn backup_path(path: &Path) -> PathBuf {
    let mut n = path.file_name().unwrap_or_default().to_os_string();
    n.push(".bak");
    path.with_file_name(n)
}

/// Writes `bytes` to `path` atomically and durably (steps 1, 2, 4–6 above), keeping the previous file as
/// `<name>.bak` when `backup` is set. No change check: for files only this process writes (the last session).
pub fn write_atomic(path: &Path, bytes: &[u8], backup: bool) -> io::Result<()> {
    let path = resolve(path)?;
    let _lock = WriteLock::acquire(&path)?;
    write_locked(&path, bytes, backup, false, &mut |_| {})
}

/// Saves `path` if it still matches `expected` (steps 1–6 above). `produce` gets [`OnDisk::Unchanged`] or the
/// changed bytes and returns what to write (its own state, a merge of both, or an error that refuses the save:
/// nothing is written then). Returns the fingerprint of what was written, for the next save. With `backup`, also the
/// day's snapshot (module notes).
pub fn save_checked<E: From<io::Error>>(
    path: &Path,
    expected: Fingerprint,
    backup: bool,
    produce: impl FnOnce(OnDisk) -> Result<Vec<u8>, E>,
) -> Result<Fingerprint, E> {
    let path = resolve(path)?;
    let _lock = WriteLock::acquire(&path)?;
    let current = read(&path)?;
    let disk = if Fingerprint::of(current.as_deref()) == expected {
        OnDisk::Unchanged
    } else {
        OnDisk::Changed(current)
    };
    let bytes = produce(disk)?;
    write_locked(&path, &bytes, backup, backup, &mut |_| {})?;
    Ok(Fingerprint::of(Some(&bytes)))
}

/// Creates `dir` (and missing parents) 0700 on Unix; an existing real folder that group or others can read is
/// narrowed to 0700. A link is used as it is (never chmod'ed through). Errors narrowing are ignored (a folder owned
/// by someone else, or a file system without modes): the write itself reports what matters.
pub fn ensure_private_dir(dir: &Path) -> io::Result<()> {
    match std::fs::symlink_metadata(dir) {
        Ok(m) if m.is_dir() => {
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                if m.permissions().mode() & 0o077 != 0 {
                    let _ = std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700));
                }
            }
            Ok(())
        }
        Ok(m) if m.file_type().is_symlink() => {
            if std::fs::metadata(dir)?.is_dir() {
                Ok(())
            } else {
                Err(io::Error::new(
                    ErrorKind::NotADirectory,
                    format!("{} is not a folder", dir.display()),
                ))
            }
        }
        Ok(_) => Err(io::Error::new(
            ErrorKind::NotADirectory,
            format!("{} is not a folder", dir.display()),
        )),
        Err(e) if e.kind() == ErrorKind::NotFound => {
            let mut b = std::fs::DirBuilder::new();
            b.recursive(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::DirBuilderExt;
                b.mode(0o700);
            }
            b.create(dir)
        }
        Err(e) => Err(e),
    }
}

/// The file a write goes to: `path`, or its target when `path` is a link (the link stays).
fn resolve(path: &Path) -> io::Result<PathBuf> {
    let dir = parent(path);
    ensure_private_dir(dir)?;
    match std::fs::symlink_metadata(path) {
        Ok(m) if m.file_type().is_symlink() => std::fs::canonicalize(path),
        Ok(m) if m.is_dir() => Err(io::Error::new(
            ErrorKind::IsADirectory,
            format!("{} is a folder", path.display()),
        )),
        _ => Ok(path.to_path_buf()),
    }
}

fn parent(path: &Path) -> &Path {
    match path.parent() {
        Some(d) if !d.as_os_str().is_empty() => d,
        _ => Path::new("."),
    }
}

fn file_name(path: &Path) -> io::Result<String> {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .ok_or_else(|| io::Error::new(ErrorKind::InvalidInput, "a store path needs a file name"))
}

/// Prefix of the temp files of `name` (`.sessions.toml.tmp-`), recognisable when a crash leaves one behind.
fn temp_prefix(name: &str) -> String {
    format!(".{name}.tmp-")
}

/// The steps of a write, for the crash tests.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(not(test), allow(dead_code))]
enum Step {
    /// The temp file is written and synced; nothing else changed.
    TempWritten,
    /// The backup is in place; the file itself is still the old one.
    BackupMade,
    /// The file has been replaced; the folder is not synced yet.
    Renamed,
}

fn write_locked(
    path: &Path,
    bytes: &[u8],
    backup: bool,
    snapshot: bool,
    at: &mut dyn FnMut(Step),
) -> io::Result<()> {
    let dir = parent(path);
    let name = file_name(path)?;
    if snapshot {
        // Never fatal (module notes): the `.bak` below still guards this write.
        let _ = snapshot_at(path, SystemTime::now());
    }
    let (tmp, mut f) = create_temp(dir, &name)?;
    let r = f.write_all(bytes).and_then(|()| f.sync_all());
    drop(f); // closed before the rename (Windows can't rename an open file)
    if let Err(e) = r {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    at(Step::TempWritten);
    if backup && let Err(e) = make_backup(path, dir, &name) {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    at(Step::BackupMade);
    if let Err(e) = rename_replacing(&tmp, path) {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    at(Step::Renamed);
    sync_dir(dir);
    Ok(())
}

/// A new, empty, private temp file in `dir` with a name no one else uses.
fn create_temp(dir: &Path, name: &str) -> io::Result<(PathBuf, std::fs::File)> {
    use std::sync::atomic::{AtomicU64, Ordering};
    static N: AtomicU64 = AtomicU64::new(0);
    let nanos = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|d| d.subsec_nanos())
        .unwrap_or(0);
    for _ in 0..100 {
        let tmp = dir.join(format!(
            "{}{}-{nanos:08x}-{}",
            temp_prefix(name),
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        let mut o = std::fs::OpenOptions::new();
        o.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            o.mode(0o600);
        }
        match o.open(&tmp) {
            Ok(f) => return Ok((tmp, f)),
            Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(io::Error::new(
        ErrorKind::AlreadyExists,
        "no free temporary file name",
    ))
}

/// `<name>.bak` = the current file (if there is one), made durable before the file is replaced.
fn make_backup(path: &Path, dir: &Path, name: &str) -> io::Result<()> {
    match std::fs::symlink_metadata(path) {
        Ok(m) if m.is_file() => {}
        Ok(_) => return Ok(()),
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e),
    }
    keep_copy(path, dir, name, &backup_path(path))
}

/// `dest` = the file `path` as it is now (a hard link, else a synced copy), private, made durable before `path` is
/// replaced. `dir` and `name` are `path`'s folder and file name (for the temp file).
fn keep_copy(path: &Path, dir: &Path, name: &str, dest: &Path) -> io::Result<()> {
    let (tmp, f) = create_temp(dir, name)?;
    drop(f);
    // A hard link shares the old file's data: no second full write. The temp name is ours, so remove and link.
    let linked = std::fs::remove_file(&tmp).and_then(|()| std::fs::hard_link(path, &tmp));
    let made = match linked {
        Ok(()) => Ok(()),
        // No hard links here (FAT/exFAT sticks): a synced copy.
        Err(_) => (|| {
            let mut o = std::fs::OpenOptions::new();
            o.write(true).create_new(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                o.mode(0o600);
            }
            let mut out = o.open(&tmp)?;
            let mut src = std::fs::File::open(path)?;
            io::copy(&mut src, &mut out)?;
            out.sync_all()
        })(),
    }
    .and_then(|()| rename_replacing(&tmp, dest));
    // Also on success: when `dest` already is a link to the same file (a crash right after an earlier backup),
    // POSIX rename does nothing and leaves the temp name in place.
    let _ = std::fs::remove_file(&tmp);
    made?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        // The link carries the old file's mode (0644 from before F-SEC-1); it is about to be the copy only.
        let _ = std::fs::set_permissions(dest, std::fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

/// Puts `bytes` in place of `path` while `damaged` says the file there can't be used (APP-104 restore): under the
/// writers' lock, the file is read and checked again, kept as `<name>.damaged-<UTC time>` beside it (never deleted;
/// `-2`, `-3`… when that name is taken), then replaced as every save is (temp file, sync, rename; the `.bak` and the
/// snapshots stay as they were). A missing file, or one `damaged` accepts by now, is refused and nothing changes.
/// Returns where the damaged file was kept.
pub fn replace_damaged(
    path: &Path,
    bytes: &[u8],
    damaged: impl FnOnce(&[u8]) -> bool,
) -> io::Result<PathBuf> {
    replace_aside(path, bytes, "damaged", damaged)
}

/// Puts `bytes` in place of `path` whatever the file there holds (APP-104 restore of a chosen copy): under the
/// writers' lock, the file as it is now is kept as `<name>.before-restore-<UTC time>` beside it (never deleted), then
/// replaced as [`replace_damaged`] does. A missing file is refused and nothing changes. Returns where the previous
/// file was kept.
pub fn replace_keeping(path: &Path, bytes: &[u8]) -> io::Result<PathBuf> {
    replace_aside(path, bytes, "before-restore", |_| true)
}

/// [`replace_damaged`] and [`replace_keeping`]: the file is kept as `<name>.<what>-<UTC time>` when `allowed` accepts
/// its bytes, then replaced.
fn replace_aside(
    path: &Path,
    bytes: &[u8],
    what: &str,
    allowed: impl FnOnce(&[u8]) -> bool,
) -> io::Result<PathBuf> {
    let path = resolve(path)?;
    let _lock = WriteLock::acquire(&path)?;
    let refused = |why: &str| {
        io::Error::new(
            ErrorKind::InvalidInput,
            format!("{} {why}; nothing was changed", path.display()),
        )
    };
    match std::fs::symlink_metadata(&path) {
        Ok(m) if m.is_file() => {}
        Ok(_) => return Err(refused("is not a file")),
        Err(e) if e.kind() == ErrorKind::NotFound => return Err(refused("is missing")),
        Err(e) => return Err(e),
    }
    let current = read(&path)?.ok_or_else(|| refused("is missing"))?;
    if !allowed(&current) {
        return Err(refused("can be read now"));
    }
    let dir = parent(&path);
    let name = file_name(&path)?;
    let aside = free_aside(&path, what, SystemTime::now());
    keep_copy(&path, dir, &name, &aside)?;
    write_locked(&path, bytes, false, false, &mut |_| {})?;
    Ok(aside)
}

/// `<name>.<what>-<UTC time>` beside `path`, with `-2`, `-3`… when that name is taken.
fn free_aside(path: &Path, what: &str, now: SystemTime) -> PathBuf {
    let stem = format!(
        "{}.{what}-{}",
        path.file_name().unwrap_or_default().to_string_lossy(),
        utc_stamp(now)
    );
    let mut p = path.with_file_name(&stem);
    let mut n = 2;
    while std::fs::symlink_metadata(&p).is_ok() {
        p = path.with_file_name(format!("{stem}-{n}"));
        n += 1;
    }
    p
}

/// A store file's snapshot (APP-104) whose bytes matched the SHA-256 in its name when it was listed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    pub path: PathBuf,
    /// When it was taken, UTC, as in its name (`20261207T170203Z`).
    pub stamp: String,
    pub taken: SystemTime,
    /// SHA-256 of its bytes, lower-case hex.
    pub sha256: String,
    pub len: u64,
}

/// `backups/<name>` beside `path`: where the snapshots of `path` are.
pub fn snapshot_dir(path: &Path) -> io::Result<PathBuf> {
    Ok(parent(path).join(SNAPSHOTS_DIR).join(file_name(path)?))
}

/// The snapshots of the store file `path`, newest first, each read and checked against the SHA-256 in its name: a
/// damaged, cut or edited one is left out, as is anything else in the folder. Reads every snapshot, so call it off
/// the UI thread. A file that is a link has its snapshots beside its target, as its writes do.
pub fn snapshots(path: &Path) -> io::Result<Vec<Snapshot>> {
    let path = match std::fs::symlink_metadata(path) {
        Ok(m) if m.file_type().is_symlink() => std::fs::canonicalize(path)?,
        _ => path.to_path_buf(),
    };
    let mut out = Vec::new();
    for (stamp, sha256, p) in snapshot_files(&snapshot_dir(&path)?)? {
        let (Ok(Some(b)), Some(taken)) = (read(&p), parse_utc_stamp(&stamp)) else {
            continue;
        };
        if sha256_hex(&b) == sha256 {
            out.push(Snapshot {
                path: p,
                stamp,
                taken,
                sha256,
                len: b.len() as u64,
            });
        }
    }
    Ok(out)
}

/// The bytes of `s`, checked once more against its SHA-256 (the file may have changed since it was listed).
pub fn read_snapshot(s: &Snapshot) -> io::Result<Vec<u8>> {
    match read(&s.path)? {
        Some(b) if sha256_hex(&b) == s.sha256 => Ok(b),
        Some(_) => Err(io::Error::new(
            ErrorKind::InvalidData,
            format!(
                "{} is damaged: its bytes don't match its checksum",
                s.path.display()
            ),
        )),
        None => Err(io::Error::new(
            ErrorKind::NotFound,
            format!("{} is gone", s.path.display()),
        )),
    }
}

/// Before `path` is replaced: a snapshot of it as it is now, unless one was taken this UTC day or the newest one has
/// the same bytes; then only the newest [`SNAPSHOTS_KEPT`] stay. Returns the new snapshot, `None` when none was due.
/// `now` is a parameter for the tests.
fn snapshot_at(path: &Path, now: SystemTime) -> io::Result<Option<PathBuf>> {
    match std::fs::symlink_metadata(path) {
        Ok(m) if m.is_file() => {}
        Ok(_) => return Ok(None),
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    }
    let name = file_name(path)?;
    let dir = snapshot_dir(path)?;
    let stamp = utc_stamp(now);
    let newest = snapshot_files(&dir)?.into_iter().next();
    // Listed names are checked stamps (ASCII): the first 8 bytes are the day.
    if newest
        .as_ref()
        .is_some_and(|(s, _, _)| s[..8] == stamp[..8])
    {
        return Ok(None);
    }
    let Some(bytes) = read(path)? else {
        return Ok(None);
    };
    let sha256 = sha256_hex(&bytes);
    if newest.is_some_and(|(_, h, _)| h == sha256) {
        return Ok(None);
    }
    ensure_private_dir(parent(&dir))?;
    ensure_private_dir(&dir)?;
    clean_stale(&dir, &name, false);
    let (tmp, mut f) = create_temp(&dir, &name)?;
    let written = f.write_all(&bytes).and_then(|()| f.sync_all());
    drop(f);
    // Kept only if what reached the disk reads back with the checksum its name will carry.
    let checked = written.and_then(|()| match read(&tmp)? {
        Some(b) if sha256_hex(&b) == sha256 => Ok(()),
        _ => Err(io::Error::new(
            ErrorKind::InvalidData,
            format!("the snapshot of {name} didn't read back the same"),
        )),
    });
    let ext = Path::new(&name)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("snap");
    let target = dir.join(format!("{stamp}-{sha256}.{ext}"));
    if let Err(e) = checked.and_then(|()| rename_replacing(&tmp, &target)) {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    sync_dir(&dir);
    if let Ok(all) = snapshot_files(&dir) {
        for (_, _, old) in all.into_iter().skip(SNAPSHOTS_KEPT) {
            let _ = std::fs::remove_file(old);
        }
    }
    Ok(Some(target))
}

/// The snapshot files in `dir` by name (`<stamp>-<sha256>.<ext>`, not read), newest first; a missing folder has
/// none. Temp files, links, folders and other names are not snapshots.
fn snapshot_files(dir: &Path) -> io::Result<Vec<(String, String, PathBuf)>> {
    let entries = match std::fs::read_dir(dir) {
        Ok(e) => e,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e),
    };
    let mut v: Vec<(String, String, PathBuf)> = entries
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
        .filter_map(|e| {
            let (stamp, sha256) = parse_snapshot_name(e.file_name().to_str()?)?;
            Some((stamp, sha256, e.path()))
        })
        .collect();
    v.sort();
    v.reverse();
    Ok(v)
}

/// `(stamp, sha256)` of a snapshot's file name; `None` for any other name.
fn parse_snapshot_name(n: &str) -> Option<(String, String)> {
    let (stem, _ext) = n.rsplit_once('.')?;
    let (stamp, sha256) = stem.split_once('-')?;
    let hex = sha256.len() == 64
        && sha256
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
    (hex && parse_utc_stamp(stamp).is_some()).then(|| (stamp.to_string(), sha256.to_string()))
}

fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::Digest;
    sha2::Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// `20261207T170203Z`: the UTC time `t`, to the second (before 1970: the epoch).
fn utc_stamp(t: SystemTime) -> String {
    let secs = t
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let (y, m, d) = civil_from_days((secs / 86_400) as i64);
    let s = secs % 86_400;
    format!(
        "{y:04}{m:02}{d:02}T{:02}{:02}{:02}Z",
        s / 3_600,
        s % 3_600 / 60,
        s % 60
    )
}

/// The time a [`utc_stamp`] stands for; `None` for anything that isn't exactly such a stamp.
fn parse_utc_stamp(s: &str) -> Option<SystemTime> {
    if s.len() != 16 || !s.is_ascii() {
        return None;
    }
    let n = |r: std::ops::Range<usize>| s[r].parse::<u64>().ok();
    let (y, mo, d) = (n(0..4)?, n(4..6)?, n(6..8)?);
    let (h, mi, se) = (n(9..11)?, n(11..13)?, n(13..15)?);
    if !(1..=12).contains(&mo) || !(1..=31).contains(&d) || h > 23 || mi > 59 || se > 59 {
        return None;
    }
    let days = u64::try_from(days_from_civil(y as i64, mo as u32, d as u32)).ok()?;
    let t = SystemTime::UNIX_EPOCH.checked_add(Duration::from_secs(
        days * 86_400 + h * 3_600 + mi * 60 + se,
    ))?;
    // Only the canonical form: no `+`, no 30 February, `T` and `Z` in their places.
    (utc_stamp(t) == s).then_some(t)
}

/// Days since 1970-01-01 to (year, month, day), proleptic Gregorian (Howard Hinnant's `civil_from_days`).
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400;
    (if month <= 2 { y + 1 } else { y }, month as u32, d)
}

/// The inverse of [`civil_from_days`] (Howard Hinnant's `days_from_civil`).
fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let mp = i64::from(if m > 2 { m - 3 } else { m + 9 });
    let doy = (153 * mp + 2) / 5 + i64::from(d) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Removes temp files of `name` a crashed writer left. Called with the lock held, so none of them is live; where
/// there is no lock, only old ones go.
fn clean_stale(dir: &Path, name: &str, locked: bool) {
    let prefix = temp_prefix(name);
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for e in entries.flatten() {
        if !e.file_name().to_string_lossy().starts_with(&prefix) {
            continue;
        }
        let Ok(m) = e.metadata() else { continue };
        if !m.is_file() {
            continue;
        }
        let old = m
            .modified()
            .ok()
            .and_then(|t| t.elapsed().ok())
            .is_some_and(|age| age > STALE_UNLOCKED);
        if locked || old {
            let _ = std::fs::remove_file(e.path());
        }
    }
}

#[cfg(unix)]
fn sync_dir(dir: &Path) {
    // The rename has happened; a failed folder sync only means a crash right now might bring the previous file
    // back, never a torn one.
    if let Ok(d) = std::fs::File::open(dir) {
        let _ = d.sync_all();
    }
}

#[cfg(not(unix))]
fn sync_dir(_dir: &Path) {}

/// Atomic rename over an existing file. On Windows a reader holding the target open without delete sharing makes
/// it fail with a sharing or access error: retried for about two seconds, then reported.
#[cfg(windows)]
fn rename_replacing(from: &Path, to: &Path) -> io::Result<()> {
    const ACCESS_DENIED: i32 = 5;
    const SHARING_VIOLATION: i32 = 32;
    const LOCK_VIOLATION: i32 = 33;
    let mut delay = Duration::from_millis(5);
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        match std::fs::rename(from, to) {
            Ok(()) => return Ok(()),
            Err(e)
                if matches!(
                    e.raw_os_error(),
                    Some(ACCESS_DENIED | SHARING_VIOLATION | LOCK_VIOLATION)
                ) && Instant::now() < deadline =>
            {
                std::thread::sleep(delay);
                delay = (delay * 2).min(Duration::from_millis(100));
            }
            Err(e) => {
                return Err(io::Error::new(
                    e.kind(),
                    format!(
                        "can't replace {} (another program may have it open): {e}",
                        to.display()
                    ),
                ));
            }
        }
    }
}

#[cfg(not(windows))]
fn rename_replacing(from: &Path, to: &Path) -> io::Result<()> {
    std::fs::rename(from, to)
}

/// The writers' lock for one file, released on drop.
struct WriteLock {
    _file: Option<std::fs::File>,
    _guard: std::sync::MutexGuard<'static, ()>,
}

impl WriteLock {
    fn acquire(path: &Path) -> io::Result<WriteLock> {
        let guard = WRITERS.lock().unwrap_or_else(|p| p.into_inner());
        let dir = parent(path);
        let name = file_name(path)?;
        let lock_path = dir.join(format!(".{name}.lock"));
        if std::fs::symlink_metadata(&lock_path).is_ok_and(|m| !m.is_file()) {
            return Err(io::Error::new(
                ErrorKind::InvalidInput,
                format!("{} is not a regular file", lock_path.display()),
            ));
        }
        let mut o = std::fs::OpenOptions::new();
        o.read(true).write(true).create(true).truncate(false);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            o.mode(0o600);
        }
        let file = o.open(&lock_path)?;
        let deadline = Instant::now() + LOCK_WAIT;
        let mut delay = Duration::from_millis(5);
        let file = loop {
            match file.try_lock() {
                Ok(()) => break Some(file),
                Err(std::fs::TryLockError::WouldBlock) if Instant::now() < deadline => {
                    std::thread::sleep(delay);
                    delay = (delay * 2).min(Duration::from_millis(100));
                }
                Err(std::fs::TryLockError::WouldBlock) => {
                    return Err(io::Error::new(
                        ErrorKind::WouldBlock,
                        format!(
                            "another MyXterm is still saving {name}; nothing was changed (try again)"
                        ),
                    ));
                }
                // No locks on this file system: the change check still guards against a silent overwrite.
                Err(std::fs::TryLockError::Error(e)) if no_locks(&e) => {
                    break None;
                }
                Err(std::fs::TryLockError::Error(e)) => return Err(e),
            }
        };
        clean_stale(dir, &name, file.is_some());
        Ok(WriteLock {
            _file: file,
            _guard: guard,
        })
    }
}

/// The file system has no locks (exFAT sticks: `Unsupported`; NFS without a lock daemon: `ENOLCK`).
fn no_locks(e: &io::Error) -> bool {
    #[cfg(target_os = "linux")]
    const ENOLCK: i32 = 37;
    #[cfg(any(target_os = "macos", target_os = "ios", target_os = "freebsd"))]
    const ENOLCK: i32 = 77;
    #[cfg(not(any(
        target_os = "linux",
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd"
    )))]
    const ENOLCK: i32 = -1;
    e.kind() == ErrorKind::Unsupported || e.raw_os_error() == Some(ENOLCK)
}

/// Three-way merge of a list keyed by id (`base` = what this process last loaded or wrote, `ours` = its state now,
/// `theirs` = the file now). Changes on one side only are taken; the same change on both sides is taken once. An
/// item changed differently on both sides, or changed on one side and deleted on the other, is a conflict: its key
/// is returned and nothing is merged. Order: ours when theirs kept base's order, else theirs with our new items at
/// the end.
pub fn merge_keyed<T: Clone + PartialEq>(
    base: &[T],
    ours: &[T],
    theirs: &[T],
    key: impl Fn(&T) -> &str,
) -> Result<Vec<T>, Vec<String>> {
    use std::collections::HashMap;
    let map = |v: &[T]| -> HashMap<String, usize> {
        v.iter()
            .enumerate()
            .map(|(i, t)| (key(t).to_string(), i))
            .collect()
    };
    // An id twice in one list (a hand-edited file) can't be merged by id: refused, never collapsed into one.
    let mut dups: Vec<String> = Vec::new();
    for v in [base, ours, theirs] {
        let mut seen = std::collections::HashSet::new();
        for x in v {
            if !seen.insert(key(x)) && !dups.iter().any(|d| d == key(x)) {
                dups.push(key(x).to_string());
            }
        }
    }
    if !dups.is_empty() {
        return Err(dups);
    }
    let (b, o, t) = (map(base), map(ours), map(theirs));
    let mut conflicts = Vec::new();
    // The merged value of one key (`None` = deleted).
    let mut decide = |k: &str| -> Option<T> {
        let bv = b.get(k).map(|&i| &base[i]);
        let ov = o.get(k).map(|&i| &ours[i]);
        let tv = t.get(k).map(|&i| &theirs[i]);
        if ov == tv {
            ov.cloned()
        } else if ov == bv {
            tv.cloned()
        } else if tv == bv {
            ov.cloned()
        } else {
            conflicts.push(k.to_string());
            None
        }
    };
    let same_order =
        base.len() == theirs.len() && base.iter().zip(theirs).all(|(x, y)| key(x) == key(y));
    let mut out = Vec::with_capacity(ours.len().max(theirs.len()));
    if same_order {
        // Theirs added and removed nothing and kept the order: ours decides the order.
        for x in ours {
            out.extend(decide(key(x)));
        }
        for x in theirs.iter().filter(|x| !o.contains_key(key(x))) {
            out.extend(decide(key(x)));
        }
    } else {
        for x in theirs {
            out.extend(decide(key(x)));
        }
        for x in ours.iter().filter(|x| !t.contains_key(key(x))) {
            out.extend(decide(key(x)));
        }
    }
    if conflicts.is_empty() {
        Ok(out)
    } else {
        Err(conflicts)
    }
}

/// Three-way merge of a set: theirs, plus what we added, minus what we removed.
pub fn merge_set<T: Clone + Ord>(base: &[T], ours: &[T], theirs: &[T]) -> Vec<T> {
    let mut out: Vec<T> = theirs
        .iter()
        .filter(|x| !(base.contains(x) && !ours.contains(x)))
        .cloned()
        .collect();
    out.extend(
        ours.iter()
            .filter(|x| !base.contains(x) && !theirs.contains(x))
            .cloned(),
    );
    out.sort();
    out.dedup();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temps(dir: &Path, name: &str) -> Vec<String> {
        let mut v: Vec<String> = std::fs::read_dir(dir)
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| n.starts_with(&temp_prefix(name)))
            .collect();
        v.sort();
        v
    }

    #[test]
    fn writes_replace_the_file_and_keep_a_backup() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("s.toml");
        write_atomic(&p, b"one", true).unwrap();
        assert_eq!(std::fs::read(&p).unwrap(), b"one");
        assert!(!d.path().join("s.toml.bak").exists());
        write_atomic(&p, b"two", true).unwrap();
        assert_eq!(std::fs::read(&p).unwrap(), b"two");
        assert_eq!(std::fs::read(d.path().join("s.toml.bak")).unwrap(), b"one");
        write_atomic(&p, b"three", false).unwrap();
        assert_eq!(std::fs::read(d.path().join("s.toml.bak")).unwrap(), b"one");
        assert!(temps(d.path(), "s.toml").is_empty());
    }

    /// A crash (here: a panic, which skips every clean-up) at each step leaves the old or the new file whole; the
    /// next save removes the temp file the crash left behind.
    #[test]
    fn a_crash_at_any_step_leaves_a_whole_file_and_the_next_save_cleans_up() {
        for step in [Step::TempWritten, Step::BackupMade, Step::Renamed] {
            let d = tempfile::tempdir().unwrap();
            let p = d.path().join("s.toml");
            write_atomic(&p, b"old", true).unwrap();
            let r = std::panic::catch_unwind(|| {
                let _l = WriteLock::acquire(&p).unwrap();
                write_locked(&p, b"new", true, false, &mut |s| {
                    if s == step {
                        panic!("crash at {s:?}");
                    }
                })
            });
            assert!(r.is_err(), "{step:?}");
            let now = std::fs::read(&p).unwrap();
            match step {
                Step::Renamed => assert_eq!(now, b"new", "{step:?}"),
                _ => {
                    assert_eq!(now, b"old", "{step:?}");
                    assert_eq!(temps(d.path(), "s.toml").len(), 1, "{step:?}");
                }
            }
            write_atomic(&p, b"next", true).unwrap();
            assert_eq!(std::fs::read(&p).unwrap(), b"next");
            assert!(
                temps(d.path(), "s.toml").is_empty(),
                "{step:?} {:?}",
                temps(d.path(), "s.toml")
            );
        }
    }

    #[test]
    fn a_failed_write_leaves_the_file_and_no_temp() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("s.toml");
        write_atomic(&p, b"old", true).unwrap();
        // The target is a folder now: the rename fails, the temp file goes.
        let q = d.path().join("dir.toml");
        std::fs::create_dir(&q).unwrap();
        assert!(write_atomic(&q, b"x", false).is_err());
        assert!(temps(d.path(), "dir.toml").is_empty());
        assert_eq!(std::fs::read(&p).unwrap(), b"old");
    }

    #[cfg(unix)]
    #[test]
    fn files_are_0600_and_new_folders_0700_and_open_folders_are_narrowed() {
        use std::os::unix::fs::PermissionsExt;
        let d = tempfile::tempdir().unwrap();
        let dir = d.path().join("a/b");
        let p = dir.join("s.toml");
        write_atomic(&p, b"x", true).unwrap();
        write_atomic(&p, b"y", true).unwrap();
        let mode = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(&p), 0o600);
        assert_eq!(mode(&dir.join("s.toml.bak")), 0o600);
        assert_eq!(mode(&dir), 0o700);
        assert_eq!(mode(&d.path().join("a")), 0o700);
        // A folder from an older build (0755) and a file (0644) are narrowed on the next save.
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755)).unwrap();
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o644)).unwrap();
        write_atomic(&p, b"z", true).unwrap();
        assert_eq!(mode(&dir), 0o700);
        assert_eq!(mode(&p), 0o600);
    }

    /// F-SEC-5 pattern: a link to someone's folder is used, never chmod'ed through.
    #[cfg(unix)]
    #[test]
    fn a_linked_folder_is_not_chmodded() {
        use std::os::unix::fs::PermissionsExt;
        let d = tempfile::tempdir().unwrap();
        let real = d.path().join("shared");
        std::fs::create_dir(&real).unwrap();
        std::fs::set_permissions(&real, std::fs::Permissions::from_mode(0o755)).unwrap();
        let link = d.path().join("config");
        std::os::unix::fs::symlink(&real, &link).unwrap();
        write_atomic(&link.join("s.toml"), b"x", false).unwrap();
        assert_eq!(
            std::fs::metadata(&real).unwrap().permissions().mode() & 0o777,
            0o755
        );
    }

    /// A link planted at the old fixed temp name (`s.toml.tmp`) is never written through: temp files have fresh
    /// names and are created exclusively.
    #[cfg(unix)]
    #[test]
    fn a_planted_link_is_never_written_through() {
        let d = tempfile::tempdir().unwrap();
        let victim = d.path().join("victim");
        std::fs::write(&victim, b"keep").unwrap();
        std::os::unix::fs::symlink(&victim, d.path().join("s.toml.tmp")).unwrap();
        let p = d.path().join("s.toml");
        write_atomic(&p, b"x", true).unwrap();
        assert_eq!(std::fs::read(&victim).unwrap(), b"keep");
        assert_eq!(std::fs::read(&p).unwrap(), b"x");
    }

    #[cfg(unix)]
    #[test]
    fn a_linked_file_is_written_at_its_target_and_stays_a_link() {
        let d = tempfile::tempdir().unwrap();
        let target = d.path().join("dotfiles-s.toml");
        std::fs::write(&target, b"old").unwrap();
        let p = d.path().join("s.toml");
        std::os::unix::fs::symlink(&target, &p).unwrap();
        write_atomic(&p, b"new", false).unwrap();
        assert!(
            std::fs::symlink_metadata(&p)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert_eq!(std::fs::read(&target).unwrap(), b"new");
    }

    #[test]
    fn a_checked_save_sees_a_change_by_someone_else() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("s.toml");
        let fp = save_checked::<io::Error>(&p, Fingerprint::MISSING, true, |disk| {
            assert!(matches!(disk, OnDisk::Unchanged));
            Ok(b"mine".to_vec())
        })
        .unwrap();
        let fp = save_checked::<io::Error>(&p, fp, true, |disk| {
            assert!(matches!(disk, OnDisk::Unchanged));
            Ok(b"mine 2".to_vec())
        })
        .unwrap();
        // Another instance (same length on purpose: the hash decides).
        std::fs::write(&p, b"them 2").unwrap();
        let r = save_checked::<io::Error>(&p, fp, true, |disk| match disk {
            OnDisk::Changed(Some(b)) => {
                assert_eq!(b, b"them 2");
                Err(io::Error::other("refused"))
            }
            other => panic!("{other:?}"),
        });
        assert!(r.is_err());
        assert_eq!(
            std::fs::read(&p).unwrap(),
            b"them 2",
            "a refusal writes nothing"
        );
        std::fs::remove_file(&p).unwrap();
        let r = save_checked::<io::Error>(&p, fp, true, |disk| {
            assert!(matches!(disk, OnDisk::Changed(None)));
            Ok(b"again".to_vec())
        });
        assert!(r.is_ok());
    }

    #[test]
    fn two_writers_in_parallel_never_tear_the_file() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("s.toml");
        let a = vec![b'a'; 200_000];
        let b = vec![b'b'; 100_000];
        std::thread::scope(|s| {
            for bytes in [&a, &b] {
                let p = &p;
                s.spawn(move || {
                    for _ in 0..20 {
                        write_atomic(p, bytes, true).unwrap();
                    }
                });
            }
            for _ in 0..200 {
                if let Ok(now) = std::fs::read(&p) {
                    assert!(now == a || now == b, "torn: {} bytes", now.len());
                }
            }
        });
        assert!(temps(d.path(), "s.toml").is_empty());
    }

    #[test]
    fn keyed_merge_takes_each_side_and_reports_real_conflicts() {
        #[derive(Clone, PartialEq, Debug)]
        struct E(&'static str, u32);
        fn k(e: &E) -> &str {
            e.0
        }
        let base = [E("a", 1), E("b", 1), E("c", 1)];
        // We change a and add d; they change b and delete c.
        let ours = [E("a", 2), E("b", 1), E("c", 1), E("d", 1)];
        let theirs = [E("a", 1), E("b", 2), E("e", 1)];
        let m = merge_keyed(&base, &ours, &theirs, k).unwrap();
        assert_eq!(m, vec![E("a", 2), E("b", 2), E("e", 1), E("d", 1)]);
        // Both change a differently: conflict.
        let theirs = [E("a", 3), E("b", 1), E("c", 1)];
        assert_eq!(
            merge_keyed(&base, &ours, &theirs, k).unwrap_err(),
            vec!["a".to_string()]
        );
        // We delete b, they change it: conflict (never a silent delete of their edit).
        let ours = [E("a", 1), E("c", 1)];
        let theirs = [E("a", 1), E("b", 5), E("c", 1)];
        assert_eq!(
            merge_keyed(&base, &ours, &theirs, k).unwrap_err(),
            vec!["b".to_string()]
        );
        // We reorder, they change a value only: our order, their value.
        let ours = [E("c", 1), E("a", 1), E("b", 1)];
        let theirs = [E("a", 1), E("b", 9), E("c", 1)];
        assert_eq!(
            merge_keyed(&base, &ours, &theirs, k).unwrap(),
            vec![E("c", 1), E("a", 1), E("b", 9)]
        );
    }

    #[test]
    fn duplicate_ids_are_refused_not_collapsed() {
        fn k(e: &(String, u32)) -> &str {
            &e.0
        }
        let base = [("a".to_string(), 1), ("a".to_string(), 2)];
        assert_eq!(
            merge_keyed(&base, &base, &[("a".to_string(), 1)], k).unwrap_err(),
            vec!["a".to_string()]
        );
    }

    #[test]
    fn a_missing_file_beside_its_backup_is_an_error_at_load() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("s.toml");
        assert_eq!(read_for_load(&p).unwrap(), None, "first run: empty");
        write_atomic(&p, b"one", true).unwrap();
        write_atomic(&p, b"two", true).unwrap();
        std::fs::remove_file(&p).unwrap();
        let e = read_for_load(&p).unwrap_err();
        assert!(e.to_string().contains("s.toml.bak"), "{e}");
    }

    #[test]
    fn set_merge_adds_and_removes_from_both_sides() {
        let m = merge_set(&[1, 2, 3], &[1, 3, 4], &[1, 2, 5]);
        assert_eq!(m, vec![1, 4, 5]);
    }

    /// Noon UTC on day `n` after 1970-01-01.
    fn day(n: u64) -> SystemTime {
        SystemTime::UNIX_EPOCH + Duration::from_secs(n * 86_400 + 43_200)
    }

    #[test]
    fn snapshot_stamps_are_utc_calendar_dates() {
        assert_eq!(utc_stamp(SystemTime::UNIX_EPOCH), "19700101T000000Z");
        let t = SystemTime::UNIX_EPOCH + Duration::from_secs(1_796_662_923);
        assert_eq!(utc_stamp(t), "20261207T170203Z");
        let leap = SystemTime::UNIX_EPOCH + Duration::from_secs(1_709_251_199);
        assert_eq!(utc_stamp(leap), "20240229T235959Z");
        for n in 0..40_000 {
            assert_eq!(parse_utc_stamp(&utc_stamp(day(n))), Some(day(n)), "day {n}");
        }
        for bad in [
            "20260230T000000Z",
            "20261301T000000Z",
            "2026120+T000000Z",
            "20261207 170203Z",
            "20261207T170203",
            "2026120\u{e9}T00000Z",
        ] {
            assert_eq!(parse_utc_stamp(bad), None, "{bad}");
        }
    }

    #[test]
    fn a_snapshot_is_taken_once_a_day_and_only_of_new_bytes() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("s.toml");
        assert_eq!(snapshot_at(&p, day(1)).unwrap(), None, "no file yet");
        std::fs::write(&p, b"one").unwrap();
        let first = snapshot_at(&p, day(1))
            .unwrap()
            .expect("the first of the day");
        assert_eq!(
            std::fs::read(first).unwrap(),
            b"one",
            "the bytes as they were, nothing added"
        );
        std::fs::write(&p, b"two").unwrap();
        let later = day(1) + Duration::from_secs(60);
        assert_eq!(snapshot_at(&p, later).unwrap(), None, "one a day");
        assert!(snapshot_at(&p, day(2)).unwrap().is_some(), "the next day");
        assert_eq!(
            snapshot_at(&p, day(3)).unwrap(),
            None,
            "the same bytes as the newest"
        );
        let got: Vec<Vec<u8>> = snapshots(&p)
            .unwrap()
            .iter()
            .map(|s| read_snapshot(s).unwrap())
            .collect();
        assert_eq!(got, vec![b"two".to_vec(), b"one".to_vec()], "newest first");
    }

    #[test]
    fn only_the_newest_snapshots_are_kept() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("s.toml");
        for n in 0..SNAPSHOTS_KEPT as u64 + 4 {
            std::fs::write(&p, format!("v{n}")).unwrap();
            assert!(snapshot_at(&p, day(n)).unwrap().is_some(), "{n}");
        }
        let s = snapshots(&p).unwrap();
        assert_eq!(s.len(), SNAPSHOTS_KEPT);
        let newest = format!("v{}", SNAPSHOTS_KEPT + 3).into_bytes();
        assert_eq!(read_snapshot(&s[0]).unwrap(), newest);
        assert_eq!(read_snapshot(&s[SNAPSHOTS_KEPT - 1]).unwrap(), b"v4");
        assert!(
            s.windows(2).all(|w| w[0].taken > w[1].taken),
            "newest first"
        );
        let files = std::fs::read_dir(snapshot_dir(&p).unwrap())
            .unwrap()
            .count();
        assert_eq!(files, SNAPSHOTS_KEPT, "the older ones are deleted");
    }

    #[test]
    fn a_damaged_snapshot_is_left_out_and_never_read() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("s.toml");
        std::fs::write(&p, b"good").unwrap();
        snapshot_at(&p, day(1)).unwrap().expect("first");
        std::fs::write(&p, b"newer").unwrap();
        let newer = snapshot_at(&p, day(2)).unwrap().expect("second");
        let listed = snapshots(&p).unwrap();
        assert_eq!(listed.len(), 2);
        std::fs::write(newer, b"newer, then edited").unwrap();
        let s = snapshots(&p).unwrap();
        assert_eq!(s.len(), 1, "the damaged one is left out");
        assert_eq!(read_snapshot(&s[0]).unwrap(), b"good");
        assert!(
            read_snapshot(&listed[0]).is_err(),
            "it changed after it was listed"
        );
        // Anything else in the folder is not a snapshot either.
        let dir = snapshot_dir(&p).unwrap();
        std::fs::write(dir.join("notes.txt"), b"x").unwrap();
        std::fs::write(dir.join("20261301T000000Z-00.toml"), b"x").unwrap();
        assert_eq!(snapshots(&p).unwrap().len(), 1);
    }

    #[test]
    fn checked_saves_with_a_backup_keep_snapshots_and_others_do_not() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("s.toml");
        let fp = save_checked::<io::Error>(&p, Fingerprint::MISSING, true, |_| Ok(b"one".to_vec()))
            .unwrap();
        assert!(
            snapshots(&p).unwrap().is_empty(),
            "nothing before the first save"
        );
        save_checked::<io::Error>(&p, fp, true, |_| Ok(b"two".to_vec())).unwrap();
        let s = snapshots(&p).unwrap();
        assert_eq!(s.len(), 1);
        assert_eq!(
            read_snapshot(&s[0]).unwrap(),
            b"one",
            "the file before the save"
        );
        let q = d.path().join("last.toml");
        write_atomic(&q, b"a", true).unwrap();
        write_atomic(&q, b"b", true).unwrap();
        assert!(
            snapshots(&q).unwrap().is_empty(),
            "write_atomic files keep no history"
        );
        let r = d.path().join("nobak.toml");
        let fp = save_checked::<io::Error>(&r, Fingerprint::MISSING, false, |_| Ok(b"a".to_vec()))
            .unwrap();
        save_checked::<io::Error>(&r, fp, false, |_| Ok(b"b".to_vec())).unwrap();
        assert!(snapshots(&r).unwrap().is_empty(), "no backup, no snapshot");
    }

    #[test]
    fn a_failed_snapshot_never_stops_the_save() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("s.toml");
        let fp = save_checked::<io::Error>(&p, Fingerprint::MISSING, true, |_| Ok(b"one".to_vec()))
            .unwrap();
        // A file where the snapshot folder should be.
        std::fs::write(d.path().join(SNAPSHOTS_DIR), b"in the way").unwrap();
        save_checked::<io::Error>(&p, fp, true, |_| Ok(b"two".to_vec())).unwrap();
        assert_eq!(std::fs::read(&p).unwrap(), b"two");
        assert_eq!(std::fs::read(d.path().join("s.toml.bak")).unwrap(), b"one");
    }

    #[test]
    fn a_crashed_snapshot_leaves_nothing_that_counts() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("s.toml");
        std::fs::write(&p, b"one").unwrap();
        let dir = snapshot_dir(&p).unwrap();
        ensure_private_dir(&dir).unwrap();
        let (tmp, f) = create_temp(&dir, "s.toml").unwrap();
        f.set_modified(SystemTime::now() - STALE_UNLOCKED - Duration::from_secs(60))
            .unwrap();
        drop(f);
        assert!(
            snapshots(&p).unwrap().is_empty(),
            "a leftover temp file is not a snapshot"
        );
        snapshot_at(&p, day(1)).unwrap().expect("snapshot");
        assert!(!tmp.exists(), "an old leftover goes at the next snapshot");
        assert_eq!(snapshots(&p).unwrap().len(), 1);
    }

    #[cfg(unix)]
    #[test]
    fn snapshots_are_private() {
        use std::os::unix::fs::PermissionsExt;
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("s.toml");
        std::fs::write(&p, b"one").unwrap();
        let s = snapshot_at(&p, day(1)).unwrap().expect("snapshot");
        let mode = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(&s), 0o600);
        assert_eq!(mode(&d.path().join(SNAPSHOTS_DIR)), 0o700);
        assert_eq!(mode(s.parent().unwrap()), 0o700);
    }

    #[test]
    fn a_damaged_file_is_kept_aside_and_replaced() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("s.toml");
        write_atomic(&p, b"good", true).unwrap();
        write_atomic(&p, b"broken [[", true).unwrap();
        let aside = replace_damaged(&p, b"good", |b| b.ends_with(b"[[")).unwrap();
        assert_eq!(std::fs::read(&p).unwrap(), b"good");
        assert_eq!(
            std::fs::read(&aside).unwrap(),
            b"broken [[",
            "never deleted"
        );
        let n = aside.file_name().unwrap().to_string_lossy().into_owned();
        assert!(n.starts_with("s.toml.damaged-") && n.ends_with('Z'), "{n}");
        assert_eq!(
            std::fs::read(d.path().join("s.toml.bak")).unwrap(),
            b"good",
            "the .bak as it was"
        );
        assert!(temps(d.path(), "s.toml").is_empty());
        // The same second again: a free name, the first copy stays.
        std::fs::write(&p, b"broken again [[").unwrap();
        let second = replace_damaged(&p, b"good", |b| b.ends_with(b"[[")).unwrap();
        assert_ne!(second, aside);
        assert_eq!(std::fs::read(aside).unwrap(), b"broken [[");
        assert_eq!(std::fs::read(second).unwrap(), b"broken again [[");
    }

    #[test]
    fn a_file_that_reads_now_or_is_missing_is_never_replaced() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("s.toml");
        let e = replace_damaged(&p, b"copy", |_| true).unwrap_err();
        assert!(e.to_string().contains("missing"), "{e}");
        assert!(!p.exists());
        std::fs::write(&p, b"fixed meanwhile").unwrap();
        let e = replace_damaged(&p, b"copy", |_| false).unwrap_err();
        assert!(e.to_string().contains("nothing was changed"), "{e}");
        assert_eq!(std::fs::read(p).unwrap(), b"fixed meanwhile");
        let left: Vec<_> = std::fs::read_dir(d.path())
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| n.contains("damaged"))
            .collect();
        assert!(left.is_empty(), "{left:?}");
    }

    #[test]
    fn aside_names_count_up_when_taken() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("s.toml");
        let t = SystemTime::UNIX_EPOCH + Duration::from_secs(1_796_662_923);
        let first = free_aside(&p, "damaged", t);
        assert_eq!(first, d.path().join("s.toml.damaged-20261207T170203Z"));
        std::fs::write(first, b"x").unwrap();
        assert_eq!(
            free_aside(&p, "damaged", t),
            d.path().join("s.toml.damaged-20261207T170203Z-2")
        );
    }

    #[test]
    fn a_good_file_is_kept_aside_before_a_restore() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("s.toml");
        write_atomic(&p, b"one", true).unwrap();
        write_atomic(&p, b"two", true).unwrap();
        let kept = replace_keeping(&p, b"one").unwrap();
        let n = kept.file_name().unwrap().to_string_lossy().into_owned();
        assert!(
            n.starts_with("s.toml.before-restore-") && n.ends_with('Z'),
            "{n}"
        );
        assert_eq!(
            std::fs::read(d.path().join("s.toml.bak")).unwrap(),
            b"one",
            "the .bak as it was"
        );
        assert!(temps(d.path(), "s.toml").is_empty());
        assert_eq!(std::fs::read(kept).unwrap(), b"two", "never deleted");
        assert_eq!(std::fs::read(p).unwrap(), b"one");
        let e = replace_keeping(&d.path().join("missing.toml"), b"x").unwrap_err();
        assert!(e.to_string().contains("missing"), "{e}");
        assert!(!d.path().join("missing.toml").exists());
    }
}
