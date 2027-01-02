//! Local shell profiles (TERM-111): detection per OS and the command a profile runs.
//!
//! - macOS / Linux: every executable listed in `/etc/shells`, plus zsh, bash, fish, nushell and pwsh found on `PATH`
//!   or in the usual install directories (Homebrew shells are often missing from `/etc/shells`).
//! - Windows: PowerShell 7, Windows PowerShell 5, cmd, Git Bash, MSYS2 and Cygwin in their usual locations, and the
//!   installed WSL distributions (`wsl.exe -l -q`, UTF-16LE output), opened as `wsl.exe -d <name>`.
//!
//! Detection runs off the UI thread, on demand (when the session editor shows a Local shell session), never at
//! startup. Everything is passed as structured arguments; a saved shell is re-checked when the session opens.

use std::path::{Path, PathBuf};

/// One detected shell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profile {
    /// Chip label: "zsh", "PowerShell 7", "Git Bash", "WSL · Ubuntu".
    pub name: String,
    /// Absolute path of the program (for WSL: `wsl.exe`).
    pub path: String,
    /// Set for WSL distributions.
    pub wsl_distro: Option<String>,
}

/// Shell paths listed in an `/etc/shells` text: absolute, comments and blank lines skipped, duplicates dropped.
/// Not compiled on Windows (no `/etc/shells` there), except for its tests.
#[cfg(any(not(windows), test))]
pub fn parse_etc_shells(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for line in text.lines() {
        let line = line.split('#').next().unwrap_or("").trim();
        if line.starts_with('/')
            && !line.chars().any(char::is_control)
            && !out.iter().any(|s| s == line)
        {
            out.push(line.to_string());
        }
    }
    out
}

/// Whether `name` is a valid WSL distribution name (WSL itself allows letters, digits, `.`, `-` and `_`).
pub fn valid_wsl_distro(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && !name.starts_with('-')
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
}

/// Distribution names from `wsl.exe -l -q`: UTF-16LE (BOM optional), CRLF-separated, NULs and blanks dropped. A
/// message instead of a list (no distributions installed, WSL not enabled) yields nothing because it fails
/// [`valid_wsl_distro`]. Older WSL builds print UTF-8; that is accepted too.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn parse_wsl_list(bytes: &[u8]) -> Vec<String> {
    let looks_utf16 = bytes.len() >= 2 && (bytes.starts_with(&[0xFF, 0xFE]) || bytes[1] == 0);
    let text = if looks_utf16 {
        let units: Vec<u16> = bytes
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| u16::from_le_bytes(*c))
            .collect();
        String::from_utf16_lossy(&units)
    } else {
        String::from_utf8_lossy(bytes).into_owned()
    };
    let mut out: Vec<String> = Vec::new();
    for line in text.trim_start_matches('\u{feff}').lines() {
        let name = line.replace('\0', "");
        let name = name.trim();
        if valid_wsl_distro(name) && !out.iter().any(|d| d == name) {
            out.push(name.to_string());
        }
    }
    out
}

fn file_stem(path: &str) -> String {
    let base = path.rsplit(['/', '\\']).next().unwrap_or(path);
    let lower = base.to_ascii_lowercase();
    lower.strip_suffix(".exe").unwrap_or(&lower).to_string()
}

/// Arguments for a shell, decided by its file name: Unix shells start as login shells (profile and `PATH` load, like
/// Terminal.app); PowerShell without the banner; Git Bash / MSYS2 / Cygwin bash as interactive login shells. An
/// unknown program gets no arguments.
pub fn shell_args(path: &str, windows: bool) -> Vec<String> {
    let stem = file_stem(path);
    let v = |a: &[&str]| a.iter().map(|s| s.to_string()).collect();
    match stem.as_str() {
        "pwsh" | "powershell" => v(&["-NoLogo"]),
        "cmd" | "wsl" => Vec::new(),
        "bash" if windows => v(&["--login", "-i"]),
        "bash" | "zsh" | "fish" | "nu" | "ksh" | "mksh" | "sh" | "dash" | "tcsh" | "csh"
        | "elvish" | "xonsh" => {
            if windows {
                Vec::new()
            } else {
                v(&["-l"])
            }
        }
        _ => Vec::new(),
    }
}

