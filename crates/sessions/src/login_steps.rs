//! Login scripts: wait for a prompt, then send literal steps or the saved credential.
//!
//! A login script is a small, ordered list of steps stored as text in the session (never a secret):
//!
//! ```text
//! wait "Password:" 30000
//! send-secret
//! send "uname -a"
//! ```
//!
//! `wait` looks for a literal prompt; `send` writes literal bytes; `send-secret` releases the session's saved
//! credential into the prompt. The runner never invents a prompt: a timeout or a different secret prompt stops
//! it with a neutral note, and a PROD session shows the steps before the first run. The desktop drives the
//! runner from the pane's output; this module is pure so the timing, matching and secret handling are testable
//! without a terminal.

use serde::{Deserialize, Serialize};
use std::time::Duration;

/// The largest number of steps in one script (a typo loop must not be able to build an endless one).
pub const MAX_STEPS: usize = 64;
/// The default wait timeout when a step does not give one.
pub const DEFAULT_TIMEOUT_MS: u64 = 30_000;
/// Longest accepted prompt pattern and sent line, so a broken session file cannot make the runner huge.
pub const MAX_PATTERN_CHARS: usize = 512;
pub const MAX_TEXT_CHARS: usize = 4096;

/// One login step.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Step {
    /// Wait until `pattern` appears (a literal substring), then continue. `timeout_ms` defaults to
    /// [`DEFAULT_TIMEOUT_MS`].
    WaitFor {
        pattern: String,
        #[serde(default)]
        timeout_ms: u64,
    },
    /// Send literal text (no trailing Enter unless the text has one).
    Send { text: String },
    /// Send the session's saved credential (the credential id stored on the session), followed by Enter.
    /// The secret itself is never part of this value or of the session file.
    SendSecret,
}

impl Step {
    /// The timeout this wait uses, defaulting to [`DEFAULT_TIMEOUT_MS`].
    pub fn timeout_ms(&self) -> u64 {
        match self {
            Step::WaitFor { timeout_ms, .. } => {
                if *timeout_ms == 0 {
                    DEFAULT_TIMEOUT_MS
                } else {
                    *timeout_ms
                }
            }
            Step::Send { .. } | Step::SendSecret => DEFAULT_TIMEOUT_MS,
        }
    }
}

/// A login script: an ordered step list plus whether a saved secret may be sent without a press on a non-PROD
/// session. PROD always asks (acceptance 2).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct LoginSteps {
    pub steps: Vec<Step>,
    #[serde(default)]
    pub auto_secret: bool,
}

