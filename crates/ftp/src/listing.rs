//! Directory listings (FTP_COMMANDER_R1 B2, M6, M7, Q6.1-2). Every line is untrusted input.
//!
//! - **MLSD** (RFC 3659): facts from an allow-list only (`type`, `size`, `modify`, `perm`, `unix.mode`); `modify` is
//!   an exact UTC time. `cdir`/`pdir` rows are dropped.
//! - **LIST** fallback: UNIX `ls -l` and DOS/IIS forms only; times are marked approximate (no year or no time,
//!   server-local zone). An unparseable line is counted as unrecognised, never guessed.
//! - Names keep their raw bytes (used for every command) beside an escaped display string; a name that is not
//!   valid UTF-8 is listed but flagged so the UI disables its actions (M6). Names that are empty, `.`, `..`, or
//!   contain `/`, `\` or NUL are rejected and counted.

use crate::reply::escape;

/// Most entries kept from one listing (the performance budget's listing size); the rest set `truncated`.
pub const MAX_ENTRIES: usize = 100_000;
/// Most lines read from one listing, entries or not (so endless blank or garbage lines also end it).
pub const MAX_LISTING_LINES: usize = 4 * MAX_ENTRIES;

/// A remote file name: the server's bytes plus a display form.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct RemoteName {
    raw: Vec<u8>,
    display: String,
    utf8: bool,
}

impl RemoteName {
    pub fn from_bytes(raw: &[u8]) -> RemoteName {
        RemoteName {
            raw: raw.to_vec(),
            display: escape(raw),
            utf8: std::str::from_utf8(raw).is_ok(),
        }
    }

    /// The bytes to send in commands.
    pub fn raw(&self) -> &[u8] {
        &self.raw
    }

    /// Escaped text for the UI (control characters, bidi overrides and invalid bytes made visible).
    pub fn display(&self) -> &str {
        &self.display
    }

    pub fn is_utf8(&self) -> bool {
        self.utf8
    }

    /// Why actions on this name are disabled, if they are (v1: names that are not valid UTF-8, M6).
    pub fn disabled_reason(&self) -> Option<&'static str> {
        (!self.utf8)
            .then_some("this name is not valid UTF-8; MyTerm can list it but not act on it yet")
    }
}

impl std::fmt::Debug for RemoteName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self.display)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryKind {
    File,
    Dir,
    /// A symbolic link (never descended into by recursive operations).
    Link,
    Other,
}

/// An exact UTC time.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Timestamp {
    pub unix_secs: i64,
    pub millis: u16,
}