/// Short display name of a shell path: "fish", "PowerShell 7", "Git Bash".
pub fn display_name(path: &str) -> String {
    let lower = path.to_ascii_lowercase().replace('/', "\\");
    if lower.ends_with("\\git\\bin\\bash.exe") || lower.ends_with("\\git\\usr\\bin\\bash.exe") {
        return "Git Bash".into();
    }
    if lower.contains("\\msys64\\") {
        return "MSYS2".into();
    }
    if lower.contains("\\cygwin") {
        return "Cygwin".into();
    }
    match file_stem(path).as_str() {
        "pwsh" => "PowerShell 7".into(),
        "powershell" => "Windows PowerShell".into(),
        "nu" => "nushell".into(),
        s => s.to_string(),
    }
}

/// The command a local session runs: program, arguments, display name. Errors say what's wrong in user words.
pub fn command_for(
    shell: Option<&str>,
    wsl_distro: Option<&str>,
    windows: bool,
    wsl_exe: Option<&Path>,
    is_program: &dyn Fn(&Path) -> bool,
) -> Result<Option<(String, Vec<String>, String)>, String> {
    if let Some(d) = wsl_distro {
        if !windows {
            return Err("WSL distributions are only available on Windows".into());
        }
        if !valid_wsl_distro(d) {
            return Err(format!("invalid WSL distribution name `{d}`"));
        }
        let wsl = wsl_exe
            .filter(|p| is_program(p))
            .ok_or("wsl.exe wasn't found: WSL isn't installed on this PC")?;
        return Ok(Some((
            wsl.to_string_lossy().into_owned(),
            vec!["-d".into(), d.to_string()],
            format!("WSL {d}"),
        )));
    }
    let Some(path) = shell else {
        return Ok(None);
    };
    let p = Path::new(path);
    if !p.is_absolute() || path.chars().any(char::is_control) {
        return Err(format!("shell `{path}` isn't an absolute path"));
    }
    if !is_program(p) {
        return Err(format!("{path} isn't an executable any more"));
    }
    Ok(Some((
        path.to_string(),
        shell_args(path, windows),
        display_name(path),
    )))
}

/// The command a new local tab runs: the chosen default shell when it is usable, the system shell when none is
/// chosen, and the system shell with a notice saying why when the chosen one is gone (TERM-111 acceptance 3).
pub fn with_fallback(
    chosen: Result<Option<(String, Vec<String>, String)>, String>,
    system: (String, Vec<String>, String),
) -> (String, Vec<String>, String, Option<String>) {
    match chosen {
        Ok(Some((program, args, name))) => (program, args, name, None),
        Ok(None) => (system.0, system.1, system.2, None),
        Err(why) => {
            let notice = format!("Default shell: {why}; opened {} instead.", system.2);
            (system.0, system.1, system.2, Some(notice))
        }
    }
}

