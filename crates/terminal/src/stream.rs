//! Non-PTY byte backends: a [`Session`](crate::Session) driven by any bidirectional byte stream (serial port, telnet
//! socket, later an SSH channel) instead of a child process.
//!
//! Two threads per session, both owned by the session and ended by its `Drop`:
//! - the **reader** runs the (possibly slow) `connect` step, then reads into one fixed 64 KiB buffer and feeds the
//!   VT parser under the terminal lock: no allocation per byte or per chunk. A read only happens after the previous
//!   chunk is parsed, so a fast remote is throttled by parsing (backpressure) instead of filling memory;
//! - the **writer** drains a bounded input queue (keystrokes, pastes, terminal replies, resize and BREAK requests)
//!   to the stream, so a stalled device (XOFF, full socket buffer) never blocks the UI thread.
//!
//! Neither thread ever touches the UI. The UI hears about output, title changes and disconnects through the same
//! [`Notice`](crate::Notice) callback as the PTY path.

use crate::feed::Feeder;
use crate::links::LinkTable;
use crate::{Listener, Size};
use alacritty_terminal::event::{Event, EventListener};
use alacritty_terminal::sync::FairMutex;
use alacritty_terminal::term::Term;
use std::borrow::Cow;
use std::io::{self, ErrorKind, Read, Write};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, SyncSender, TrySendError};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

/// Size of the reader's single buffer (one allocation per session).
pub const READ_BUFFER: usize = 64 * 1024;

/// Input queue depth in messages (a keystroke, a paste, a reply each count as one). When a stalled device lets it
/// fill, further input is dropped and counted ([`crate::Session::dropped_input`]) instead of blocking the UI.
pub const INPUT_QUEUE: usize = 4096;

/// Transport-specific controls of a stream backend. Every method has a do-nothing default.
///
/// `resize`, `send_break` and `send_signal` run on the session's writer thread (they may block briefly);
/// `set_read_timeout` runs on the reader thread; `close` runs on whichever thread ends the session (often the UI
/// thread), so it must not block: shut a socket down, set a flag.
pub trait StreamControl: Send + Sync {
    /// The terminal grid changed size (telnet NAWS). Also called once right after connecting.
    fn resize(&self, _size: Size) {}
    /// Holds the line in the BREAK state for `duration` (serial consoles: ROMMON / boot interrupt).
    fn send_break(&self, _duration: Duration) -> io::Result<()> {
        Err(io::Error::new(
            ErrorKind::Unsupported,
            "BREAK is not available on this connection",
        ))
    }
    /// Sends a signal to the remote side (SSH signals, Telnet commands).
    fn send_signal(&self, _signal: Signal) -> io::Result<()> {
        Err(io::Error::new(
            ErrorKind::Unsupported,
            "Signals are not available on this connection",
        ))
    }
    /// Bounds the next reads (`Some`) or makes them block again (`None`). The reader uses it only while a
    /// synchronized update (DEC mode 2026) is open, so its timeout can fire on a quiet stream. Readers that already
    /// return `TimedOut` periodically can ignore it.
    fn set_read_timeout(&self, _timeout: Option<Duration>) {}
    /// Unblocks a pending read so the reader thread can end. Must not block.
    fn close(&self) {}
}

/// Signals that can be sent to the remote side (SSH signals, Telnet commands).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Signal {
    /// Interrupt (SSH SIGINT, Telnet IP).
    Int,
    /// Quit (SSH SIGQUIT).
    Quit,
    /// Terminate (SSH SIGTERM).
    Term,
    /// Kill (SSH SIGKILL).
    Kill,
    /// Hangup (SSH SIGHUP).
    Hup,
    /// Telnet Abort Output (AO).
    AbortOutput,
    /// Telnet Are You There (AYT).
    AreYouThere,
}

/// A [`StreamControl`] with no transport-specific behaviour.
pub struct NoControl;
impl StreamControl for NoControl {}

/// An open byte stream.
pub struct Stream {
    /// Bytes from the remote end. `Ok(0)` is end of stream. `TimedOut` / `WouldBlock` / `Interrupted` are treated
    /// as "no data yet"; any other error disconnects the session with that error as the reason.
    pub reader: Box<dyn Read + Send>,
    /// Bytes to the remote end (already transport-encoded by the backend, e.g. telnet IAC escaping).
    pub writer: Box<dyn Write + Send>,
    pub control: Arc<dyn StreamControl>,
    /// A dim line shown once the stream is open, e.g. "Opened /dev/cu.usbserial-1 at 9600 8N1".
    pub banner: Option<String>,
}