/// A LIST time: some fields unknown, server-local zone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ApproxTime {
    pub year: Option<i32>,
    pub month: u8,
    pub day: u8,
    pub hour: Option<u8>,
    pub minute: Option<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Modified {
    Exact(Timestamp),
    /// Not usable for "newer only" or conflict decisions (M7).
    Approximate(ApproxTime),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub name: RemoteName,
    pub kind: EntryKind,
    pub size: Option<u64>,
    pub modified: Option<Modified>,
    /// MLSD `perm` fact (RFC 3659 §7.5.5 letters).
    pub perm: Option<String>,
    /// Permission bits (MLSD `unix.mode`, or derived from the LIST mode string).
    pub unix_mode: Option<u32>,
    /// LIST `name -> target` for links (display only).
    pub link_target: Option<RemoteName>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListSource {
    Mlsd,
    List,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listing {
    pub source: ListSource,
    pub entries: Vec<Entry>,
    /// More than [`MAX_ENTRIES`] entries: the rest was not read.
    pub truncated: bool,
    /// Lines that matched no known format (or were too long).
    pub unrecognised: usize,
    /// Entries with a forbidden name (`/`, `\`, NUL, empty).
    pub rejected_names: usize,
    lines: usize,
}

impl Listing {
    pub(crate) fn new(source: ListSource) -> Listing {
        Listing {
            source,
            entries: Vec::new(),
            truncated: false,
            unrecognised: 0,
            rejected_names: 0,
            lines: 0,
        }
    }

    /// Adds one line; returns false once the entry cap is reached (stop reading).
    pub(crate) fn push_line(&mut self, line: &[u8]) -> bool {
        if !self.count_line() {
            return false;
        }
        let parsed = match self.source {
            ListSource::Mlsd => parse_mlsd_line(line),
            ListSource::List => parse_list_line(line),
        };
        match parsed {
            Parsed::Entry(e) => {
                if self.entries.len() >= MAX_ENTRIES {
                    self.truncated = true;
                    return false;
                }
                self.entries.push(e);
            }
            Parsed::Skip => {}
            Parsed::Unrecognised => self.unrecognised += 1,
            Parsed::BadName => self.rejected_names += 1,
        }
        true
    }

    /// Counts a line (also one skipped for length); false once [`MAX_LISTING_LINES`] is reached.
    pub(crate) fn count_line(&mut self) -> bool {
        self.lines += 1;
        if self.lines > MAX_LISTING_LINES {
            self.truncated = true;
            return false;
        }
        true
    }

    /// A line longer than the cap, skipped.
    pub(crate) fn overlong_line(&mut self) -> bool {
        self.unrecognised += 1;
        self.count_line()
    }

    /// Whether this listing's times can be used for "newer only" (M7).
    pub fn exact_times(&self) -> bool {
        self.source == ListSource::Mlsd
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Parsed {
    Entry(Entry),
    /// Known non-entry line (`total N`, `.`/`..`, MLSD `cdir`/`pdir`, blank).
    Skip,
    Unrecognised,
    BadName,
}

enum NameCheck {
    Ok,
    Dot,
    Bad,
}

fn check_name(raw: &[u8]) -> NameCheck {
    if raw == b"." || raw == b".." {
        return NameCheck::Dot;
    }
    if raw.is_empty()
        || raw
            .iter()
            .any(|&b| b == b'/' || b == b'\\' || b == 0 || b == b'\r' || b == b'\n')
    {
        return NameCheck::Bad;
    }
    NameCheck::Ok
}

fn entry_or_reject(name: &[u8], make: impl FnOnce(RemoteName) -> Entry) -> Parsed {
    match check_name(name) {
        NameCheck::Ok => Parsed::Entry(make(RemoteName::from_bytes(name))),
        NameCheck::Dot => Parsed::Skip,
        NameCheck::Bad => Parsed::BadName,
    }
}

/// One MLSD line: `fact=value;fact=value; name`.
pub fn parse_mlsd_line(line: &[u8]) -> Parsed {
    if line.is_empty() {
        return Parsed::Skip;
    }
    if line.len() > crate::reply::MAX_LINE {
        return Parsed::Unrecognised;
    }
    let Some(sp) = line.iter().position(|&b| b == b' ') else {
        return Parsed::Unrecognised;
    };
    let (facts, name) = (&line[..sp], &line[sp + 1..]);
    let Some(mut e) = parse_facts(facts) else {
        return Parsed::Unrecognised;
    };
    match e.1 {
        MlsdType::CurrentOrParent => Parsed::Skip,
        _ => entry_or_reject(name, |n| {
            e.0.name = n;
            e.0
        }),
    }
}

enum MlsdType {
    Known,
    CurrentOrParent,
}

/// Parses the facts of an MLSD/MLST line into an entry with an empty name.
fn parse_facts(facts: &[u8]) -> Option<(Entry, MlsdType)> {
    let facts = std::str::from_utf8(facts).ok()?;
    let mut e = Entry {
        name: RemoteName::from_bytes(b""),
        kind: EntryKind::Other,
        size: None,
        modified: None,
        perm: None,
        unix_mode: None,
        link_target: None,
    };
    let mut typ = MlsdType::Known;
    let mut seen_type = false;
    for fact in facts.split(';').filter(|f| !f.is_empty()) {
        let (k, v) = fact.split_once('=')?;
        match k.to_ascii_lowercase().as_str() {
            "type" => {
                seen_type = true;
                let v = v.to_ascii_lowercase();
                e.kind = match v.as_str() {
                    "file" => EntryKind::File,
                    "dir" => EntryKind::Dir,
                    "cdir" | "pdir" => {
                        typ = MlsdType::CurrentOrParent;
                        EntryKind::Dir
                    }
                    // ProFTPD: `OS.unix=symlink`; pure-ftpd: `OS.unix=slink:<target>`.
                    t if t.starts_with("os.unix=symlink") || t.starts_with("os.unix=slink") => {
                        EntryKind::Link
                    }
                    _ => EntryKind::Other,
                };
            }
            "size" => e.size = Some(v.parse().ok()?),
            "modify" => e.modified = Some(Modified::Exact(parse_time14(v.as_bytes())?)),
            "perm" => {
                if v.len() <= 16 && v.bytes().all(|b| b"acdeflmprwACDEFLMPRW".contains(&b)) {
                    e.perm = Some(v.to_ascii_lowercase());
                }
            }
            "unix.mode" => {
                let m = u32::from_str_radix(v, 8).ok()?;
                if v.len() > 6 || m > 0o7777 {
                    return None;
                }
                e.unix_mode = Some(m);
            }
            _ => {} // not on the allow-list: ignored
        }
    }
    seen_type.then_some((e, typ))
}

/// MLST reply (RFC 3659 §7.2): the facts line of the named path.
pub(crate) fn parse_mlst_reply(reply: &crate::reply::Reply, name: &[u8]) -> Option<Entry> {
    let lines = reply.lines();
    // 250-Listing <path> / " facts; <path>" / 250 End
    let body = lines.get(1..lines.len().saturating_sub(1))?;
    let line = body.iter().find(|l| l.first() == Some(&b' '))?;
    let line = &line[1..];
    let sp = line.iter().position(|&b| b == b' ')?;
    let (mut e, _) = parse_facts(&line[..sp])?;
    e.name = RemoteName::from_bytes(name);
    Some(e)
}

/// `YYYYMMDDHHMMSS[.sss]` UTC (MLSD `modify`, `MDTM` replies).
pub fn parse_time14(v: &[u8]) -> Option<Timestamp> {
    if v.len() < 14 || !v[..14].iter().all(u8::is_ascii_digit) {
        return None;
    }
    let n = |r: std::ops::Range<usize>| std::str::from_utf8(&v[r]).ok()?.parse::<i64>().ok();
    let (y, mo, d, h, mi, s) = (
        n(0..4)?,
        n(4..6)?,
        n(6..8)?,
        n(8..10)?,
        n(10..12)?,
        n(12..14)?,
    );
    let millis = match &v[14..] {
        [] => 0,
        [b'.', frac @ ..]
            if !frac.is_empty() && frac.len() <= 9 && frac.iter().all(u8::is_ascii_digit) =>
        {
            let mut ms = 0u16;
            for (i, &b) in frac.iter().take(3).enumerate() {
                ms += (b - b'0') as u16 * [100, 10, 1][i];
            }
            ms
        }
        _ => return None,
    };
    if !(1..=12).contains(&mo)
        || d < 1
        || d > days_in_month(y, mo as u32) as i64
        || h > 23
        || mi > 59
        || s > 60
    {
        return None;
    }
    let days = days_from_civil(y, mo as u32, d as u32);
    Some(Timestamp {
        unix_secs: days * 86_400 + h * 3600 + mi * 60 + s.min(59),
        millis,
    })
}

fn is_leap(y: i64) -> bool {
    (y % 4 == 0 && y % 100 != 0) || y % 400 == 0
}

fn days_in_month(y: i64, m: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ if is_leap(y) => 29,
        _ => 28,
    }
}

/// `YYYYMMDDHHMMSS` (UTC) for `MFMT`; `None` outside years 1..=9999.
pub fn format_time14(unix_secs: i64) -> Option<String> {
    let (days, secs) = (unix_secs.div_euclid(86_400), unix_secs.rem_euclid(86_400));
    let (y, m, d) = civil_from_days(days);
    (1..=9999).contains(&y).then(|| {
        format!(
            "{y:04}{m:02}{d:02}{:02}{:02}{:02}",
            secs / 3600,
            secs / 60 % 60,
            secs % 60
        )
    })
}

/// Inverse of [`days_from_civil`] (H. Hinnant's algorithm).
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

/// Days since 1970-01-01 (H. Hinnant's algorithm).
fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m as i64 + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Whitespace-separated tokens with their byte ranges.
fn tokens(line: &[u8]) -> Vec<(usize, usize)> {
    let mut out = Vec::with_capacity(10);
    let mut i = 0;
    while i < line.len() && out.len() < 12 {
        while i < line.len() && line[i].is_ascii_whitespace() {
            i += 1;
        }
        let start = i;
        while i < line.len() && !line[i].is_ascii_whitespace() {
            i += 1;
        }
        if start < i {
            out.push((start, i));
        }
    }
    out
}

fn month(tok: &[u8]) -> Option<u8> {
    const M: [&[u8]; 12] = [
        b"jan", b"feb", b"mar", b"apr", b"may", b"jun", b"jul", b"aug", b"sep", b"oct", b"nov",
        b"dec",
    ];
    if tok.len() != 3 {
        return None;
    }
    M.iter()
        .position(|m| m.eq_ignore_ascii_case(tok))
        .map(|i| i as u8 + 1)
}

fn num<T: std::str::FromStr>(tok: &[u8]) -> Option<T> {
    if tok.is_empty() || !tok.iter().all(u8::is_ascii_digit) {
        return None;
    }
    std::str::from_utf8(tok).ok()?.parse().ok()
}

/// One LIST line (UNIX `ls -l` or DOS/IIS form).
pub fn parse_list_line(line: &[u8]) -> Parsed {
    if line.is_empty() || line.iter().all(u8::is_ascii_whitespace) {
        return Parsed::Skip;
    }
    if line.len() > crate::reply::MAX_LINE {
        return Parsed::Unrecognised;
    }
    if line.starts_with(b"total ") && num::<u64>(line[6..].trim_ascii()).is_some() {
        return Parsed::Skip;
    }
    parse_unix(line)
        .or_else(|| parse_dos(line))
        .unwrap_or(Parsed::Unrecognised)
}

fn parse_unix(line: &[u8]) -> Option<Parsed> {
    let toks = tokens(line);
    let tok = |i: usize| toks.get(i).map(|&(s, e)| &line[s..e]);
    let perms = tok(0)?;
    if !(perms.len() == 10 || (perms.len() == 11 && b"+@.".contains(&perms[10]))) {
        return None;
    }
    let kind = match perms[0] {
        b'-' => EntryKind::File,
        b'd' => EntryKind::Dir,
        b'l' => EntryKind::Link,
        b'c' | b'b' | b'p' | b's' => EntryKind::Other,
        _ => return None,
    };
    if !perms[1..10].iter().all(|b| b"rwxsStTlL-".contains(b)) {
        return None;
    }
    // Month column: after links/owner/group/size, or fewer columns on servers that omit some.
    let m = (3..=6).find(|&i| {
        tok(i).and_then(month).is_some()
            && tok(i - 1).and_then(num::<u64>).is_some()
            && tok(i + 1)
                .and_then(num::<u8>)
                .is_some_and(|d| (1..=31).contains(&d))
            && tok(i + 2).is_some_and(|t| is_hhmm(t) || (t.len() == 4 && num::<i32>(t).is_some()))
    })?;
    let size = num::<u64>(tok(m - 1)?)?;
    let mon = month(tok(m)?)?;
    let day = num::<u8>(tok(m + 1)?)?;
    let t = tok(m + 2)?;
    let (year, hour, minute) = if is_hhmm(t) {
        (
            None,
            Some(num::<u8>(&t[..t.len() - 3])?),
            Some(num::<u8>(&t[t.len() - 2..])?),
        )
    } else {
        (Some(num::<i32>(t)?), None, None)
    };
    if hour.is_some_and(|h| h > 23) || minute.is_some_and(|m| m > 59) {
        return None;
    }
    // Exactly one space separates the time column from the name, so leading spaces in names survive.
    let name_start = toks[m + 2].1 + 1;
    if name_start > line.len() {
        return None;
    }
    let mut name = &line[name_start..];
    let mut target = None;
    if kind == EntryKind::Link
        && let Some(p) = name.windows(4).position(|w| w == b" -> ")
    {
        target = Some(RemoteName::from_bytes(&name[p + 4..]));
        name = &name[..p];
    }
    Some(entry_or_reject(name, |n| Entry {
        name: n,
        kind,
        size: Some(size),
        modified: Some(Modified::Approximate(ApproxTime {
            year,
            month: mon,
            day,
            hour,
            minute,
        })),
        perm: None,
        unix_mode: Some(mode_bits(&perms[1..10])),
        link_target: target,
    }))
}

fn is_hhmm(t: &[u8]) -> bool {
    (t.len() == 5 || t.len() == 4) && t[t.len() - 3] == b':' && {
        let (h, m) = (&t[..t.len() - 3], &t[t.len() - 2..]);
        h.iter().chain(m).all(u8::is_ascii_digit)
    }
}

fn mode_bits(p: &[u8]) -> u32 {
    let mut m = 0;
    for (i, bit) in [
        0o400, 0o200, 0o100, 0o040, 0o020, 0o010, 0o004, 0o002, 0o001,
    ]
    .iter()
    .enumerate()
    {
        if matches!(p[i], b'r' | b'w' | b'x' | b's' | b't') {
            m |= bit;
        }
    }
    if matches!(p[2], b's' | b'S') {
        m |= 0o4000;
    }
    // `l`/`L` in the group execute column: setgid without execute (mandatory locking).
    if matches!(p[5], b's' | b'S' | b'l' | b'L') {
        m |= 0o2000;
    }
    if matches!(p[8], b't' | b'T') {
        m |= 0o1000;
    }
    m
}

/// `MM-DD-YY  HH:MMAM  <DIR>  name` / `MM-DD-YYYY  HH:MMPM  1234  name` (IIS, Windows FTP servers).
fn parse_dos(line: &[u8]) -> Option<Parsed> {
    let toks = tokens(line);
    if toks.len() < 4 {
        return None;
    }
    let tok = |i: usize| &line[toks[i].0..toks[i].1];
    let date = tok(0);
    let parts: Vec<&[u8]> = date.split(|&b| b == b'-').collect();
    if parts.len() != 3
        || parts[0].len() != 2
        || parts[1].len() != 2
        || !(parts[2].len() == 2 || parts[2].len() == 4)
    {
        return None;
    }
    let (mon, day) = (num::<u8>(parts[0])?, num::<u8>(parts[1])?);
    let mut year = num::<i32>(parts[2])?;
    if parts[2].len() == 2 {
        year += if year < 70 { 2000 } else { 1900 };
    }
    if !(1..=12).contains(&mon) || !(1..=31).contains(&day) {
        return None;
    }
    let time = tok(1);
    if time.len() != 7 || time[2] != b':' {
        return None;
    }
    let (mut h, mi) = (num::<u8>(&time[..2])?, num::<u8>(&time[3..5])?);
    match &time[5..].to_ascii_uppercase()[..] {
        b"AM" if h == 12 => h = 0,
        b"AM" => {}
        b"PM" if h < 12 => h += 12,
        b"PM" => {}
        _ => return None,
    }
    if h > 23 || mi > 59 {
        return None;
    }
    let (kind, size) = if tok(2) == b"<DIR>" {
        (EntryKind::Dir, None)
    } else {
        (EntryKind::File, Some(num::<u64>(tok(2))?))
    };
    let name = &line[toks[3].0..];
    Some(entry_or_reject(name, |n| Entry {
        name: n,
        kind,
        size,
        modified: Some(Modified::Approximate(ApproxTime {
            year: Some(year),
            month: mon,
            day,
            hour: Some(h),
            minute: Some(mi),
        })),
        perm: None,
        unix_mode: None,
        link_target: None,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(p: Parsed) -> Entry {
        match p {
            Parsed::Entry(e) => e,
            other => panic!("expected an entry, got {other:?}"),
        }
    }

    #[test]
    fn mfmt_times_round_trip() {
        for secs in [0i64, 951_782_400, 1_706_745_599, 4_102_444_800, -86_400] {
            let s = format_time14(secs).unwrap();
            assert_eq!(parse_time14(s.as_bytes()).unwrap().unix_secs, secs, "{s}");
        }
        assert_eq!(format_time14(1_706_745_599).unwrap(), "20240131235959");
        assert_eq!(format_time14(951_782_400).unwrap(), "20000229000000");
        assert!(format_time14(i64::MAX / 2).is_none());
    }

    #[test]
    fn mlsd_facts() {
        let e = entry(parse_mlsd_line(
            b"type=file;size=1234;modify=20240131235959.5;perm=rwadf;UNIX.mode=0644; a b;c.txt",
        ));
        assert_eq!(e.name.raw(), b"a b;c.txt");
        assert_eq!(e.kind, EntryKind::File);
        assert_eq!(e.size, Some(1234));
        // 2024-01-31 23:59:59 UTC
        assert_eq!(
            e.modified,
            Some(Modified::Exact(Timestamp {
                unix_secs: 1_706_745_599,
                millis: 500
            }))
        );
        assert_eq!(e.perm.as_deref(), Some("rwadf"));
        assert_eq!(e.unix_mode, Some(0o644));

        let e = entry(parse_mlsd_line(b"Type=dir;Modify=19700101000000; -R"));
        assert_eq!((e.kind, e.name.raw()), (EntryKind::Dir, &b"-R"[..]));
        assert_eq!(
            e.modified,
            Some(Modified::Exact(Timestamp {
                unix_secs: 0,
                millis: 0
            }))
        );
        let e = entry(parse_mlsd_line(b"type=OS.unix=symlink;unique=x; link"));
        assert_eq!(e.kind, EntryKind::Link);
        let e = entry(parse_mlsd_line(b"type=OS.unix=slink:/etc;; l2"));
        assert_eq!(e.kind, EntryKind::Link);
        // Leading space in a name survives (exactly one separator).
        let e = entry(parse_mlsd_line(b"type=file;size=1;  leading"));
        assert_eq!(e.name.raw(), b" leading");
    }

    #[test]
    fn mlsd_drops_cdir_pdir_and_rejects_bad_names() {
        assert_eq!(
            parse_mlsd_line(b"type=cdir;modify=20240101000000; /home/u"),
            Parsed::Skip
        );
        assert_eq!(parse_mlsd_line(b"type=pdir; .."), Parsed::Skip);
        assert_eq!(parse_mlsd_line(b"type=file; a/b"), Parsed::BadName);
        assert_eq!(parse_mlsd_line(b"type=file; a\\b"), Parsed::BadName);
        assert_eq!(parse_mlsd_line(b"type=file; a\0b"), Parsed::BadName);
        assert_eq!(parse_mlsd_line(b"type=file; "), Parsed::BadName);
        assert_eq!(parse_mlsd_line(b"type=file; ."), Parsed::Skip);
    }

    #[test]
    fn mlsd_garbage_is_unrecognised() {
        for bad in [
            &b"no facts here"[..],
            b"nospace",
            b"size=12; no type",
            b"type=file;size=-1; x",
            b"type=file;size=abc; x",
            b"type=file;modify=2024; x",
            b"type=file;modify=20241301000000; x",
            b"type=file;modify=20240230000000; x",
            b"type=file;unix.mode=99999; x",
            b"type=file;unix.mode=0x12; x",
            b"type=file;broken; x",
        ] {
            assert_eq!(
                parse_mlsd_line(bad),
                Parsed::Unrecognised,
                "{:?}",
                String::from_utf8_lossy(bad)
            );
        }
        let long = [b"type=file; ".to_vec(), vec![b'a'; crate::reply::MAX_LINE]].concat();
        assert_eq!(parse_mlsd_line(&long), Parsed::Unrecognised);
    }

    #[test]
    fn mlsd_ignores_facts_outside_the_allow_list() {
        let e = entry(parse_mlsd_line(
            b"type=file;unix.owner=0;unix.group=0;unique=802U1;lang=en;x.evil=1; f",
        ));
        assert_eq!(e.size, None);
        assert_eq!(e.perm, None);
    }

    #[test]
    fn non_utf8_names_are_flagged_not_lost() {
        let e = entry(parse_mlsd_line(b"type=file;size=1; caf\xE9.txt"));
        assert_eq!(e.name.raw(), b"caf\xE9.txt");
        assert!(!e.name.is_utf8());
        assert!(e.name.disabled_reason().is_some());
        assert_eq!(e.name.display(), "caf\\xE9.txt");
        let e = entry(parse_mlsd_line(
            "type=file;size=1; café\u{202e}.txt".as_bytes(),
        ));
        assert!(e.name.is_utf8());
        assert!(e.name.display().contains("\\u{202e}"));
    }

    #[test]
    fn unix_list_lines() {
        let e = entry(parse_list_line(
            b"-rw-r--r--   1 user  group   1048576 Jan  5 12:34 report final.pdf",
        ));
        assert_eq!(e.name.raw(), b"report final.pdf");
        assert_eq!(
            (e.kind, e.size, e.unix_mode),
            (EntryKind::File, Some(1_048_576), Some(0o644))
        );
        assert_eq!(
            e.modified,
            Some(Modified::Approximate(ApproxTime {
                year: None,
                month: 1,
                day: 5,
                hour: Some(12),
                minute: Some(34)
            }))
        );

        let e = entry(parse_list_line(
            b"drwxr-xr-x  2 0 0 4096 Dec 31  2023 -la etc",
        ));
        assert_eq!((e.kind, e.name.raw()), (EntryKind::Dir, &b"-la etc"[..]));
        assert_eq!(
            e.modified,
            Some(Modified::Approximate(ApproxTime {
                year: Some(2023),
                month: 12,
                day: 31,
                hour: None,
                minute: None
            }))
        );

        let e = entry(parse_list_line(
            b"lrwxrwxrwx 1 u g 11 Feb 29 01:02 current -> releases/v2",
        ));
        assert_eq!(e.kind, EntryKind::Link);
        assert_eq!(e.name.raw(), b"current");
        assert_eq!(e.link_target.unwrap().raw(), b"releases/v2");

        // Owner without group (some embedded servers), setuid/sticky bits, ACL marker.
        let e = entry(parse_list_line(
            b"-rwsr-xr-t+ 1 root 42 Mar  1 2024  two spaces",
        ));
        assert_eq!(e.name.raw(), b" two spaces");
        assert_eq!(e.unix_mode, Some(0o5755));

        // A file name with " -> " that is not a link stays whole.
        let e = entry(parse_list_line(b"-rw-r--r-- 1 u g 1 Jan  1 00:00 a -> b"));
        assert_eq!(e.name.raw(), b"a -> b");
    }

    #[test]
    fn list_skips_and_rejects() {
        assert_eq!(parse_list_line(b"total 48"), Parsed::Skip);
        assert_eq!(parse_list_line(b""), Parsed::Skip);
        assert_eq!(
            parse_list_line(b"drwxr-xr-x 2 u g 4096 Jan 1 00:00 ."),
            Parsed::Skip
        );
        assert_eq!(
            parse_list_line(b"drwxr-xr-x 2 u g 4096 Jan 1 00:00 .."),
            Parsed::Skip
        );
        assert_eq!(
            parse_list_line(b"-rw-r--r-- 1 u g 1 Jan 1 00:00 a\\b"),
            Parsed::BadName
        );
        for bad in [
            &b"hello world"[..],
            b"-rw-r--r-- 1 u g 1 Foo 1 00:00 x",
            b"-rw-r--r-- 1 u g 1 Jan 32 00:00 x",
            b"-rw-r--r-- 1 u g 1 Jan 1 25:00 x",
            b"-rw-r--r-- 1 u g x Jan 1 00:00 x",
            b"?rw-r--r-- 1 u g 1 Jan 1 00:00 x",
            b"-rw-r--r-- 1 u g 1 Jan 1 00:00",
        ] {
            assert_eq!(
                parse_list_line(bad),
                Parsed::Unrecognised,
                "{:?}",
                String::from_utf8_lossy(bad)
            );
        }
    }

    #[test]
    fn dos_list_lines() {
        let e = entry(parse_list_line(
            b"01-02-24  10:30PM       <DIR>          Program Files",
        ));
        assert_eq!(
            (e.kind, e.name.raw()),
            (EntryKind::Dir, &b"Program Files"[..])
        );
        assert_eq!(
            e.modified,
            Some(Modified::Approximate(ApproxTime {
                year: Some(2024),
                month: 1,
                day: 2,
                hour: Some(22),
                minute: Some(30)
            }))
        );
        let e = entry(parse_list_line(
            b"12-31-1999  12:05AM                 1234 config.sys",
        ));
        assert_eq!((e.kind, e.size), (EntryKind::File, Some(1234)));
        assert!(matches!(
            e.modified,
            Some(Modified::Approximate(ApproxTime {
                year: Some(1999),
                hour: Some(0),
                ..
            }))
        ));
    }

    #[test]
    fn time14() {
        assert_eq!(
            parse_time14(b"20000229120000").unwrap().unix_secs,
            951_825_600
        );
        assert!(
            parse_time14(b"19000229120000").is_none(),
            "1900 is not a leap year"
        );
        assert!(parse_time14(b"20240101000000.").is_none());
        assert!(parse_time14(b"20240101000000x").is_none());
        assert_eq!(parse_time14(b"20240101000000.123456").unwrap().millis, 123);
    }

    #[test]
    fn listing_caps_entries() {
        let mut l = Listing::new(ListSource::Mlsd);
        for i in 0..MAX_ENTRIES {
            assert!(l.push_line(format!("type=file;size=1; f{i}").as_bytes()));
        }
        assert!(!l.push_line(b"type=file;size=1; one-too-many"));
        assert!(l.truncated);
        assert_eq!(l.entries.len(), MAX_ENTRIES);
        l.push_line(b"garbage");
        assert_eq!(l.unrecognised, 1);

        let mut l = Listing::new(ListSource::List);
        for _ in 0..MAX_LISTING_LINES {
            assert!(l.push_line(b""));
        }
        assert!(!l.push_line(b""), "endless blank lines end the listing too");
        assert!(l.truncated && l.entries.is_empty());
    }
}