/// The terminal command of a saved Local shell session: program and arguments, start directory, display name, and
/// a notice when the saved shell is gone and the platform default runs instead (TERM-111 acceptance 3).
pub fn session_command(
    e: &myterm_sessions::Entry,
) -> (myterm_terminal::Command, String, Option<String>) {
    let home = crate::platform::home_dir();
    let local = crate::connect::local_user();
    let env: std::collections::HashMap<String, String> = std::env::vars().collect();
    let working_dir = e.working_dir.as_deref().map(|d| {
        let f = myterm_sessions::variables::Fields::new(
            local.as_deref().unwrap_or(""),
            &e.name,
            "",
            "",
            0,
            &env,
        )
        .with_fields(&e.fields);
        myterm_sessions::variables::expand(d, &f)
    });
    let dir = working_dir
        .as_deref()
        .map(|d| match (d.strip_prefix("~/"), &home) {
            (Some(rest), Some(h)) => h.join(rest),
            _ if d == "~" => home.clone().unwrap_or_else(|| PathBuf::from(d)),
            _ => PathBuf::from(d),
        });
    let (dprog, dargs, dname) = crate::platform::local_shell();
    let wsl = wsl_exe();
    let found = command_for(
        e.shell.as_deref(),
        e.wsl_distro.as_deref(),
        cfg!(windows),
        wsl.as_deref(),
        &crate::platform::is_executable,
    );
    let (program, mut args, name, notice) = match found {
        Ok(Some((p, a, n))) => (p, a, n, None),
        Ok(None) => (dprog, dargs, dname, None),
        Err(m) => {
            let notice = format!("\"{}\": {m}; opened {dname} instead.", e.name);
            (dprog, dargs, dname, Some(notice))
        }
    };
    let is_wsl = e.wsl_distro.is_some() && notice.is_none();
    let working_directory = if is_wsl {
        // WSL takes a Linux start directory through `--cd`: `~` or an absolute Linux path.
        if let Some(d) = working_dir
            .as_deref()
            .filter(|d| *d == "~" || d.starts_with('/'))
        {
            args.extend(["--cd".to_string(), d.to_string()]);
        }
        None
    } else {
        dir.or(home)
    };
    (
        myterm_terminal::Command {
            program: Some(program),
            args,
            working_directory,
            env: local_term_env(e, cfg!(windows)),
            scrollback_max_bytes: None,
        },
        name,
        notice,
    )
}

/// The `TERM` a saved local shell session sets (TERM-126). Nothing on Windows, where cmd, PowerShell and WSL (by
/// default) never see it, and nothing for the default or a hand-edited invalid value (the PTY default applies).
fn local_term_env(e: &myterm_sessions::Entry, windows: bool) -> Vec<(String, String)> {
    match e.term_type() {
        Ok(t) if !windows && t != myterm_sessions::DEFAULT_TERM => {
            vec![("TERM".to_string(), t.to_string())]
        }
        _ => Vec::new(),
    }
}

/// Detects this machine's shells (blocking: run it off the UI thread).
pub fn detect() -> Vec<Profile> {
    let mut out: Vec<Profile> = Vec::new();
    let mut add = |path: PathBuf, name: Option<String>| {
        let s = path.to_string_lossy().into_owned();
        // Same program twice (/bin/zsh listed and found on PATH) is shown once.
        let canon = std::fs::canonicalize(&path).ok();
        let dup = out.iter().any(|p| {
            p.wsl_distro.is_none()
                && (p.path == s || canon.is_some() && std::fs::canonicalize(&p.path).ok() == canon)
        });
        if !dup && crate::platform::is_executable(&path) {
            out.push(Profile {
                name: name.unwrap_or_else(|| display_name(&s)),
                path: s,
                wsl_distro: None,
            });
        }
    };
    #[cfg(not(windows))]
    {
        if let Ok(text) = std::fs::read_to_string("/etc/shells") {
            for s in parse_etc_shells(&text) {
                add(PathBuf::from(s), None);
            }
        }
        for name in ["zsh", "bash", "fish", "nu", "pwsh"] {
            if let Some(p) = crate::platform::find_program(name) {
                add(p, None);
            }
        }
    }
    #[cfg(windows)]
    {
        let pf = crate::platform::program_files();
        let sys = crate::platform::system32();
        let mut candidates: Vec<(PathBuf, Option<&str>)> = Vec::new();
        for d in &pf {
            candidates.push((d.join("PowerShell\\7\\pwsh.exe"), None));
        }
        if let Some(p) = crate::platform::find_program("pwsh") {
            candidates.push((p, None));
        }
        if let Some(s) = &sys {
            candidates.push((s.join("WindowsPowerShell\\v1.0\\powershell.exe"), None));
            candidates.push((s.join("cmd.exe"), None));
        }
        for d in &pf {
            candidates.push((d.join("Git\\bin\\bash.exe"), None));
        }
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            candidates.push((
                PathBuf::from(local).join("Programs\\Git\\bin\\bash.exe"),
                None,
            ));
        }
        candidates.push((PathBuf::from("C:\\msys64\\usr\\bin\\bash.exe"), None));
        candidates.push((PathBuf::from("C:\\cygwin64\\bin\\bash.exe"), None));
        for (p, n) in candidates {
            add(p, n.map(str::to_string));
        }
        if let Some(wsl) = sys.map(|s| s.join("wsl.exe")).filter(|p| p.is_file()) {
            for d in wsl_distros(&wsl) {
                out.push(Profile {
                    name: format!("WSL · {d}"),
                    path: wsl.to_string_lossy().into_owned(),
                    wsl_distro: Some(d),
                });
            }
        }
    }
    out
}