/// How to open a stream. `connect` runs on the session's reader thread, never on the UI thread, so it may block
/// (TCP connect with a timeout, opening a serial port).
pub struct StreamSpec {
    /// A dim line shown while `connect` runs, e.g. "Connecting to sw1.lab:23…".
    pub connecting: Option<String>,
    pub connect: Box<dyn FnOnce() -> io::Result<Stream> + Send>,
}

pub(crate) enum Out {
    Bytes(Cow<'static, [u8]>),
    Break(Duration),
    Signal(Signal),
    /// Wakes the writer so it applies a pending resize.
    Resize,
    Shutdown,
}

pub(crate) struct Shared {
    closed: AtomicBool,
    control: OnceLock<Arc<dyn StreamControl>>,
    size: Mutex<Size>,
    resize_pending: AtomicBool,
    exit: Mutex<Option<String>>,
    dropped: AtomicU64,
    /// SER-103: a clone of the writer queue, so the reader's exit path can send [`Out::Shutdown`] and end the
    /// writer thread (and with it the writer half, e.g. the serial port handle) at once.
    wake: OnceLock<SyncSender<Out>>,
}

/// The session's side of a stream backend.
pub(crate) struct Handle {
    tx: SyncSender<Out>,
    shared: Arc<Shared>,
}

impl Handle {
    pub(crate) fn write(&self, bytes: Cow<'static, [u8]>) {
        let n = bytes.len() as u64;
        if let Err(TrySendError::Full(_)) = self.tx.try_send(Out::Bytes(bytes)) {
            self.shared.dropped.fetch_add(n, Ordering::Relaxed);
        }
    }

    /// The writer queue, for protocol bytes ([`crate::RawWriter`]).
    pub(crate) fn sender(&self) -> SyncSender<Out> {
        self.tx.clone()
    }

    pub(crate) fn resize(&self, size: Size) {
        *self.shared.size.lock().unwrap_or_else(|e| e.into_inner()) = size;
        self.shared.resize_pending.store(true, Ordering::Release);
        // If the queue is full the writer applies the pending size after its next message anyway.
        let _ = self.tx.try_send(Out::Resize);
    }

    pub(crate) fn send_break(&self, duration: Duration) -> io::Result<()> {
        if self.shared.closed.load(Ordering::Acquire) {
            return Err(io::Error::new(
                ErrorKind::NotConnected,
                "the session is closed",
            ));
        }
        match self.tx.try_send(Out::Break(duration)) {
            Ok(()) => Ok(()),
            Err(TrySendError::Full(_)) => Err(io::Error::new(
                ErrorKind::WouldBlock,
                "the device isn't accepting input (queue full)",
            )),
            Err(TrySendError::Disconnected(_)) => Err(io::Error::new(
                ErrorKind::NotConnected,
                "the session is closed",
            )),
        }
    }

    pub(crate) fn send_signal(&self, signal: Signal) -> io::Result<()> {
        if self.shared.closed.load(Ordering::Acquire) {
            return Err(io::Error::new(
                ErrorKind::NotConnected,
                "the session is closed",
            ));
        }
        match self.tx.try_send(Out::Signal(signal)) {
            Ok(()) => Ok(()),
            Err(TrySendError::Full(_)) => Err(io::Error::new(
                ErrorKind::WouldBlock,
                "the device isn't accepting input (queue full)",
            )),
            Err(TrySendError::Disconnected(_)) => Err(io::Error::new(
                ErrorKind::NotConnected,
                "the session is closed",
            )),
        }
    }

