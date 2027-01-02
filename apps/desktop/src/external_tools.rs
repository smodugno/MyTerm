//! SESS-115: external tools — a user-defined local program run for a saved session with structured argv.
//!
//! Arguments expand only `${host}`, `${port}`, `${user}` and `${session}`; secret names are refused, nothing is
//! shell-interpolated (the program is spawned directly with an argument vector), each tool asks for confirmation on
//! its first run, and the definitions live in the local profile (`external-tools.toml`), never in shared files.

use myterm_sessions::{Entry, Kind};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// The variables an external tool argument may use.
pub const VARIABLES: [&str; 4] = ["host", "port", "user", "session"];

/// The most tools accepted (keeps the session menu compact).
pub const MAX_TOOLS: usize = 12;

/// One external tool: a local program and its argument templates.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExternalTool {
    pub name: String,
    pub program: String,
    #[serde(default)]
    pub args: Vec<String>,
    /// False until the user accepted the first-run confirmation card for this tool.
    #[serde(default)]
    pub confirmed: bool,
}

/// All external tools (the contents of the local `external-tools.toml`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct ToolSet {
    #[serde(default)]
    pub tools: Vec<ExternalTool>,
}

impl ToolSet {
    pub fn get(&self, name: &str) -> Option<&ExternalTool> {
        self.tools.iter().find(|t| t.name == name)
    }

    pub fn get_mut(&mut self, name: &str) -> Option<&mut ExternalTool> {
        self.tools.iter_mut().find(|t| t.name == name)
    }

    /// Add a tool after validation; the name must be unique.
    pub fn add(
        &mut self,
        name: &str,
        program: &str,
        args_line: &str,
    ) -> Result<ExternalTool, String> {
        let name = name.trim();
        if name.is_empty() {
            return Err("Give the tool a name.".into());
        }
        if name.chars().count() > 60 {
            return Err("The tool name is too long (at most 60 characters).".into());
        }
        if self.tools.iter().any(|t| t.name == name) {
            return Err(format!("A tool named \"{name}\" already exists."));
        }
        if self.tools.len() >= MAX_TOOLS {
            return Err(format!(
                "At most {MAX_TOOLS} external tools can be defined."
            ));
        }
        let program = program.trim();
        if program.is_empty() {
            return Err(
                "Enter the local program to run (a full path or a program on PATH).".into(),
            );
        }
        if program.contains("${") {
            return Err("The program path can't use variables; put them in the arguments.".into());
        }
        let args = parse_args(args_line)?;
        for a in &args {
            check_template(a)?;
        }
        let tool = ExternalTool {
            name: name.to_string(),
            program: program.to_string(),
            args,
            confirmed: false,
        };
        self.tools.push(tool.clone());
        Ok(tool)
    }

    pub fn remove(&mut self, name: &str) -> bool {
        let n = self.tools.len();
        self.tools.retain(|t| t.name != name);
        self.tools.len() != n
    }

    /// The tools for one session menu: at most [`MAX_TOOLS`].
    pub fn menu_tools(&self) -> &[ExternalTool] {
        &self.tools[..self.tools.len().min(MAX_TOOLS)]
    }
}

/// Split an argument line into argv entries. Whitespace separates; single and double quotes group; a backslash
/// escapes the next character outside single quotes. Never goes through a shell.
pub fn parse_args(line: &str) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut has = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\'' => {
                has = true;
                let mut closed = false;
                for q in chars.by_ref() {
                    if q == '\'' {
                        closed = true;
                        break;
                    }
                    cur.push(q);
                }
                if !closed {
                    return Err("Unclosed single quote in the arguments.".into());
                }
            }
            '"' => {
                has = true;
                let mut closed = false;
                while let Some(q) = chars.next() {
                    match q {
                        '"' => {
                            closed = true;
                            break;
                        }
                        '\\' => {
                            if let Some(e) = chars.next() {
                                cur.push(e);
                            }
                        }
                        _ => cur.push(q),
                    }
                }
                if !closed {
                    return Err("Unclosed double quote in the arguments.".into());
                }
            }
            '\\' => {
                has = true;
                if let Some(e) = chars.next() {
                    cur.push(e);
                }
            }
            c if c.is_whitespace() => {
                if has {
                    out.push(std::mem::take(&mut cur));
                    has = false;
                }
            }
            c => {
                has = true;
                cur.push(c);
            }
        }
    }
    if has {
        out.push(cur);
    }
    Ok(out)
}

/// Check a whole argument template for mistakes without a session context (unknown/secret variables, unclosed `${`).
pub fn check_template(template: &str) -> Result<(), String> {
    let mut rest = template;
    while let Some(start) = rest.find("${") {
        let after = &rest[start + 2..];
        let Some(end) = after.find('}') else {
            return Err("Unclosed ${ in an argument: close it with }.".into());
        };
        check_name(&after[..end])?;
        rest = &after[end + 1..];
    }
    Ok(())
}

