//! Glue between saved sessions and the non-PTY terminal backends (SER-001, PROTO-001): builds the
//! [`StreamSpec`] a serial or telnet tab runs on. Connecting happens on the terminal session's own I/O thread,
//! never on the UI thread.

use myterm_sessions::{Flow, Parity, SerialOptions};
use myterm_terminal::{Signal, Size, Stream, StreamControl, StreamSpec};
use std::sync::Arc;
use std::time::Duration;

/// The serial crate's line settings for a saved session's options.
pub fn line_settings(o: &SerialOptions) -> myterm_serial::LineSettings {
    myterm_serial::LineSettings {
        baud: o.baud,
        data_bits: o.data_bits,
        parity: match o.parity {
            Parity::None => myterm_serial::Parity::None,
            Parity::Odd => myterm_serial::Parity::Odd,
            Parity::Even => myterm_serial::Parity::Even,
        },
        stop_bits: o.stop_bits,
        flow: match o.flow {
            Flow::None => myterm_serial::FlowControl::None,
            Flow::RtsCts => myterm_serial::FlowControl::RtsCts,
            Flow::XonXoff => myterm_serial::FlowControl::XonXoff,
        },
    }
}

/// The reverse mapping, for applying a vendor preset in the editor.
pub fn from_line_settings(port: String, s: &myterm_serial::LineSettings) -> SerialOptions {
    SerialOptions {
        port,
        baud: s.baud,
        data_bits: s.data_bits,
        parity: match s.parity {
            myterm_serial::Parity::None => Parity::None,
            myterm_serial::Parity::Odd => Parity::Odd,
            myterm_serial::Parity::Even => Parity::Even,
        },
        stop_bits: s.stop_bits,
        flow: match s.flow {
            myterm_serial::FlowControl::None => Flow::None,
            myterm_serial::FlowControl::RtsCts => Flow::RtsCts,
            myterm_serial::FlowControl::XonXoff => Flow::XonXoff,
        },
        break_ms: None,
    }
}

/// BREAK length for a session (default 250 ms, capped by the serial crate).
pub fn break_duration(o: &SerialOptions) -> Duration {
    o.break_ms
        .map(|ms| Duration::from_millis(u64::from(ms)))
        .unwrap_or(myterm_serial::DEFAULT_BREAK)
        .min(myterm_serial::MAX_BREAK)
}

struct SerialCtl(myterm_serial::Control);

impl StreamControl for SerialCtl {
    fn send_break(&self, duration: Duration) -> std::io::Result<()> {
        self.0.send_break(duration)
    }
    fn close(&self) {
        self.0.close()
    }
}

pub fn serial_spec(o: &SerialOptions) -> StreamSpec {
    let path = o.port.clone();
    let settings = line_settings(o);
    StreamSpec {
        connecting: Some(format!("Opening {path} at {}…", settings.summary())),
        connect: Box::new(move || {
            let conn = myterm_serial::open(&path, &settings)?;
            Ok(Stream {
                banner: Some(format!(
                    "Opened {} at {}. Press Enter if the device shows no prompt.",
                    conn.path,
                    settings.summary()
                )),
                reader: Box::new(conn.reader),
                writer: Box::new(conn.writer),
                control: Arc::new(SerialCtl(conn.control)),
            })
        }),
    }
}

struct TelnetCtl(myterm_telnet::Control);

impl StreamControl for TelnetCtl {
    fn resize(&self, size: Size) {
        // A failed NAWS write means the socket is gone; the reader reports the disconnect.
        let _ = self.0.resize(size.cols, size.rows);
    }
    fn send_break(&self, _duration: Duration) -> std::io::Result<()> {
        // Telnet's BREAK is a command byte (IAC BRK), not a line condition: the duration doesn't apply.
        self.0.break_()
    }
    fn send_signal(&self, signal: Signal) -> std::io::Result<()> {
        let s = match signal {
            Signal::Int => myterm_telnet::Signal::Interrupt,
            Signal::AbortOutput => myterm_telnet::Signal::AbortOutput,
            Signal::AreYouThere => myterm_telnet::Signal::AreYouThere,
            _ => {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::Unsupported,
                    "telnet has no command for this signal",
                ));
            }
        };
        self.0.signal(s)
    }
    fn set_read_timeout(&self, timeout: Option<Duration>) {
        let _ = self.0.set_read_timeout(timeout);
    }
    fn close(&self) {
        self.0.close()
    }
}