    pub(crate) fn exit_reason(&self) -> Option<String> {
        self.shared
            .exit
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    pub(crate) fn dropped(&self) -> u64 {
        self.shared.dropped.load(Ordering::Relaxed)
    }

    pub(crate) fn shutdown(&self) {
        self.shared.closed.store(true, Ordering::Release);
        let _ = self.tx.try_send(Out::Shutdown);
        if let Some(c) = self.shared.control.get() {
            c.close();
        }
    }
}

/// Starts the reader thread (which connects, then starts the writer). Returns the session's handle.
/// Where received output goes besides the grid: the in-band transfer filter (first, on the raw bytes), the
/// session-log tee and the OSC 8 link table.
pub(crate) struct OutputSide {
    pub filter: crate::filter::FilterReader,
    pub tee: crate::tee::TeeReader,
    pub links: Arc<LinkTable>,
    /// Compressed cold tier (TERM-005) to capture new scrollback lines into, shared with the Session so
    /// `set_scrollback_cap` is visible to the reader. `None` when disabled.
    pub cold_tier: Option<Arc<Mutex<Option<crate::cold_tier::ColdTier>>>>,
    /// Answerback on ENQ (TERM-016 acceptance 3), shared with the Session so `set_answerback` reaches this reader.
    pub answerback: crate::feed::Answerback,
    /// Incoming charset (TERM-016 acceptance 4), shared with the Session so `set_charset` reaches this reader.
    pub charset: crate::feed::CharsetSlot,
}

pub(crate) fn start(
    spec: StreamSpec,
    term: Arc<FairMutex<Term<Listener>>>,
    listener: Listener,
    size: Size,
    tx: SyncSender<Out>,
    rx: Receiver<Out>,
    out: OutputSide,
) -> io::Result<Handle> {
    let shared = Arc::new(Shared {
        closed: AtomicBool::new(false),
        control: OnceLock::new(),
        size: Mutex::new(size),
        resize_pending: AtomicBool::new(true),
        exit: Mutex::new(None),
        dropped: AtomicU64::new(0),
        wake: OnceLock::new(),
    });
    let _ = shared.wake.set(tx.clone());
    let reader_shared = shared.clone();
    std::thread::Builder::new()
        .name("MyTerm-stream-read".into())
        .spawn(move || {
            // The task boundary of this session: a panic anywhere on its reader (the backend's connect or read, the
            // output tee, a status line) ends this session with a reason. No other session shares anything with
            // this thread, and none is left looking alive with nobody reading.
            let (s, l) = (reader_shared.clone(), listener.clone());
            let run = std::panic::AssertUnwindSafe(|| {
                reader(spec, term, listener, reader_shared, rx, out);
            });
            if std::panic::catch_unwind(run).is_err() {
                if let Some(control) = s.control.get() {
                    control.close();
                }
                finish(&s, &l, Some(ENGINE_ERROR.to_string()));
            }
        })?;
    Ok(Handle { tx, shared })
}

/// Feeds locally generated text (status lines) through the parser. CAN first aborts any escape sequence the
/// remote left half-finished, so the line can't be swallowed.
fn local_line(
    parser: &mut Feeder,
    term: &FairMutex<Term<Listener>>,
    listener: &Listener,
    style: &str,
    text: &str,
) {
    let mut t = term.lock();
    // Also forgets any half-received OSC the filter was holding.
    parser.reset_filter();
    parser.advance_raw(&mut *t, b"\x18\x1b[0m");
    parser.advance_raw(&mut *t, style.as_bytes());
    // Status text is ours, but may quote an OS error or a device name: never let it carry control characters.
    let clean: String = text.chars().filter(|c| !c.is_control()).collect();
    parser.advance_raw(&mut *t, clean.as_bytes());
    parser.advance_raw(&mut *t, b"\x1b[0m\r\n");
    drop(t);
    listener.send_event(Event::Wakeup);
}

/// The exit reason of a session whose own I/O thread panicked (a bug in MyTerm, not the remote end).
pub(crate) const ENGINE_ERROR: &str = "terminal engine error (this session's I/O task stopped)";

fn finish(shared: &Shared, listener: &Listener, reason: Option<String>) {
    if let Some(r) = reason {
        let mut slot = shared.exit.lock().unwrap_or_else(|e| e.into_inner());
        if slot.is_none() {
            *slot = Some(r);
        }
    }
    shared.closed.store(true, Ordering::Release);
    // SER-103: wake the writer so it leaves `recv()` and drops its half now, not when the session is dropped. If
    // the queue is full it has messages to drain; it sees `closed` and stops at the top of its loop.
    if let Some(tx) = shared.wake.get() {
        let _ = tx.try_send(Out::Shutdown);
    }
    listener.send_event(Event::Exit);
}

fn reader(
    spec: StreamSpec,
    term: Arc<FairMutex<Term<Listener>>>,
    listener: Listener,
    shared: Arc<Shared>,
    rx: Receiver<Out>,
    out: OutputSide,
) {
    let OutputSide {
        mut filter,
        mut tee,
        links,
        cold_tier,
        answerback,
        charset,
    } = out;
    // Filter + parser + OSC 133 marks (TERM-008, TERM-010), capturing new scrollback lines into the cold tier
    // (TERM-005 feed-path auto-capture) when one is configured.
    let mut parser = Feeder::with_cold_tier(links, cold_tier);
    parser.share_answerback(answerback);
    parser.share_charset(charset);
    if let Some(msg) = &spec.connecting {
        local_line(&mut parser, &term, &listener, "\x1b[2m", msg);
    }
    let stream = match (spec.connect)() {
        Ok(s) => s,
        Err(e) => {
            if !shared.closed.load(Ordering::Acquire) {
                local_line(
                    &mut parser,
                    &term,
                    &listener,
                    "\x1b[33m",
                    &format!("Couldn't connect: {e}"),
                );
            }
            finish(&shared, &listener, Some(e.to_string()));
            return;
        }
    };
    let Stream {
        mut reader,
        writer,
        control,
        banner,
    } = stream;
    let _ = shared.control.set(control.clone());
    if shared.closed.load(Ordering::Acquire) {
        // The tab was closed while connecting.
        control.close();
        return;
    }
    if let Some(b) = &banner {
        local_line(&mut parser, &term, &listener, "\x1b[2m", b);
    }
    {
        let (s, c, l) = (shared.clone(), control.clone(), listener.clone());
        let spawned = std::thread::Builder::new()
            .name("MyTerm-stream-write".into())
            .spawn(move || {
                // Same boundary for the writer: a panic in the backend's write closes this stream, and the reader
                // reports the disconnect with this reason.
                let (s2, c2, l2) = (s.clone(), c.clone(), l.clone());
                let run = std::panic::AssertUnwindSafe(|| write_loop(writer, rx, c, s, l));
                if std::panic::catch_unwind(run).is_err() {
                    {
                        let mut slot = s2.exit.lock().unwrap_or_else(|e| e.into_inner());
                        if slot.is_none() {
                            *slot = Some(ENGINE_ERROR.to_string());
                        }
                    }
                    c2.close();
                    l2.send_event(Event::Wakeup);
                }
            });
        if let Err(e) = spawned {
            control.close();
            finish(&shared, &listener, Some(e.to_string()));
            return;
        }
    }

    let mut buf = vec![0u8; READ_BUFFER];
    let mut timeout_set = false;
    let reason = loop {
        if shared.closed.load(Ordering::Acquire) {
            break None;
        }
        match reader.read(&mut buf) {
            Ok(0) => break Some("closed by the remote end".to_string()),
            Ok(n) => {
                // An in-band transfer (ZMODEM) takes its bytes out first, before the OSC filter or the parser sees
                // anything; the output tee (session logging) sees exactly what the parser gets, before it.
                let keep = filter.filter(&mut buf[..n]);
                if keep > 0 {
                    tee.observe(&buf[..keep]);
                    let mut t = term.lock();
                    // A bug in the feeder ends this session with a reason instead of a silently dead tab (R2 S7).
                    let fed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        parser.feed(&mut *t, &buf[..keep]);
                    }));
                    drop(t);
                    if fed.is_err() {
                        break Some("terminal engine error (output parser)".to_string());
                    }
                    // Unless every byte went into an open synchronized update, the screen changed.
                    if parser.sync_bytes_count() < keep {
                        listener.send_event(Event::Wakeup);
                    }
                }
            }
            Err(e)
                if matches!(
                    e.kind(),
                    ErrorKind::TimedOut | ErrorKind::WouldBlock | ErrorKind::Interrupted
                ) => {}
            Err(e) => break Some(e.to_string()),
        }
        // DEC 2026 synchronized update: flush it when its timeout passes even if the stream goes quiet.
        match parser.sync_deadline() {
            Some(deadline) => {
                let now = Instant::now();
                if now >= deadline {
                    parser.flush_sync(&mut *term.lock(), true);
                    listener.send_event(Event::Wakeup);
                    if timeout_set {
                        control.set_read_timeout(None);
                        timeout_set = false;
                    }
                } else {
                    control.set_read_timeout(Some(deadline - now));
                    timeout_set = true;
                }
            }
            None if timeout_set => {
                control.set_read_timeout(None);
                timeout_set = false;
            }
            None => {}
        }
    };
    let ours = shared.closed.load(Ordering::Acquire);
    shared.closed.store(true, Ordering::Release);
    control.close();
    if !ours {
        // A write failure recorded by the writer explains the disconnect better than the reader's view of it.
        let earlier = shared
            .exit
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
        let r = earlier.or(reason).unwrap_or_else(|| "closed".into());
        local_line(
            &mut parser,
            &term,
            &listener,
            "\x1b[33m",
            &format!("Disconnected: {r}"),
        );
        finish(&shared, &listener, Some(r));
    } else {
        finish(&shared, &listener, None);
    }
}

