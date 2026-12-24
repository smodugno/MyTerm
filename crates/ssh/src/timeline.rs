use crate::error::Error;
use std::sync::{Arc, Mutex};
use std::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Phase {
    Dns,
    Tcp,
    Kex,
    HostKey,
    Auth,
    Pty,
    Shell,
    Sftp,
}
impl Phase {
    pub fn as_str(self) -> &'static str {
        match self {
            Phase::Dns => "DNS",
            Phase::Tcp => "TCP",
            Phase::Kex => "KEX",
            Phase::HostKey => "host key",
            Phase::Auth => "auth",
            Phase::Pty => "PTY",
            Phase::Shell => "shell",
            Phase::Sftp => "SFTP",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Phase::Dns => "DNS lookup",
            Phase::Tcp => "TCP connect",
            Phase::Kex => "key exchange",
            Phase::HostKey => "host key",
            Phase::Auth => "authentication",
            Phase::Pty => "PTY",
            Phase::Shell => "shell",
            Phase::Sftp => "SFTP",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Ok,
    Failed,
}

#[derive(Debug, Clone)]
pub struct Span {
    pub hop: usize,
    pub phase: Phase,
    pub start_ms: u64,
    pub end_ms: Option<u64>,
    pub detail: String,
    pub status: Status,
}

impl Span {
    pub fn duration_ms(&self) -> Option<u64> {
        self.end_ms.map(|end| end - self.start_ms)
    }

    pub fn is_finished(&self) -> bool {
        self.end_ms.is_some()
    }

    pub fn is_failed(&self) -> bool {
        self.status == Status::Failed
    }
}

struct Inner {
    start: Instant,
    spans: Mutex<Vec<Span>>,
}

pub struct Timeline(Arc<Inner>);

impl Clone for Timeline {
    fn clone(&self) -> Self {
        Self(Arc::clone(&self.0))
    }
}

impl Timeline {
    pub fn new() -> Self {
        Self(Arc::new(Inner {
            start: Instant::now(),
            spans: Mutex::new(Vec::new()),
        }))
    }

    pub fn with_start(start: Instant) -> Self {
        Self(Arc::new(Inner {
            start,
            spans: Mutex::new(Vec::new()),
        }))
    }

    pub fn begin(&self, hop: usize, phase: Phase) -> PhaseGuard {
        PhaseGuard::new(self, hop, phase)
    }

    pub fn snapshot(&self) -> Vec<Span> {
        self.0.spans.lock().unwrap().clone()
    }

    pub fn export(&self) -> String {
        let spans = self.snapshot();
        let mut out = String::from("connection timeline\n");
        for (index, span) in spans.iter().enumerate() {
            let duration = span
                .duration_ms()
                .map(|ms| format!("{ms} ms"))
                .unwrap_or_else(|| "running".to_string());
            let hop = if span.hop == 0 {
                String::new()
            } else {
                format!(" hop {}", span.hop)
            };
            let status = match span.status {
                Status::Ok => "ok",
                Status::Failed => "failed",
            };
            out.push_str(&format!(
                "{:>3}. {:<22} {:>10}  {}{} [{status}]\n",
                index + 1,
                span.phase.label(),
                duration,
                hop,
                span.detail
            ));
        }
        out
    }
}

impl Default for Timeline {
    fn default() -> Self {
        Self::new()
    }
}

impl Inner {
    fn now_ms(&self) -> u64 {
        self.start
            .elapsed()
            .as_millis()
            .try_into()
            .unwrap_or(u64::MAX)
    }
}

pub struct PhaseGuard {
    timeline: Timeline,
    hop: usize,
    phase: Phase,
    finished: bool,
}

impl PhaseGuard {
    pub fn new(timeline: &Timeline, hop: usize, phase: Phase) -> Self {
        let span = Span {
            hop,
            phase,
            start_ms: timeline.0.now_ms(),
            end_ms: None,
            detail: String::new(),
            status: Status::Ok,
        };
        timeline.0.spans.lock().unwrap().push(span);
        Self {
            timeline: timeline.clone(),
            hop,
            phase,
            finished: false,
        }
    }

    pub fn finish(&mut self, detail: impl Into<String>, status: Status) {
        if self.finished {
            return;
        }
        self.finished = true;
        let detail = detail.into();
        let end = self.timeline.0.now_ms();
        let mut spans = self.timeline.0.spans.lock().unwrap();
        if let Some(span) = spans
            .iter_mut()
            .find(|s| s.hop == self.hop && s.phase == self.phase && s.end_ms.is_none())
        {
            span.end_ms = Some(end);
            span.detail = detail;
            span.status = status;
        }
    }

    pub fn fail(&mut self, error: &Error) {
        self.finish(error.to_string(), Status::Failed);
    }

    pub fn is_finished(&self) -> bool {
        self.finished
    }
}

impl Drop for PhaseGuard {
    fn drop(&mut self) {
        if !self.finished {
            self.finish("not completed".to_string(), Status::Failed);
        }
    }
}