/// Tests open telnet tabs without dialling: a real `connect` posts the "Connecting…" banner, and a failure posts
/// "Couldn't connect", both from the session's I/O thread. That wakes the view's task from a thread GPUI's test
/// scheduler doesn't own, and it rejects that as non-deterministic, so a test that opens a live tab would flake.
/// While set, [`telnet_spec`] parks in `connect` instead: the pane is live (not exited) but no I/O thread ever
/// posts. See `workspace::middle_click_ui_tests`.
#[cfg(test)]
static PARKED_TEST_STREAMS: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

/// Test-only: switch the parked telnet streams on or off for the rest of the test. Compiled out of shipping builds.
#[cfg(test)]
pub fn set_parked_test_streams(enabled: bool) {
    PARKED_TEST_STREAMS.store(enabled, std::sync::atomic::Ordering::SeqCst);
}

#[cfg(test)]
fn parked_test_spec() -> StreamSpec {
    StreamSpec {
        connecting: None,
        connect: Box::new(|| {
            loop {
                std::thread::park();
            }
        }),
    }
}

/// `term` is the TTYPE answer (TERM-126): a saved session's terminal type, already checked, or the default.
pub fn telnet_spec(host: &str, port: u16, term: &str, size: (u16, u16)) -> StreamSpec {
    #[cfg(test)]
    if PARKED_TEST_STREAMS.load(std::sync::atomic::Ordering::Acquire) {
        return parked_test_spec();
    }
    let mut cfg = myterm_telnet::Config::new(host.trim(), port);
    (cfg.cols, cfg.rows) = size;
    if myterm_sessions::valid_term(term) {
        cfg.term_type = term.to_string();
    }
    StreamSpec {
        connecting: Some(format!("Connecting to {}:{port} (telnet)…", cfg.host)),
        connect: Box::new(move || {
            let conn = myterm_telnet::connect(&cfg)?;
            Ok(Stream {
                banner: Some(format!(
                    "Connected to {}. Telnet is unencrypted: everything you type, passwords included, is sent in clear text.",
                    conn.peer
                )),
                reader: Box::new(conn.reader),
                writer: Box::new(conn.writer),
                control: Arc::new(TelnetCtl(conn.control)),
            })
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saved_options_map_to_line_settings_and_back() {
        let o = SerialOptions {
            port: "COM3".into(),
            baud: 115_200,
            data_bits: 7,
            parity: Parity::Even,
            stop_bits: 2,
            flow: Flow::RtsCts,
            break_ms: None,
        };
        let s = line_settings(&o);
        assert_eq!(s.summary(), "115200 7E2 RTS/CTS");
        assert_eq!(
            s.summary(),
            o.summary(),
            "both crates describe it the same way"
        );
        assert_eq!(from_line_settings("COM3".into(), &s), o);
        let x = SerialOptions {
            flow: Flow::XonXoff,
            parity: Parity::Odd,
            ..SerialOptions::default()
        };
        assert_eq!(line_settings(&x).summary(), "9600 8O1 XON/XOFF");
        assert_eq!(
            line_settings(&SerialOptions::default()),
            myterm_serial::LineSettings::default()
        );
    }

    #[test]
    fn break_length_defaults_and_is_capped() {
        let mut o = SerialOptions::default();
        assert_eq!(break_duration(&o), Duration::from_millis(250));
        o.break_ms = Some(600_000);
        assert_eq!(break_duration(&o), myterm_serial::MAX_BREAK);
    }
}