/// Runs `wsl.exe -l -q` (no window, bounded output) and parses its list.
#[cfg(windows)]
fn wsl_distros(wsl: &Path) -> Vec<String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let out = std::process::Command::new(wsl)
        .args(["-l", "-q"])
        .env_remove("BW_SESSION")
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    match out {
        Ok(o) if o.status.success() && o.stdout.len() <= 64 * 1024 => parse_wsl_list(&o.stdout),
        _ => Vec::new(),
    }
}

/// `System32\wsl.exe` (Windows).
pub fn wsl_exe() -> Option<PathBuf> {
    crate::platform::system32().map(|s| s.join("wsl.exe"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// TERM-126: a local shell session's terminal type becomes its TERM outside Windows; the default and Windows
    /// shells add nothing, and an invalid hand-edited value never reaches the environment.
    #[test]
    fn local_sessions_set_their_terminal_type_outside_windows() {
        let mut e = myterm_sessions::entry("here", "", None, None);
        e.kind = myterm_sessions::Kind::Local;
        assert!(local_term_env(&e, false).is_empty());
        e.term = Some("vt220".into());
        assert_eq!(
            local_term_env(&e, false),
            [("TERM".to_string(), "vt220".to_string())]
        );
        assert!(local_term_env(&e, true).is_empty());
        e.term = Some("vt220\nPATH=/tmp".into());
        assert!(local_term_env(&e, false).is_empty());
    }

    #[test]
    fn etc_shells_sample() {
        let text = "# List of acceptable shells for chpass(1).\n#\n/bin/bash\n/bin/csh\n\n/bin/zsh   # default\n/opt/homebrew/bin/fish\n/bin/zsh\nnot-absolute\n";
        assert_eq!(
            parse_etc_shells(text),
            [
                "/bin/bash",
                "/bin/csh",
                "/bin/zsh",
                "/opt/homebrew/bin/fish"
            ]
        );
        assert!(parse_etc_shells("").is_empty());
    }

    fn utf16(s: &str, bom: bool) -> Vec<u8> {
        let mut b: Vec<u8> = if bom { vec![0xFF, 0xFE] } else { Vec::new() };
        for u in s.encode_utf16() {
            b.extend(u.to_le_bytes());
        }
        b
    }

    #[test]
    fn wsl_list_sample_utf16le() {
        let sample = utf16(
            "Ubuntu-24.04\r\ndocker-desktop\r\nkali-linux\r\n\r\n",
            false,
        );
        assert_eq!(
            parse_wsl_list(&sample),
            ["Ubuntu-24.04", "docker-desktop", "kali-linux"]
        );
        assert_eq!(parse_wsl_list(&utf16("Debian\r\n", true)), ["Debian"]);
        // The "no distributions" message is a sentence, not a name.
        let msg = utf16(
            "Windows Subsystem for Linux has no installed distributions.\r\n",
            false,
        );
        assert!(parse_wsl_list(&msg).is_empty());
        assert_eq!(
            parse_wsl_list(b"Ubuntu\nUbuntu\n"),
            ["Ubuntu"],
            "UTF-8 and duplicates"
        );
        assert!(parse_wsl_list(&utf16("-d\r\n", false)).is_empty());
        assert!(parse_wsl_list(&[0xFF]).is_empty());
    }

    #[test]
    fn shell_args_by_name() {
        assert_eq!(shell_args("/bin/zsh", false), ["-l"]);
        assert_eq!(shell_args("/opt/homebrew/bin/fish", false), ["-l"]);
        assert_eq!(shell_args("/usr/local/bin/pwsh", false), ["-NoLogo"]);
        assert!(shell_args("/usr/bin/python3", false).is_empty());
        assert_eq!(
            shell_args("C:\\Program Files\\Git\\bin\\bash.exe", true),
            ["--login", "-i"]
        );
        assert!(shell_args("C:\\Windows\\System32\\cmd.exe", true).is_empty());
        assert_eq!(
            display_name("C:\\Program Files\\Git\\bin\\bash.exe"),
            "Git Bash"
        );
        assert_eq!(
            display_name("C:\\Program Files\\PowerShell\\7\\pwsh.exe"),
            "PowerShell 7"
        );
        assert_eq!(display_name("/opt/homebrew/bin/nu"), "nushell");
    }

    #[test]
    fn command_for_validates_at_open_time() {
        let yes = |_: &Path| true;
        let no = |_: &Path| false;
        assert_eq!(command_for(None, None, false, None, &yes), Ok(None));
        // `/bin/zsh` is an absolute path on Unix only; on Windows it is refused like any relative path.
        if cfg!(windows) {
            assert!(command_for(Some("/bin/zsh"), None, false, None, &yes).is_err());
        } else {
            let (p, a, n) = command_for(Some("/bin/zsh"), None, false, None, &yes)
                .expect("ok")
                .expect("some");
            assert_eq!(
                (p.as_str(), a, n.as_str()),
                ("/bin/zsh", vec!["-l".to_string()], "zsh")
            );
        }
        assert!(command_for(Some("/gone/fish"), None, false, None, &no).is_err());
        assert!(
            command_for(Some("fish"), None, false, None, &yes).is_err(),
            "relative"
        );
        // WSL: Windows only, valid names only, wsl.exe must exist.
        let wsl = PathBuf::from("C:\\Windows\\System32\\wsl.exe");
        let (p, a, _) = command_for(None, Some("Ubuntu"), true, Some(&wsl), &yes)
            .expect("ok")
            .expect("some");
        assert_eq!(p, wsl.to_string_lossy());
        assert_eq!(a, ["-d", "Ubuntu"]);
        assert!(command_for(None, Some("Ubuntu"), false, Some(&wsl), &yes).is_err());
        assert!(command_for(None, Some("-e rm"), true, Some(&wsl), &yes).is_err());
        assert!(command_for(None, Some("Ubuntu"), true, Some(&wsl), &no).is_err());
    }

    #[test]
    fn a_chosen_shell_falls_back_to_the_system_one_with_a_notice() {
        let yes = |_: &Path| true;
        let no = |_: &Path| false;
        let system = || {
            (
                "system".to_string(),
                vec!["-l".to_string()],
                "system-sh".to_string(),
            )
        };
        // No choice: the system shell, quietly.
        let (p, a, n, notice) = with_fallback(command_for(None, None, false, None, &yes), system());
        assert_eq!(
            (p.as_str(), a, n.as_str(), notice),
            ("system", vec!["-l".to_string()], "system-sh", None)
        );
        // A usable choice runs itself.
        let wsl = PathBuf::from("C:\\Windows\\System32\\wsl.exe");
        let chosen = command_for(None, Some("Ubuntu"), true, Some(&wsl), &yes);
        let (p, a, n, notice) = with_fallback(chosen, system());
        assert_eq!(
            (p, a, n, notice),
            (
                wsl.to_string_lossy().into_owned(),
                vec!["-d".to_string(), "Ubuntu".to_string()],
                "WSL Ubuntu".to_string(),
                None
            )
        );
        // Gone: the system shell runs and the notice says what happened.
        let gone = if cfg!(windows) {
            "C:\\gone\\fish.exe"
        } else {
            "/gone/fish"
        };
        let chosen = command_for(Some(gone), None, cfg!(windows), None, &no);
        let (p, a, n, notice) = with_fallback(chosen, system());
        assert_eq!(
            (p.as_str(), a, n.as_str()),
            ("system", vec!["-l".to_string()], "system-sh")
        );
        let notice = notice.expect("a notice");
        assert!(
            notice.starts_with("Default shell: ")
                && notice.contains(gone)
                && notice.contains("opened system-sh instead."),
            "{notice}"
        );
    }

    #[test]
    fn detection_finds_at_least_one_shell_here() {
        // Every CI image (macOS, Linux, Windows) has at least one shell.
        let found = detect();
        assert!(!found.is_empty());
        assert!(
            found
                .iter()
                .all(|p| !p.name.is_empty() && Path::new(&p.path).is_absolute())
        );
    }

    /// TERM-111 acceptance 1 (Windows): shells installed in the standard locations are detected, missing ones are
    /// not listed, every listed profile is an executable (or a WSL distribution of `wsl.exe`), and no program is
    /// listed twice.
    #[cfg(windows)]
    #[test]
    fn windows_detection_lists_installed_shells_and_not_missing_ones() {
        let found = detect();
        assert!(!found.is_empty());
        for p in &found {
            assert!(Path::new(&p.path).is_absolute(), "{}", p.path);
            match &p.wsl_distro {
                Some(d) => {
                    assert!(valid_wsl_distro(d), "{d}");
                    assert_eq!(Some(PathBuf::from(&p.path)), wsl_exe(), "WSL runs wsl.exe");
                }
                None => assert!(
                    crate::platform::is_executable(Path::new(&p.path)),
                    "{} is not executable",
                    p.path
                ),
            }
        }
        // System32 always has cmd.exe and Windows PowerShell.
        let sys = crate::platform::system32().expect("SystemRoot");
        for (path, name) in [
            (sys.join("cmd.exe"), "cmd"),
            (
                sys.join("WindowsPowerShell\\v1.0\\powershell.exe"),
                "Windows PowerShell",
            ),
        ] {
            assert!(path.is_file(), "{}", path.display());
            assert!(
                found
                    .iter()
                    .any(|p| p.name == name && p.path == path.to_string_lossy()),
                "{name} not detected"
            );
        }
        // PowerShell 7: listed when Program Files or PATH has it, never when neither does.
        let mut pwsh: Vec<PathBuf> = crate::platform::program_files()
            .iter()
            .map(|d| d.join("PowerShell\\7\\pwsh.exe"))
            .collect();
        pwsh.extend(crate::platform::find_program("pwsh"));
        assert_eq!(
            found.iter().any(|p| p.name == "PowerShell 7"),
            pwsh.iter().any(|p| crate::platform::is_executable(p)),
            "PowerShell 7 detection matches the installed copies"
        );
        // Git Bash: the same for the Program Files and per-user locations detection looks at.
        let mut git: Vec<PathBuf> = crate::platform::program_files()
            .iter()
            .map(|d| d.join("Git\\bin\\bash.exe"))
            .collect();
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            git.push(PathBuf::from(local).join("Programs\\Git\\bin\\bash.exe"));
        }
        assert_eq!(
            found.iter().any(|p| p.name == "Git Bash"),
            git.iter().any(|p| crate::platform::is_executable(p)),
            "Git Bash detection matches the installed copies"
        );
        // MSYS2 and Cygwin: fixed paths only.
        for (path, name) in [
            (PathBuf::from("C:\\msys64\\usr\\bin\\bash.exe"), "MSYS2"),
            (PathBuf::from("C:\\cygwin64\\bin\\bash.exe"), "Cygwin"),
        ] {
            assert_eq!(
                found.iter().any(|p| p.name == name),
                crate::platform::is_executable(&path),
                "{name} detection"
            );
        }
        let mut programs: Vec<&str> = found
            .iter()
            .filter(|p| p.wsl_distro.is_none())
            .map(|p| p.path.as_str())
            .collect();
        let listed = programs.len();
        programs.sort_unstable();
        programs.dedup();
        assert_eq!(programs.len(), listed, "a program is listed once");
    }

    /// SESS-109: a local shell's start directory expands `${session}` (and the other fields) before it is used.
    #[test]
    fn session_working_directory_expands_session_variables() {
        let mut e = myterm_sessions::entry("web-1", "", None, None);
        e.kind = myterm_sessions::Kind::Local;
        e.working_dir = Some("${session}/repo".into());
        let (cmd, _, _) = session_command(&e);
        let dir = cmd.working_directory.expect("a working directory");
        let s = dir.to_string_lossy().replace('\\', "/");
        assert!(s.contains("web-1/repo"), "{s}");
    }
}