impl LoginSteps {
    /// Parse the editable text format. Blank lines and `#` comments are ignored; a line is
    /// `wait <pattern> [<timeout-ms>]`, `send <text>`, `send-secret`, or `auto-secret on|off`.
    /// The pattern may be quoted to keep spaces; an unquoted wait pattern is the text before an optional
    /// trailing timeout number.
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut steps = Vec::new();
        let mut auto_secret = false;
        for (lineno, raw) in text.lines().enumerate() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (keyword, rest) = line
                .split_once(char::is_whitespace)
                .map(|(k, r)| (k.to_ascii_lowercase(), r.trim()))
                .unwrap_or((line.to_ascii_lowercase(), ""));
            match keyword.as_str() {
                "wait" => {
                    let (pattern, timeout_ms) = parse_wait(rest, lineno + 1)?;
                    steps.push(Step::WaitFor {
                        pattern,
                        timeout_ms,
                    });
                }
                "send" => {
                    let text = unquote(rest);
                    if text.is_empty() {
                        return Err(format!("line {}: send needs text", lineno + 1));
                    }
                    steps.push(Step::Send {
                        text: text.to_string(),
                    });
                }
                "send-secret" => steps.push(Step::SendSecret),
                "auto-secret" => {
                    auto_secret = match rest {
                        "on" => true,
                        "off" => false,
                        other => {
                            return Err(format!(
                                "line {}: auto-secret expects on or off, got {other:?}",
                                lineno + 1
                            ));
                        }
                    };
                }
                other => {
                    return Err(format!(
                        "line {}: unknown step {other:?} (use wait, send, send-secret or auto-secret)",
                        lineno + 1
                    ));
                }
            }
        }
        let steps = LoginSteps { steps, auto_secret };
        steps.validate()?;
        Ok(steps)
    }

    /// Structural limits: at least one step, at most [`MAX_STEPS`], printable patterns/text, sane timeouts.
    pub fn validate(&self) -> Result<(), String> {
        if self.steps.is_empty() {
            return Err("a login script needs at least one step".into());
        }
        if self.steps.len() > MAX_STEPS {
            return Err(format!("a login script can hold at most {MAX_STEPS} steps"));
        }
        for (i, step) in self.steps.iter().enumerate() {
            match step {
                Step::WaitFor {
                    pattern,
                    timeout_ms,
                } => {
                    if pattern.is_empty() {
                        return Err(format!("step {} waits for an empty pattern", i + 1));
                    }
                    if pattern.chars().count() > MAX_PATTERN_CHARS {
                        return Err(format!("step {} waits for a too-long pattern", i + 1));
                    }
                    if pattern.chars().any(|c| c.is_control()) {
                        return Err(format!(
                            "step {} waits for a pattern with a control character",
                            i + 1
                        ));
                    }
                    let timeout = if *timeout_ms == 0 {
                        DEFAULT_TIMEOUT_MS
                    } else {
                        *timeout_ms
                    };
                    if !(1_000..=600_000).contains(&timeout) {
                        return Err(format!(
                            "step {} timeout must be between 1000 and 600000 ms",
                            i + 1
                        ));
                    }
                }
                Step::Send { text } => {
                    if text.is_empty() {
                        return Err(format!("step {} sends an empty line", i + 1));
                    }
                    if text.chars().count() > MAX_TEXT_CHARS {
                        return Err(format!("step {} sends a too-long line", i + 1));
                    }
                    if text.chars().any(|c| c.is_control() && c != '\t') {
                        return Err(format!(
                            "step {} sends a line with a control character",
                            i + 1
                        ));
                    }
                }
                Step::SendSecret => {}
            }
        }
        Ok(())
    }

    /// The steps as a visible list, one per line, for the pane and the editor.
    pub fn describe(&self) -> Vec<String> {
        self.steps
            .iter()
            .enumerate()
            .map(|(i, step)| match step {
                Step::WaitFor {
                    pattern,
                    timeout_ms,
                } => format!(
                    "{}: wait for {:?}{}",
                    i + 1,
                    pattern,
                    if *timeout_ms == 0 {
                        String::new()
                    } else {
                        format!(" ({} ms)", timeout_ms)
                    }
                ),
                Step::Send { text } => format!("{}: send {text:?}", i + 1),
                Step::SendSecret => format!("{}: send-secret (saved password)", i + 1),
            })
            .collect()
    }
}

/// Parse `wait <pattern> [<timeout-ms>]`. A quoted pattern keeps spaces; otherwise the last whitespace-separated
/// token is a timeout when it is all digits.
fn parse_wait(rest: &str, lineno: usize) -> Result<(String, u64), String> {
    let (pattern, timeout) = if let Some(stripped) = rest.strip_prefix('"') {
        let end = stripped
            .find('"')
            .ok_or_else(|| format!("line {lineno}: unterminated quoted pattern"))?;
        let pattern = &stripped[..end];
        let tail = stripped[end + 1..].trim();
        let timeout = if tail.is_empty() {
            0
        } else {
            tail.parse::<u64>()
                .map_err(|_| format!("line {lineno}: bad timeout {tail:?}"))?
        };
        (pattern.to_string(), timeout)
    } else {
        let mut parts = rest.split_whitespace();
        let first = parts
            .next()
            .ok_or_else(|| format!("line {lineno}: wait needs a pattern"))?;
        match parts.next() {
            Some(second) if second.chars().all(|c| c.is_ascii_digit()) => {
                if parts.next().is_some() {
                    return Err(format!("line {lineno}: too many tokens after the timeout"));
                }
                (
                    first.to_string(),
                    second
                        .parse()
                        .map_err(|_| format!("line {lineno}: bad timeout"))?,
                )
            }
            _ => (rest.to_string(), 0),
        }
    };
    if pattern.is_empty() {
        return Err(format!("line {lineno}: wait needs a pattern"));
    }
    Ok((pattern.to_string(), timeout))
}