fn check_name(name: &str) -> Result<(), String> {
    let lower = name.to_ascii_lowercase();
    let looks_secret = ["pass", "secret", "token", "credential", "keychain"]
        .iter()
        .any(|w| lower.contains(w));
    if looks_secret {
        return Err(format!(
            "${{{name}}} is not allowed: external tools never receive passwords or secrets."
        ));
    }
    if !VARIABLES.contains(&name) {
        return Err(format!(
            "Unknown variable ${{{name}}}: only ${{host}}, ${{port}}, ${{user}} and ${{session}} are available."
        ));
    }
    Ok(())
}

/// The session fields an external tool sees.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolContext {
    pub host: String,
    pub port: String,
    pub user: String,
    pub session: String,
}

impl ToolContext {
    /// Build the context from a saved session. The port follows the session kind when none is set.
    pub fn for_entry(e: &Entry) -> ToolContext {
        let port = e.port.unwrap_or(match e.kind {
            Kind::Telnet => myterm_sessions::TELNET_PORT,
            Kind::Rdp => 3389,
            Kind::Vnc => 5900,
            _ => 22,
        });
        ToolContext {
            host: e.host.trim().to_string(),
            port: port.to_string(),
            user: e.user.clone().unwrap_or_default(),
            session: e.name.clone(),
        }
    }

    fn value(&self, name: &str) -> &str {
        match name {
            "host" => &self.host,
            "port" => &self.port,
            "user" => &self.user,
            "session" => &self.session,
            _ => "",
        }
    }
}

/// Expand one argument template with the session context. Unknown and secret variables are errors.
pub fn expand_arg(template: &str, ctx: &ToolContext) -> Result<String, String> {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(start) = rest.find("${") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        let Some(end) = after.find('}') else {
            return Err("Unclosed ${ in an argument: close it with }.".into());
        };
        let name = &after[..end];
        check_name(name)?;
        out.push_str(ctx.value(name));
        rest = &after[end + 1..];
    }
    out.push_str(rest);
    Ok(out)
}

/// The expanded argv for `tool` (without the program), ready for `Command::args` — no shell.
pub fn argv(tool: &ExternalTool, ctx: &ToolContext) -> Result<Vec<String>, String> {
    tool.args.iter().map(|a| expand_arg(a, ctx)).collect()
}

/// Every expanded line of the first-run confirmation card.
pub fn confirm_lines(tool: &ExternalTool, ctx: &ToolContext) -> Result<Vec<String>, String> {
    let args = argv(tool, ctx)?;
    let mut lines = vec![
        format!("Session: {} ({})", ctx.session, ctx.host),
        format!("Program: {}", tool.program),
    ];
    if args.is_empty() {
        lines.push("Arguments: (none)".into());
    } else {
        for (i, a) in args.iter().enumerate() {
            lines.push(format!("Argument {}: {a}", i + 1));
        }
    }
    lines.push("The program runs directly with these arguments; no shell is used.".into());
    Ok(lines)
}

/// Whether this run must ask for the first-run confirmation.
pub fn needs_confirm(tool: &ExternalTool) -> bool {
    !tool.confirmed
}

/// Run the tool directly (no shell): `program` with the expanded argv, detached from MyTerm's UI.
pub fn run(tool: &ExternalTool, ctx: &ToolContext) -> Result<(), String> {
    let args = argv(tool, ctx)?;
    std::process::Command::new(&tool.program)
        .args(&args)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Couldn't start {}: {e}", tool.program))
}

/// Where the local tool definitions live (`external-tools.toml` in the data folder).
pub fn path() -> Option<PathBuf> {
    myterm_sessions::data_dir().map(|d| d.join("external-tools.toml"))
}

pub fn load_from(path: &Path) -> Result<ToolSet, String> {
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(ToolSet::default()),
        Err(e) => return Err(e.to_string()),
    };
    toml::from_str(&text).map_err(|e| e.to_string())
}

pub fn save_to(set: &ToolSet, path: &Path) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let text = toml::to_string_pretty(set).map_err(|e| e.to_string())?;
    myterm_paths::store::write_atomic(path, text.as_bytes(), true).map_err(|e| e.to_string())
}

pub fn load() -> ToolSet {
    match path() {
        Some(p) => load_from(&p).unwrap_or_default(),
        None => ToolSet::default(),
    }
}

