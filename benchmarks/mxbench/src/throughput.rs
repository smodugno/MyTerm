//! In-terminal throughput: run `mxbench throughput` *inside* the terminal under test.
//!
//! Method: the corpus is generated into memory first (generation is never timed), written to the terminal's
//! PTY, then a Device Status Report (`ESC[6n`) is sent. A terminal answers DSR only after parsing everything
//! before it, so the reply marks "all output parsed". Time = first byte written → DSR reply received.
//! This measures parse throughput including PTY transport; rendering may lag behind if the terminal skips
//! frames under flood, which is reported separately by in-app frame tracing for MyTerm.

use crate::corpus::{self, Kind};
use crate::result::{BenchResult, Meta, Metric};
use crate::stats::{Direction, summarize};
use std::collections::BTreeMap;
use std::io::{self, IsTerminal, Write};
use std::time::{Duration, Instant};

pub struct Options {
    pub kind: Kind,
    pub size: u64,
    pub seed: u64,
    pub runs: usize,
    pub warmup: usize,
    pub subject: String,
    pub commit: Option<String>,
    pub notes: Option<String>,
}

pub fn run(opts: &Options) -> Result<BenchResult, String> {
    if !io::stdout().is_terminal() || !io::stdin().is_terminal() {
        return Err(
            "throughput must run inside the terminal under test (stdin and stdout must be a TTY)"
                .into(),
        );
    }
    let size = usize::try_from(opts.size).map_err(|_| "size too large for this platform")?;
    let mut buf = Vec::with_capacity(size);
    corpus::generate(opts.kind, opts.size, opts.seed, &mut buf)
        .map_err(|e| format!("generate: {e}"))?;

    crossterm::terminal::enable_raw_mode().map_err(|e| format!("raw mode: {e}"))?;
    let outcome = measure_all(&buf, opts);
    // Always restore the terminal, even after an error.
    let _ = crossterm::terminal::disable_raw_mode();
    let mut out = io::stdout();
    let _ = out.write_all(corpus::RESET.as_bytes());
    let _ = out.flush();
    let seconds = outcome?;

    let mbps: Vec<f64> = seconds
        .iter()
        .map(|s| opts.size as f64 / s / 1_000_000.0)
        .collect();
    let mut metrics = BTreeMap::new();
    metrics.insert(
        "throughput".to_string(),
        Metric {
            unit: "MB/s".into(),
            direction: Direction::HigherIsBetter,
            summary: summarize(&mbps).ok_or("no valid samples")?,
            samples: mbps,
        },
    );
    metrics.insert(
        "elapsed".to_string(),
        Metric {
            unit: "s".into(),
            direction: Direction::LowerIsBetter,
            summary: summarize(&seconds).ok_or("no valid samples")?,
            samples: seconds,
        },
    );

    let mut meta = Meta::collect(&opts.subject, opts.commit.clone(), opts.notes.clone());
    for (k, v) in [
        ("kind", opts.kind.name().to_string()),
        ("size_bytes", opts.size.to_string()),
        ("seed", opts.seed.to_string()),
        ("runs", opts.runs.to_string()),
        ("warmup", opts.warmup.to_string()),
        ("method", "pty-write + DSR round trip".to_string()),
    ] {
        meta.params.insert(k.to_string(), v);
    }
    Ok(BenchResult {
        schema: crate::result::SCHEMA,
        tool: format!("mxbench {}", env!("CARGO_PKG_VERSION")),
        benchmark: format!("throughput/{}", opts.kind.name()),
        meta,
        metrics,
    })
}

fn measure_all(buf: &[u8], opts: &Options) -> Result<Vec<f64>, String> {
    let mut seconds = Vec::with_capacity(opts.runs);
    for i in 0..(opts.warmup + opts.runs) {
        let elapsed = measure_once(buf)?;
        if i >= opts.warmup {
            seconds.push(elapsed.as_secs_f64());
        }
        // Clear and let the terminal settle so runs don't overlap.
        let mut out = io::stdout().lock();
        out.write_all(corpus::RESET.as_bytes())
            .map_err(|e| e.to_string())?;
        out.flush().map_err(|e| e.to_string())?;
        drop(out);
        std::thread::sleep(Duration::from_millis(300));
    }
    Ok(seconds)
}

fn measure_once(buf: &[u8]) -> Result<Duration, String> {
    let start = Instant::now();
    {
        let mut out = io::stdout().lock();
        out.write_all(buf).map_err(|e| format!("write: {e}"))?;
        out.flush().map_err(|e| format!("flush: {e}"))?;
    }
    // Sends ESC[6n and waits for the reply; by now the writer has blocked until the PTY drained
    // all but its kernel buffer, so the remaining wait is short and the default timeout suffices.
    crossterm::cursor::position()
        .map_err(|e| format!("no DSR reply (does this terminal answer ESC[6n?): {e}"))?;
    Ok(start.elapsed())
}