/// Strip one pair of matching double quotes around `text` (the editable format's quoting), leaving inner
/// quotes alone.
fn unquote(text: &str) -> &str {
    let t = text.trim();
    if t.len() >= 2 && t.starts_with('"') && t.ends_with('"') {
        &t[1..t.len() - 1]
    } else {
        t
    }
}

/// Why a runner stopped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StopCode {
    /// No prompt by the step's timeout.
    Timeout,
    /// A secret-looking prompt arrived that the current step did not ask for.
    UnexpectedPrompt,
    /// The script was empty or failed validation (defensive; `parse` rejects these).
    Invalid,
    /// The pane closed before the script finished.
    Exited,
}

impl StopCode {
    pub fn message(self) -> &'static str {
        match self {
            StopCode::Timeout => "the login script stopped: the expected prompt did not arrive",
            StopCode::UnexpectedPrompt => {
                "the login script stopped: a different password prompt appeared"
            }
            StopCode::Invalid => "the login script is invalid",
            StopCode::Exited => "the login script stopped: the session closed",
        }
    }
}

/// A stop result with a neutral, secret-free note (acceptance 3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stop {
    pub code: StopCode,
    pub step: Option<usize>,
}

impl Stop {
    fn new(code: StopCode, step: Option<usize>) -> Self {
        Self { code, step }
    }
    pub fn message(&self) -> String {
        match self.code {
            StopCode::Timeout => match self.step {
                Some(step) => format!(
                    "the login script stopped at step {step}: the expected prompt did not arrive"
                ),
                None => StopCode::Timeout.message().to_string(),
            },
            StopCode::UnexpectedPrompt => match self.step {
                Some(step) => format!(
                    "the login script stopped at step {step}: a different password prompt appeared"
                ),
                None => StopCode::UnexpectedPrompt.message().to_string(),
            },
            StopCode::Invalid => StopCode::Invalid.message().to_string(),
            StopCode::Exited => StopCode::Exited.message().to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Phase {
    /// PROD: show the steps and wait for an explicit start.
    Preview,
    /// Waiting for step `index` to appear in the output.
    Waiting(usize),
    /// The action for step `index` was returned and has not been acknowledged yet.
    Awaiting(usize),
    Done,
    Stopped(Stop),
}

/// What the runner wants the desktop to do next.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// Write these bytes to the pane (literal `send`).
    Send(Vec<u8>),
    /// Release the saved credential into the prompt (the desktop owns the secret and its safety gates).
    /// `auto` is false when the session is PROD or the script did not opt in, so the desktop must wait for a
    /// deliberate one-press instead of releasing the secret by itself.
    SendSecret { auto: bool },
    /// A PROD script's steps, before the first run (the desktop shows them and asks for a start).
    Preview,
    /// The script finished.
    Done,
    /// The script stopped; the desktop shows `stop.message` and sends nothing else.
    Stop(Stop),
}

/// A login-script runner. Feed it output as it arrives; it returns at most one action, and the desktop calls
/// [`Runner::ack`] after performing it (or after the user pressed the one-press button).
pub struct Runner {
    steps: LoginSteps,
    index: usize,
    phase: Phase,
    deadline: Option<u64>,
    buffer: String,
    prod: bool,
}

impl Runner {
    /// Start a script. On PROD the runner stops in [`Phase::Preview`] and returns [`Action::Preview`] once;
    /// [`Runner::start`] begins it after the user confirms. On non-PROD it begins waiting immediately.
    pub fn new(steps: LoginSteps, now_ms: u64, prod: bool) -> Self {
        let mut runner = Self {
            steps,
            index: 0,
            phase: Phase::Preview,
            deadline: None,
            buffer: String::new(),
            prod,
        };
        if prod {
            runner.phase = Phase::Preview;
        } else {
            runner.begin(now_ms);
        }
        runner
    }

    /// The parsed steps (for the visible list).
    pub fn steps(&self) -> &[Step] {
        &self.steps.steps
    }

    /// Whether the script is waiting for a prompt, sending, or done/stopped.
    pub fn phase(&self) -> Phase {
        self.phase.clone()
    }

    /// The stop, when stopped.
    pub fn stop(&self) -> Option<&Stop> {
        match self.phase {
            Phase::Stopped(ref stop) => Some(stop),
            _ => None,
        }
    }

    /// Whether the runner is waiting for a saved secret to be released (one-press or auto).
    pub fn awaiting_secret(&self) -> bool {
        matches!(self.phase, Phase::Awaiting(_))
            && matches!(self.steps.steps.get(self.index), Some(Step::SendSecret))
    }

    /// The visible step list, for a PROD preview or a status line.
    pub fn describe(&self) -> Vec<String> {
        self.steps.describe()
    }

    /// Begin a PROD preview after the user confirmed. Returns the first action (or `None` while waiting).
    pub fn start(&mut self, now_ms: u64) -> Option<Action> {
        if !matches!(self.phase, Phase::Preview) {
            return None;
        }
        self.begin(now_ms);
        self.step(now_ms)
    }

    fn begin(&mut self, now_ms: u64) {
        self.index = 0;
        let timeout = self
            .steps
            .steps
            .first()
            .map(|s| s.timeout_ms())
            .unwrap_or(DEFAULT_TIMEOUT_MS);
        self.phase = Phase::Waiting(0);
        self.deadline = Some(now_ms.saturating_add(timeout));
    }

    /// Feed output. Returns an action when one is due, otherwise `None`. `now_ms` is the caller's clock
    /// (testable without sleeping).
    pub fn feed(&mut self, text: &str, now_ms: u64) -> Option<Action> {
        if matches!(self.phase, Phase::Done | Phase::Stopped(_)) {
            return None;
        }
        if matches!(self.phase, Phase::Preview) {
            return Some(Action::Preview);
        }
        self.buffer.push_str(text);
        // Keep the buffer bounded: a login script is about the next prompt, not the whole scrollback.
        const MAX_BUFFER: usize = 64 * 1024;
        if self.buffer.len() > MAX_BUFFER {
            let keep = self.buffer.len() - MAX_BUFFER;
            if let Some(idx) = self.buffer[..keep].char_indices().nth(1).map(|(i, _)| i) {
                self.buffer.drain(..idx);
            }
        }
        self.step(now_ms)
    }

    /// Acknowledge the last action after it was performed (bytes written, or the user pressed the button).
    /// Returns the next action, if any.
    pub fn ack(&mut self, now_ms: u64) -> Option<Action> {
        let Phase::Awaiting(index) = self.phase else {
            return None;
        };
        self.index = index + 1;
        self.advance(now_ms)
    }

    fn advance(&mut self, now_ms: u64) -> Option<Action> {
        if self.index >= self.steps.steps.len() {
            self.phase = Phase::Done;
            return Some(Action::Done);
        }
        match &self.steps.steps[self.index] {
            Step::Send { text } => {
                self.phase = Phase::Awaiting(self.index);
                Some(Action::Send(text.as_bytes().to_vec()))
            }
            Step::SendSecret => {
                self.phase = Phase::Awaiting(self.index);
                let auto = self.steps.auto_secret && !self.prod;
                Some(Action::SendSecret { auto })
            }
            Step::WaitFor { .. } => {
                let timeout = self.steps.steps[self.index].timeout_ms();
                self.phase = Phase::Waiting(self.index);
                self.deadline = Some(now_ms.saturating_add(timeout));
                self.step(now_ms)
            }
        }
    }

    fn step(&mut self, now_ms: u64) -> Option<Action> {
        let Phase::Waiting(index) = self.phase else {
            return None;
        };
        let pattern = self.wait_pattern(index)?;
        if let Some(pos) = self.buffer.find(pattern) {
            self.buffer.drain(..pos + pattern.len());
            self.index = index + 1;
            return self.advance(now_ms);
        }
        if now_ms >= self.deadline.unwrap_or(u64::MAX) {
            self.phase = Phase::Stopped(Stop::new(StopCode::Timeout, Some(index + 1)));
            return Some(Action::Stop(Stop::new(StopCode::Timeout, Some(index + 1))));
        }
        if looks_like_unexpected_prompt(&self.buffer, pattern) {
            self.phase = Phase::Stopped(Stop::new(StopCode::UnexpectedPrompt, Some(index + 1)));
            return Some(Action::Stop(Stop::new(
                StopCode::UnexpectedPrompt,
                Some(index + 1),
            )));
        }
        None
    }

    fn wait_pattern(&self, index: usize) -> Option<&str> {
        match self.steps.steps.get(index) {
            Some(Step::WaitFor { pattern, .. }) => Some(pattern),
            _ => None,
        }
    }
}

/// A secret-looking prompt in `text`, used to abort on the wrong prompt.
fn looks_like_unexpected_prompt(text: &str, expected: &str) -> bool {
    if text.contains(expected) {
        return false;
    }
    let lower = text.to_lowercase();
    const HINTS: &[&str] = &[
        "password",
        "passphrase",
        "old password",
        "new password",
        "verification code",
        "one-time code",
        "pin:",
        "credential",
    ];
    HINTS.iter().any(|hint| lower.contains(hint))
}

/// The remaining time on a wait, for tests/status.
pub fn ms_left(runner: &Runner, now_ms: u64) -> Option<u64> {
    match runner.phase {
        Phase::Waiting(_) => runner.deadline.map(|d| d.saturating_sub(now_ms)),
        _ => None,
    }
}

/// A duration helper for callers that have `std::time::Duration`.
pub fn timeout_duration(ms: u64) -> Duration {
    Duration::from_millis(ms)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn steps(text: &str) -> LoginSteps {
        LoginSteps::parse(text).expect("valid script")
    }

    #[test]
    fn parses_wait_send_and_secret_steps() {
        let script = steps(
            "# root login\nwait \"Password:\" 30000\nsend-secret\nsend \"uptime\"\nauto-secret on\n",
        );
        assert_eq!(script.steps.len(), 3);
        assert!(script.auto_secret);
        assert!(
            matches!(&script.steps[0], Step::WaitFor { pattern, timeout_ms: 30_000 } if pattern == "Password:")
        );
        assert!(matches!(&script.steps[1], Step::SendSecret));
        assert!(matches!(&script.steps[2], Step::Send { text } if text == "uptime"));
    }

    #[test]
    fn accepts_an_unquoted_pattern_with_a_trailing_timeout() {
        let script = steps("wait Password: 5000\nsend x\n");
        assert!(
            matches!(&script.steps[0], Step::WaitFor { pattern, timeout_ms: 5_000 } if pattern == "Password:")
        );
    }

    #[test]
    fn rejects_empty_unknown_and_too_many_steps() {
        assert!(LoginSteps::parse("").is_err());
        assert!(LoginSteps::parse("wait\n").is_err());
        assert!(LoginSteps::parse("frobnicate x\n").is_err());
        assert!(LoginSteps::parse("auto-secret maybe\n").is_err());
        let many = format!("send a\n{}", "send b\n".repeat(MAX_STEPS));
        assert!(LoginSteps::parse(&many).is_err());
    }

    #[test]
    fn runner_sends_literal_steps_in_order_and_finishes() {
        let script = steps("wait \"login:\"\nsend \"whoami\"\nsend \"exit\"\n");
        let mut runner = Runner::new(script, 0, false);
        assert_eq!(
            runner.feed("login: ", 100),
            Some(Action::Send(b"whoami".to_vec()))
        );
        assert_eq!(runner.ack(200), Some(Action::Send(b"exit".to_vec())));
        assert_eq!(runner.ack(300), Some(Action::Done));
        assert_eq!(runner.phase(), Phase::Done);
        assert_eq!(runner.stop(), None);
    }

    #[test]
    fn runner_stops_on_timeout_with_a_neutral_note() {
        let script = steps("wait \"Password:\" 1000\nsend-secret\n");
        let mut runner = Runner::new(script, 0, false);
        assert_eq!(runner.feed("nothing yet", 999), None);
        let action = runner.feed("", 1_001).expect("timeout");
        match action {
            Action::Stop(stop) => {
                assert_eq!(stop.code, StopCode::Timeout);
                assert_eq!(stop.step, Some(1));
                assert!(stop.message().contains("did not arrive"));
                assert!(!stop.message().to_lowercase().contains("password"));
            }
            other => panic!("expected a stop, got {other:?}"),
        }
        assert_eq!(runner.ack(2_000), None);
    }

    #[test]
    fn runner_stops_on_an_unexpected_secret_prompt() {
        let script = steps("wait \"login:\" 10000\nsend-secret\n");
        let mut runner = Runner::new(script, 0, false);
        let action = runner.feed("Password: wrong user", 10).expect("stop");
        match action {
            Action::Stop(stop) => {
                assert_eq!(stop.code, StopCode::UnexpectedPrompt);
                assert!(stop.message().contains("different password prompt"));
            }
            other => panic!("expected a stop, got {other:?}"),
        }
    }

    #[test]
    fn prod_previews_before_the_first_run_and_never_sends() {
        let script = steps("wait \"Password:\" 1000\nsend-secret\n");
        let mut runner = Runner::new(script, 0, true);
        assert!(matches!(runner.phase(), Phase::Preview));
        assert_eq!(runner.feed("Password:", 10), Some(Action::Preview));
        assert_eq!(runner.ack(20), None);
        assert!(matches!(runner.phase(), Phase::Preview));
        assert_eq!(runner.start(30), None);
        let action = runner.feed("Password:", 31).expect("first action");
        assert_eq!(action, Action::SendSecret { auto: false });
        assert!(runner.awaiting_secret());
    }

    #[test]
    fn a_prod_secret_never_goes_auto() {
        let script = steps("wait \"Password:\" 1000\nsend-secret\n");
        let mut runner = Runner::new(script, 0, true);
        let _ = runner.start(10);
        assert_eq!(
            runner.feed("Password:", 20),
            Some(Action::SendSecret { auto: false })
        );
        assert!(runner.awaiting_secret());
        // The desktop must call ack after the one-press; before that, no second action.
        assert_eq!(runner.ack(30), Some(Action::Done));
    }

    #[test]
    fn non_prod_auto_secret_still_requires_a_desktop_secret() {
        let script = steps("wait \"Password:\" 1000\nsend-secret\nauto-secret on\n");
        let mut runner = Runner::new(script, 0, false);
        assert_eq!(
            runner.feed("Password:", 10),
            Some(Action::SendSecret { auto: true })
        );
        assert!(runner.awaiting_secret());
    }

    #[test]
    fn describe_never_contains_a_secret() {
        let script = steps("wait \"Password:\"\nsend-secret\n");
        let text = script.describe().join("\n");
        assert!(text.contains("send-secret"));
        assert!(!text.contains("password:"));
    }
}