fn write_loop(
    mut writer: Box<dyn Write + Send>,
    rx: Receiver<Out>,
    control: Arc<dyn StreamControl>,
    shared: Arc<Shared>,
    listener: Listener,
) {
    let apply_resize = |control: &Arc<dyn StreamControl>| {
        if shared.resize_pending.swap(false, Ordering::AcqRel) {
            let size = *shared.size.lock().unwrap_or_else(|e| e.into_inner());
            control.resize(size);
        }
    };
    // The initial size (telnet NAWS) goes out right after connecting.
    apply_resize(&control);
    while let Ok(msg) = rx.recv() {
        if shared.closed.load(Ordering::Acquire) {
            break;
        }
        let result = match msg {
            Out::Bytes(b) => writer.write_all(&b).and_then(|()| writer.flush()),
            Out::Break(d) => {
                // A failed BREAK doesn't end the session: if the port is gone, the reader reports it.
                let _ = control.send_break(d);
                Ok(())
            }
            Out::Signal(s) => {
                // Likewise a failed signal is reported by the transport, never a disconnect on its own.
                let _ = control.send_signal(s);
                Ok(())
            }
            Out::Resize => Ok(()),
            Out::Shutdown => break,
        };
        if let Err(e) = result {
            {
                let mut slot = shared.exit.lock().unwrap_or_else(|e| e.into_inner());
                if slot.is_none() {
                    *slot = Some(format!("write failed: {e}"));
                }
            }
            // Unblocks the reader, which reports the disconnect.
            control.close();
            listener.send_event(Event::Wakeup);
            break;
        }
        apply_resize(&control);
    }
}