pub fn save(set: &ToolSet) -> Result<(), String> {
    match path() {
        Some(p) => save_to(set, &p),
        None => Err("No data folder to save external tools into.".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx() -> ToolContext {
        ToolContext {
            host: "sw1.example.net".into(),
            port: "2222".into(),
            user: "admin".into(),
            session: "Core switch".into(),
        }
    }

    fn tool(name: &str, program: &str, args: &[&str]) -> ExternalTool {
        ExternalTool {
            name: name.into(),
            program: program.into(),
            args: args.iter().map(|s| s.to_string()).collect(),
            confirmed: false,
        }
    }

    #[test]
    fn parsing_args_keeps_structured_argv() {
        assert_eq!(parse_args("").unwrap(), Vec::<String>::new());
        assert_eq!(
            parse_args("--host ${host}  --user \"two words\"").unwrap(),
            vec!["--host", "${host}", "--user", "two words"]
        );
        assert_eq!(
            parse_args("'single quoted' a\\ b \"esc\\\"x\"").unwrap(),
            vec!["single quoted", "a b", "esc\"x"]
        );
        assert!(parse_args("\"unclosed").is_err());
        assert!(parse_args("'unclosed").is_err());
        assert_eq!(parse_args("a '' b").unwrap(), vec!["a", "", "b"]);
    }

    #[test]
    fn expansion_allows_only_the_documented_variables() {
        let c = ctx();
        assert_eq!(
            expand_arg("${user}@${host}:${port} [${session}]", &c).unwrap(),
            "admin@sw1.example.net:2222 [Core switch]"
        );
        assert_eq!(expand_arg("plain", &c).unwrap(), "plain");
        assert!(expand_arg("${password}", &c).is_err());
        assert!(expand_arg("${PASSWORD}", &c).is_err());
        assert!(expand_arg("${secret}", &c).is_err());
        assert!(expand_arg("${token}", &c).is_err());
        assert!(expand_arg("${credential}", &c).is_err());
        assert!(expand_arg("${env:HOME}", &c).is_err());
        assert!(expand_arg("${bogus}", &c).is_err());
        assert!(expand_arg("${host", &c).is_err());
    }

    #[test]
    fn entry_context_and_port_defaults() {
        let e = Entry {
            name: "sw".into(),
            host: " 10.0.0.1 ".into(),
            user: Some("ops".into()),
            ..Entry::default()
        };
        let c = ToolContext::for_entry(&e);
        assert_eq!(c.host, "10.0.0.1");
        assert_eq!(c.user, "ops");
        assert_eq!(c.port, "22");
        assert_eq!(c.session, "sw");
        let tel = Entry {
            name: "t".into(),
            host: "h".into(),
            kind: Kind::Telnet,
            ..Entry::default()
        };
        assert_eq!(ToolContext::for_entry(&tel).port, "23");
        let t = Entry {
            name: "t".into(),
            host: "h".into(),
            port: Some(2323),
            ..Entry::default()
        };
        assert_eq!(ToolContext::for_entry(&t).port, "2323");
    }

    #[test]
    fn toolset_add_validates_and_removes() {
        let mut set = ToolSet::default();
        let t = set.add("ping", "ping", "-c 1 ${host}").unwrap();
        assert_eq!(t.args, vec!["-c", "1", "${host}"]);
        assert!(needs_confirm(&t));
        assert!(set.add("ping", "ping", "").is_err());
        assert!(set.add("", "ping", "").is_err());
        assert!(set.add("bad", "ping", "${password}").is_err());
        assert!(set.add("bad2", "ping", "${nope}").is_err());
        assert!(set.add("bad3", "ping ${host}", "").is_err());
        assert!(set.add("bad4", "ping", "\"unclosed").is_err());
        assert!(set.add("tracer", "/usr/bin/traceroute", "${host}").is_ok());
        assert_eq!(set.tools.len(), 2);
        assert!(set.get("ping").is_some());
        assert!(set.remove("ping"));
        assert!(set.get("ping").is_none());
        assert!(!set.remove("ping"));
    }

    #[test]
    fn first_run_confirmation_names_session_and_host() {
        let c = ctx();
        let mut t = tool("ping", "ping", &["-c", "1", "${host}"]);
        assert!(needs_confirm(&t));
        let lines = confirm_lines(&t, &c).unwrap();
        assert!(lines[0].contains("Core switch") && lines[0].contains("sw1.example.net"));
        assert!(lines.iter().any(|l| l == "Argument 2: 1"), "{lines:?}");
        assert!(
            lines.iter().any(|l| l == "Argument 3: sw1.example.net"),
            "{lines:?}"
        );
        assert_eq!(argv(&t, &c).unwrap(), vec!["-c", "1", "sw1.example.net"]);
        t.confirmed = true;
        assert!(!needs_confirm(&t));
    }

    #[test]
    fn round_trip_through_a_local_file() {
        let dir =
            std::env::temp_dir().join(format!("myterm-tools-{}-roundtrip", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let file = dir.join("external-tools.toml");
        assert_eq!(
            load_from(&file).unwrap(),
            ToolSet::default(),
            "missing file means no tools"
        );
        let mut set = ToolSet::default();
        set.add("ping", "ping", "-c 1 ${host}").unwrap();
        set.tools[0].confirmed = true;
        save_to(&set, &file).unwrap();
        let back = load_from(&file).unwrap();
        assert_eq!(back, set);
        assert!(back.get("ping").unwrap().confirmed);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn menu_tools_are_capped() {
        let mut set = ToolSet::default();
        for i in 0..MAX_TOOLS {
            set.tools.push(tool(&format!("t{i}"), "echo", &[]));
        }
        assert_eq!(set.menu_tools().len(), MAX_TOOLS);
        assert!(set.add("extra", "echo", "").is_err());
    }
}
