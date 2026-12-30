//! TERM-107 acceptance 4: terminal frame work under streaming with plain-text detection on.
//!
//! A real stream [`Session`] (120×40) is fed from memory, one 4 KiB chunk per read. A "UI" thread takes a frame at
//! 120 Hz: it takes the damage, takes the screen snapshot, and (only when the output changed, as the pane does on
//! hover) reads the plain-text link under the pointer, which runs the detection over the visible wrapped line.
//! Frame work is measured without the 8.3 ms wait between frames.
//!
//! `measure` (ignored) prints the numbers and asserts the budget (p99 ≤ 8.3 ms):
//! `cargo test -p myterm-terminal --test plain_link_frame -- --ignored --nocapture`.
//!
//! 2026-12-30 run on this machine (Windows, branch `feat/term-107-file-paths`): 3299 frames,
//! p50 1.659 ms, p99 2.848 ms, max 33.600 ms, 0.12 % of frames > 16.7 ms.

use myterm_terminal::{NoControl, Palette, Session, Size, Stream, StreamSpec};
use std::io::{self, Read};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, SyncSender, sync_channel};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

#[derive(Default)]
struct Progress {
    /// (bytes handed to the parser, bytes certainly parsed)
    state: Mutex<(u64, u64)>,
    cond: Condvar,
}

/// One `read` per chunk sent. Chunks are static: feeding allocates nothing.
struct MemReader {
    rx: Receiver<&'static [u8]>,
    buf: &'static [u8],
    pos: usize,
    progress: Arc<Progress>,
}

impl Read for MemReader {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        if self.pos == self.buf.len() {
            {
                let mut s = self.progress.state.lock().unwrap();
                s.1 = s.0;
                self.progress.cond.notify_all();
            }
            match self.rx.recv_timeout(Duration::from_millis(20)) {
                Ok(b) => {
                    self.buf = b;
                    self.pos = 0;
                }
                Err(RecvTimeoutError::Timeout) => return Err(io::ErrorKind::TimedOut.into()),
                Err(RecvTimeoutError::Disconnected) => return Ok(0),
            }
        }
        let n = out.len().min(self.buf.len() - self.pos);
        out[..n].copy_from_slice(&self.buf[self.pos..self.pos + n]);
        self.pos += n;
        self.progress.state.lock().unwrap().0 += n as u64;
        Ok(n)
    }
}

fn open() -> (Arc<Session>, SyncSender<&'static [u8]>, Arc<Progress>) {
    let (tx, rx) = sync_channel(256);
    let progress = Arc::new(Progress::default());
    let reader = MemReader {
        rx,
        buf: &[],
        pos: 0,
        progress: progress.clone(),
    };
    let spec = StreamSpec {
        connecting: None,
        connect: Box::new(move || {
            Ok(Stream {
                reader: Box::new(reader),
                writer: Box::new(io::sink()),
                control: Arc::new(NoControl),
                banner: None,
            })
        }),
    };
    let size = Size {
        cols: 120,
        rows: 40,
        cell_width: 8,
        cell_height: 16,
    };
    let session = Session::spawn_stream(spec, size, |_| {}).expect("stream session");
    (Arc::new(session), tx, progress)
}

/// Waits until everything sent is parsed.
fn settle(progress: &Progress, sent: u64) {
    let deadline = Instant::now() + Duration::from_secs(120);
    let mut s = progress.state.lock().unwrap();
    while s.1 < sent {
        assert!(Instant::now() < deadline, "parser timed out");
        s = progress
            .cond
            .wait_timeout(s, Duration::from_millis(50))
            .unwrap()
            .0;
    }
}

/// 4 KiB of lines that each hold a URL, an IPv4 address, a Unix path and an IPv6 address.
fn link_chunk() -> &'static [u8] {
    let line = b"GET https://a.test/docs 192.168.1.1 /var/log/syslog 2001:db8::1\r\n";
    let mut v = Vec::with_capacity(4096);
    while v.len() + line.len() <= 4096 {
        v.extend_from_slice(line);
    }
    Box::leak(v.into_boxed_slice())
}

fn send_all(tx: &SyncSender<&'static [u8]>, chunk: &'static [u8], chunks: usize) -> u64 {
    for _ in 0..chunks {
        tx.send(chunk).expect("reader");
    }
    chunks as u64 * chunk.len() as u64
}

fn percentile(sorted: &[Duration], p: f64) -> Duration {
    let i = ((sorted.len() as f64 - 1.0) * p / 100.0).round() as usize;
    sorted[i]
}

#[test]
#[ignore = "measurement; prints frame p50/p99 with TERM-107 detection on"]
fn measure() {
    const CHUNKS: usize = 65_536;
    let (session, tx, progress) = open();
    let chunk = link_chunk();
    // Warm: fills the screen and scrollback; the pointer sits on the URL at column 10 of row 20.
    let sent = send_all(&tx, chunk, 64);
    settle(&progress, sent);
    session.take_damage();
    let hover = (10u16, 20u16);
    assert!(
        session.plain_link_at(hover.0, hover.1).is_some(),
        "pointer cell holds a detected URL"
    );

    let stop = Arc::new(AtomicBool::new(false));
    let ui = {
        let (session, stop) = (session.clone(), stop.clone());
        std::thread::spawn(move || {
            let palette = Palette::default();
            let mut samples: Vec<Duration> = Vec::with_capacity(1024);
            let mut detected = 0usize;
            while !stop.load(Ordering::Relaxed) {
                let t = Instant::now();
                let changed = session.take_damage();
                let _ = session.snapshot(&palette);
                if changed && session.plain_link_at(hover.0, hover.1).is_some() {
                    detected += 1;
                }
                samples.push(t.elapsed());
                std::thread::sleep(Duration::from_micros(8_333));
            }
            (samples, detected)
        })
    };
    let t0 = Instant::now();
    let sent = send_all(&tx, chunk, CHUNKS);
    settle(&progress, sent);
    let seconds = t0.elapsed().as_secs_f64();
    stop.store(true, Ordering::Relaxed);
    let (mut samples, detected) = ui.join().expect("ui");
    drop(tx);

    // The first frames after the warm-up are not representative.
    let skip = 10.min(samples.len().saturating_sub(1));
    samples.drain(..skip);
    samples.sort();
    let p50 = percentile(&samples, 50.0);
    let p99 = percentile(&samples, 99.0);
    let max = *samples.last().expect("frames");
    let over = samples
        .iter()
        .filter(|d| d.as_secs_f64() > 16.7 / 1000.0)
        .count() as f64
        * 100.0
        / samples.len() as f64;
    println!(
        "TERM-107 frame under streaming: frames={} detection_frames={} chunks={CHUNKS} MiB={:.0} seconds={seconds:.2} p50={:.3} ms p99={:.3} ms max={:.3} ms over_16.7ms={over:.2}%",
        samples.len(),
        detected,
        sent as f64 / 1048576.0,
        p50.as_secs_f64() * 1000.0,
        p99.as_secs_f64() * 1000.0,
        max.as_secs_f64() * 1000.0,
    );
    assert!(detected > 0, "detection ran on changed frames");
    assert!(
        p99.as_secs_f64() <= 8.3 / 1000.0,
        "p99 {:.3} ms over the 8.3 ms frame budget",
        p99.as_secs_f64() * 1000.0
    );
}