#[cfg(test)]
mod tests {
    use crate::{Notice, Palette, Session, Signal, Size, Stream, StreamControl, StreamSpec};
    use std::io::{self, Read, Write};
    use std::sync::mpsc;
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};

    /// A reader fed from a channel: blocks until bytes arrive, `Ok(0)` once the sender is gone.
    struct ChanReader {
        rx: mpsc::Receiver<Vec<u8>>,
        pending: Vec<u8>,
    }

    impl Read for ChanReader {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            if self.pending.is_empty() {
                match self.rx.recv() {
                    Ok(b) => self.pending = b,
                    Err(_) => return Ok(0),
                }
            }
            let n = self.pending.len().min(buf.len());
            buf[..n].copy_from_slice(&self.pending[..n]);
            self.pending.drain(..n);
            Ok(n)
        }
    }

    #[derive(Clone, Default)]
    struct Sink(Arc<Mutex<Vec<u8>>>);

    impl Write for Sink {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            self.0.lock().expect("sink").extend_from_slice(buf);
            Ok(buf.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[derive(Default)]
    struct Recorder {
        sizes: Mutex<Vec<(u16, u16)>>,
        breaks: Mutex<Vec<Duration>>,
        signals: Mutex<Vec<Signal>>,
        closed: Mutex<bool>,
    }

    impl StreamControl for Recorder {
        fn resize(&self, size: Size) {
            self.sizes
                .lock()
                .expect("sizes")
                .push((size.cols, size.rows));
        }
        fn send_break(&self, d: Duration) -> io::Result<()> {
            self.breaks.lock().expect("breaks").push(d);
            Ok(())
        }
        fn send_signal(&self, s: Signal) -> io::Result<()> {
            self.signals.lock().expect("signals").push(s);
            Ok(())
        }
        fn close(&self) {
            *self.closed.lock().expect("closed") = true;
        }
    }

    fn size(cols: u16, rows: u16) -> Size {
        Size {
            cols,
            rows,
            cell_width: 8,
            cell_height: 16,
        }
    }

    fn wait(what: &str, mut ok: impl FnMut() -> bool) {
        let deadline = Instant::now() + Duration::from_secs(10);
        while Instant::now() < deadline {
            if ok() {
                return;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        panic!("timed out waiting for {what}");
    }

    fn screen(s: &Session) -> String {
        s.snapshot(&Palette::default())
            .lines
            .iter()
            .map(|l| l.text.trim_end().to_string())
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn wait_exit(notices: &mpsc::Receiver<Notice>) -> bool {
        let deadline = Instant::now() + Duration::from_secs(10);
        while Instant::now() < deadline {
            if let Ok(Notice::Exited) = notices.recv_timeout(Duration::from_millis(100)) {
                return true;
            }
        }
        false
    }

    struct Rig {
        session: Session,
        feed: Option<mpsc::Sender<Vec<u8>>>,
        sink: Sink,
        control: Arc<Recorder>,
        notices: mpsc::Receiver<Notice>,
    }

    fn rig() -> Rig {
        let (feed, rx) = mpsc::channel();
        let sink = Sink::default();
        let control = Arc::new(Recorder::default());
        let (ntx, notices) = mpsc::channel();
        let (sink2, control2) = (sink.clone(), control.clone());
        let spec = StreamSpec {
            connecting: Some("Connecting to test…".into()),
            connect: Box::new(move || {
                Ok(Stream {
                    reader: Box::new(ChanReader {
                        rx,
                        pending: Vec::new(),
                    }),
                    writer: Box::new(sink2),
                    control: control2,
                    banner: Some("Connected.".into()),
                })
            }),
        };
        let session = Session::spawn_stream(spec, size(80, 24), move |n| {
            let _ = ntx.send(n);
        })
        .expect("spawn_stream");
        Rig {
            session,
            feed: Some(feed),
            sink,
            control,
            notices,
        }
    }

    impl Rig {
        fn feed(&self, bytes: &[u8]) {
            self.feed
                .as_ref()
                .expect("feed")
                .send(bytes.to_vec())
                .expect("send");
        }
    }

    /// TERM-014: the tee gets exactly the received bytes (not the locally drawn status lines), and while the input
    /// lock is set nothing reaches the stream.
    #[test]
    fn the_output_tee_sees_received_bytes_only_and_the_input_lock_drops_writes() {
        let r = rig();
        let seen = Arc::new(Mutex::new(Vec::new()));
        let s2 = seen.clone();
        r.session
            .set_output_sink(Some(Box::new(move |b: &[u8]| {
                s2.lock().expect("seen").extend_from_slice(b)
            })))
            .expect("streams can be observed");
        assert!(r.session.can_observe_output());
        r.feed(b"\x1b[31mremote\x1b[0m\r\n");
        wait("tee", || seen.lock().expect("seen").ends_with(b"\r\n"));
        assert_eq!(&*seen.lock().expect("seen"), b"\x1b[31mremote\x1b[0m\r\n");

        let lock = r.session.input_lock();
        lock.store(true, std::sync::atomic::Ordering::Release);
        r.session.write(b"typed-while-locked".to_vec());
        r.session.paste("pasted-while-locked");
        std::thread::sleep(Duration::from_millis(100));
        lock.store(false, std::sync::atomic::Ordering::Release);
        r.session.write(b"after-unlock".to_vec());
        wait("write", || {
            String::from_utf8_lossy(&r.sink.0.lock().expect("sink")).contains("after-unlock")
        });
        let sent = String::from_utf8_lossy(&r.sink.0.lock().expect("sink")).into_owned();
        assert!(!sent.contains("while-locked"), "{sent}");

        // Removing the observer: later output isn't passed on.
        r.session.set_output_sink(None).expect("remove");
        r.feed(b"later\r\n");
        wait("text", || screen(&r.session).contains("later"));
        assert!(!String::from_utf8_lossy(&seen.lock().expect("seen")).contains("later"));
    }

    #[test]
    fn two_output_sinks_both_receive() {
        let r = rig();
        let log = Arc::new(Mutex::new(Vec::new()));
        let login = Arc::new(Mutex::new(Vec::new()));
        let l1 = log.clone();
        let l2 = login.clone();
        r.session
            .set_output_sink(Some(Box::new(move |b: &[u8]| {
                l1.lock().expect("log").extend_from_slice(b)
            })))
            .expect("logging sink");
        r.session
            .set_login_sink(Some(Box::new(move |b: &[u8]| {
                l2.lock().expect("login").extend_from_slice(b)
            })))
            .expect("login sink");
        r.feed(b"both sinks\r\n");
        wait("both sinks", || {
            log.lock().expect("log").ends_with(b"\r\n")
                && login.lock().expect("login").ends_with(b"\r\n")
        });
        assert!(String::from_utf8_lossy(&log.lock().expect("log")).contains("both sinks"));
        assert!(String::from_utf8_lossy(&login.lock().expect("login")).contains("both sinks"));
    }

    #[test]
    fn bytes_in_become_grid_text() {
        let r = rig();
        r.feed(b"hello \x1b[31mred\x1b[0m world\r\nsecond line");
        wait("text", || screen(&r.session).contains("second line"));
        let text = screen(&r.session);
        assert!(text.contains("Connecting to test…"), "{text}");
        assert!(text.contains("Connected."), "{text}");
        assert!(text.contains("hello red world"), "{text}");
        let p = Palette::default();
        let snap = r.session.snapshot(&p);
        let line = snap
            .lines
            .iter()
            .find(|l| l.text.contains("hello red"))
            .expect("line");
        assert!(line.runs.iter().any(|run| run.fg == p.ansi[1]), "red run");
        assert!(r.session.is_stream());
        let mut damage = false;
        while let Ok(n) = r.notices.try_recv() {
            damage |= n == Notice::Damage;
        }
        assert!(damage, "damage was reported for the redraw");
    }

    #[test]
    fn a_chunk_split_inside_an_escape_sequence_still_parses() {
        let r = rig();
        r.feed(b"a\x1b[3");
        r.feed(b"2mGREEN\x1b[0m end");
        wait("text", || screen(&r.session).contains("aGREEN end"));
    }

    #[test]
    fn input_resize_replies_and_break_reach_the_backend() {
        let mut r = rig();
        // The writer reports the initial size once connected (telnet sends NAWS from this).
        wait("initial size", || {
            !r.control.sizes.lock().expect("sizes").is_empty()
        });
        assert_eq!(r.control.sizes.lock().expect("sizes")[0], (80, 24));

        r.session.write(b"show version\r".to_vec());
        wait("input", || {
            r.sink.0.lock().expect("sink").ends_with(b"show version\r")
        });

        r.session.resize(size(132, 50));
        wait("resize", || {
            r.control.sizes.lock().expect("sizes").last() == Some(&(132, 50))
        });
        let snap = r.session.snapshot(&Palette::default());
        assert_eq!((snap.cols, snap.rows), (132, 50), "the grid follows");

        // A cursor-position query is answered through the stream (terminal replies reach the device).
        r.sink.0.lock().expect("sink").clear();
        r.feed(b"\x1b[6n");
        wait("DSR reply", || {
            let out = r.sink.0.lock().expect("sink").clone();
            out.starts_with(b"\x1b[") && out.ends_with(b"R")
        });

        r.session
            .send_break(Duration::from_millis(250))
            .expect("queued");
        wait("break", || {
            r.control.breaks.lock().expect("breaks").as_slice() == [Duration::from_millis(250)]
        });

        r.session.send_signal(Signal::Int).expect("signal queued");
        r.session
            .send_signal(Signal::AreYouThere)
            .expect("signal queued");
        wait("signals", || {
            r.control.signals.lock().expect("signals").as_slice()
                == [Signal::Int, Signal::AreYouThere]
        });
    }

    /// TERM-016 acceptance 3: on a stream session (built-in SSH, telnet, serial) ENQ is answered with the configured
    /// answerback string, and nothing is sent while answerback is off.
    #[test]
    fn answerback_answers_enq_on_a_stream_session() {
        let r = rig();
        r.session.set_answerback(None).expect("stream supports it");
        r.feed(b"\x05");
        std::thread::sleep(Duration::from_millis(100));
        assert!(
            r.sink.0.lock().expect("sink").is_empty(),
            "no answerback while off"
        );

        r.session
            .set_answerback(Some("MYTERM 1.0".into()))
            .expect("stream supports it");
        r.feed(b"\x05");
        wait("answerback", || {
            r.sink.0.lock().expect("sink").as_slice() == b"MYTERM 1.0"
        });

        // Each ENQ in one chunk is answered.
        r.sink.0.lock().expect("sink").clear();
        r.feed(b"ab\x05cd\x05");
        wait("two answers", || {
            r.sink.0.lock().expect("sink").as_slice() == b"MYTERM 1.0MYTERM 1.0"
        });
    }

    /// TERM-016 acceptance 4: a session's charset is applied to incoming bytes on its reader thread.
    #[test]
    fn charset_from_the_session_is_applied_to_incoming_bytes() {
        let r = rig();
        // Default ISO-8859-1: valid UTF-8 passes through; a stray Latin-1 byte becomes its glyph.
        // The newline ends the fake UTF-8 prefix at the end of the chunk, so the stray Latin-1 byte renders too.
        r.feed(b"caf\xc3\xa9 \xe9\r\n");
        wait("utf-8 and latin1", || screen(&r.session).contains("café é"));

        r.session
            .set_charset(crate::Charset::Cp437)
            .expect("stream supports it");
        r.feed(b"\r\n\xdb\xb2\xc9\xcd\xbb");
        wait("cp437", || screen(&r.session).contains("█▓╔═╗"));
        assert!(screen(&r.session).contains('█'));

        r.session
            .set_charset(crate::Charset::Cp1252)
            .expect("stream supports it");
        r.feed(b"\r\n\x80 100\x93a\x94");
        wait("cp1252", || screen(&r.session).contains("€ 100“a”"));
    }

    #[test]
    fn end_of_stream_is_a_clean_disconnect() {
        let mut r = rig();
        r.feed(b"bye");
        wait("text", || screen(&r.session).contains("bye"));
        drop(r.feed.take());
        assert!(wait_exit(&r.notices), "Exited notice");
        assert_eq!(
            r.session.exit_reason().as_deref(),
            Some("closed by the remote end")
        );
        wait("disconnect line", || {
            screen(&r.session).contains("Disconnected: closed by the remote end")
        });
        assert!(*r.control.closed.lock().expect("closed"));
        // Writing after the end is a no-op, not a panic.
        r.session.write(b"ignored".to_vec());
        assert!(r.session.send_break(Duration::from_millis(10)).is_err());
    }

    /// SER-103: when the reader ends (device gone / remote end closed), the writer thread ends and drops the writer
    /// half (the port handle) at once, while the session tab stays alive; another tab can open the same port.
    #[test]
    fn a_disconnect_releases_the_port_handle_without_closing_the_tab() {
        use std::sync::atomic::{AtomicBool, Ordering};

        struct PortHandle(Arc<AtomicBool>);
        impl Drop for PortHandle {
            fn drop(&mut self) {
                self.0.store(false, Ordering::Release);
            }
        }
        struct PortWriter {
            _port: PortHandle,
        }
        impl Write for PortWriter {
            fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
                Ok(buf.len())
            }
            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }
        fn open_session(
            port_open: Arc<AtomicBool>,
        ) -> (Session, mpsc::Sender<Vec<u8>>, mpsc::Receiver<Notice>) {
            let (feed, rx) = mpsc::channel::<Vec<u8>>();
            let (ntx, notices) = mpsc::channel();
            let spec = StreamSpec {
                connecting: Some("Opening COM1…".into()),
                connect: Box::new(move || {
                    if port_open.swap(true, Ordering::AcqRel) {
                        return Err(io::Error::new(io::ErrorKind::WouldBlock, "port in use"));
                    }
                    Ok(Stream {
                        reader: Box::new(ChanReader {
                            rx,
                            pending: Vec::new(),
                        }),
                        writer: Box::new(PortWriter {
                            _port: PortHandle(port_open.clone()),
                        }),
                        control: Arc::new(crate::NoControl),
                        banner: Some("Opened COM1.".into()),
                    })
                }),
            };
            let session = Session::spawn_stream(spec, size(80, 24), move |n| {
                let _ = ntx.send(n);
            })
            .expect("spawn_stream");
            (session, feed, notices)
        }

        let port_open = Arc::new(AtomicBool::new(false));
        let (s1, feed1, notices1) = open_session(port_open.clone());
        wait("first session opened the port", || {
            port_open.load(Ordering::Acquire)
        });
        wait("first session banner", || {
            screen(&s1).contains("Opened COM1.")
        });
        // Remote end disappears: the reader reports the disconnect.
        drop(feed1);
        assert!(wait_exit(&notices1), "Exited notice");
        // The writer thread must end and drop its half without the session object being dropped.
        wait("port released by the writer thread", || {
            !port_open.load(Ordering::Acquire)
        });
        wait("disconnect line", || {
            screen(&s1).contains("Disconnected: closed by the remote end")
        });
        // The tab is still alive; another tab can open the same port at once.
        let (s2, feed2, notices2) = open_session(port_open.clone());
        wait("second session opened the same port", || {
            screen(&s2).contains("Opened COM1.")
        });
        assert!(port_open.load(Ordering::Acquire));
        drop(feed2);
        assert!(wait_exit(&notices2), "Exited notice");
        wait("port released again", || !port_open.load(Ordering::Acquire));
        // The first session (the old tab) is still a live Session object with its history.
        assert!(screen(&s1).contains("Disconnected: closed by the remote end"));
    }

    #[test]
    fn a_failed_connect_is_shown_and_reported() {
        let (ntx, notices) = mpsc::channel();
        let spec = StreamSpec {
            connecting: Some("Opening /dev/cu.nothing…".into()),
            connect: Box::new(|| {
                Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "permission denied\x1b[2J",
                ))
            }),
        };
        let s = Session::spawn_stream(spec, size(80, 24), move |n| {
            let _ = ntx.send(n);
        })
        .expect("spawn_stream");
        assert!(wait_exit(&notices));
        assert!(
            s.exit_reason()
                .expect("reason")
                .contains("permission denied")
        );
        wait("error line", || {
            screen(&s).contains("Couldn't connect: permission denied[2J")
        });
        // Control characters in the error never reach the parser (the screen wasn't cleared).
        assert!(screen(&s).contains("Opening /dev/cu.nothing…"));
    }

    #[test]
    fn dropping_the_session_closes_the_backend() {
        let r = rig();
        wait("connected", || screen(&r.session).contains("Connected."));
        let control = r.control.clone();
        drop(r.session);
        wait("close", || *control.closed.lock().expect("closed"));
    }

    #[test]
    fn a_stalled_device_drops_input_instead_of_blocking() {
        struct Stalled;
        impl Write for Stalled {
            fn write(&mut self, _: &[u8]) -> io::Result<usize> {
                std::thread::sleep(Duration::from_secs(3600));
                Ok(0)
            }
            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }
        let (_feed, rx) = mpsc::channel::<Vec<u8>>();
        let spec = StreamSpec {
            connecting: None,
            connect: Box::new(move || {
                Ok(Stream {
                    reader: Box::new(ChanReader {
                        rx,
                        pending: Vec::new(),
                    }),
                    writer: Box::new(Stalled),
                    control: Arc::new(crate::NoControl),
                    banner: None,
                })
            }),
        };
        let s = Session::spawn_stream(spec, size(80, 24), |_| {}).expect("spawn_stream");
        let t = Instant::now();
        for _ in 0..(crate::INPUT_QUEUE + 100) {
            s.write(&b"x"[..]);
        }
        assert!(t.elapsed() < Duration::from_secs(2), "write never blocks");
        assert!(s.dropped_input() > 0, "overflow is counted");
        // The stalled writer thread sleeps past the test; the test process ends with it.
        std::mem::forget(s);
    }
}
