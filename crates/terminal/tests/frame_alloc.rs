//! Counting-allocator check per il renderer GPUI (Acceptance 4, TERM-002): dopo il warm-up,
//! `Session::snapshot()` alloca zero heap nel ciclo steady-state. Il test usa lo stesso
//! pattern dei test esistenti (notice_flood, tap_alloc) con un GlobalAlloc thread-local.

use myterm_terminal::{NoControl, Palette, Session, Size, Stream, StreamSpec};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::io::{self, Read};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, SyncSender, sync_channel};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

struct Counting;

thread_local! {
    static ALLOCS: Cell<usize> = const { Cell::new(0) };
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let _ = ALLOCS.try_with(|c| c.set(c.get() + 1));
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new: usize) -> *mut u8 {
        let _ = ALLOCS.try_with(|c| c.set(c.get() + 1));
        unsafe { System.realloc(ptr, layout, new) }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

fn alone() -> std::sync::MutexGuard<'static, ()> {
    static ONE_AT_A_TIME: std::sync::Mutex<()> = std::sync::Mutex::new(());
    ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner())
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

#[derive(Default)]
struct Progress {
    state: Mutex<(u64, u64)>,
    cond: Condvar,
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

fn settle(progress: &Progress, sent: u64) {
    let deadline = std::time::Instant::now() + Duration::from_secs(120);
    let mut s = progress.state.lock().unwrap();
    while s.1 < sent {
        assert!(std::time::Instant::now() < deadline, "parser timed out");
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

/// Floods output into a drawn tab at 120 Hz and checks that snapshot() allocates nothing
/// in steady state (Acceptance 4). The first frames after the warm-up are not representative.
#[test]
fn snapshot_allocs_nothing_in_steady_state() {
    let _alone = alone();
    let palette = Palette::default();
    let (session, tx, progress) = open();
    let chunk = link_chunk();
    // Warm-up: fill the screen, scrollback and build the row cache.
    let sent = send_all(&tx, chunk, 64);
    settle(&progress, sent);
    // Warm-up: fill the screen and leave a recycled buffer in the pool.
    let sent = send_all(&tx, chunk, 64);
    settle(&progress, sent);
    {
        let s = session.clone();
        let p = palette.clone();
        for _ in 0..5 {
            s.take_damage();
            let snap = s.snapshot(&p);
            s.recycle_snapshot(snap);
        }
    }

    let stop = Arc::new(AtomicBool::new(false));
    let allocs = Arc::new(AtomicUsize::new(0));

    // A producer keeps the tab under continuous output for the whole run.
    let producer = {
        let (tx, stop) = (tx.clone(), stop.clone());
        std::thread::spawn(move || {
            while !stop.load(Ordering::Relaxed) {
                send_all(&tx, chunk, 2000);
                std::thread::sleep(Duration::from_millis(100));
            }
        })
    };

    // The UI thread first warms up (uncounted): the first lock on the UI thread initializes parking_lot's
    // per-thread state, and the pooled line buffers fill their capacities. Neither is steady state.
    let ui = {
        let (session, stop, allocs) = (session.clone(), stop.clone(), allocs.clone());
        std::thread::spawn(move || {
            for _ in 0..300 {
                session.take_damage();
                let snap = session.snapshot(&palette);
                session.recycle_snapshot(snap);
                std::thread::sleep(Duration::from_millis(1));
            }
            // Steady state: snapshot() and recycle_snapshot() must allocate nothing.
            while !stop.load(Ordering::Relaxed) {
                let before = ALLOCS.with(Cell::get);
                session.take_damage();
                let snap = session.snapshot(&palette);
                session.recycle_snapshot(snap);
                let after = ALLOCS.with(Cell::get);
                allocs.fetch_add(after - before, Ordering::Relaxed);
                std::thread::sleep(Duration::from_micros(8333));
            }
        })
    };

    std::thread::sleep(Duration::from_secs(3));
    stop.store(true, Ordering::Relaxed);
    producer.join().ok();
    ui.join().expect("ui");
    drop(tx);
    let total = allocs.load(Ordering::Relaxed);
    assert_eq!(
        total, 0,
        "snapshot()/recycle_snapshot() should allocate zero heap in steady state (acceptance 4, TERM-002)"
    );
}
