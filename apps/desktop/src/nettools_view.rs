//! Network tools tab (TOOL-001): ping, TCP port check, DNS lookup, traceroute, TLS inspection, subnet
//! calculation, Wake-on-LAN and the local socket list (TOOL-103), run from this computer through
//! `MyTerm-nettools`.
//!
//! Nothing runs until the user presses Run (or ↩); the local socket list is refreshed explicitly (no polling).
//! Each run lives on its own worker thread; this view only receives its events, so the UI never waits on the
//! network. Every tool keeps its own last result, and switching tools never stops a run. Results are bounded by
//! the engine (≤ 100 echoes, ≤ 64 ports, 30 hops, ≤ 4000 sockets) and again here (`MAX_ROWS`). Idle cost is
//! zero: no timers, no animation; the RTT bars and the sparkline are static shapes.

use crate::assets::icon;
use crate::text_input::InputEvent;
use crate::text_input::TextInput;
use crate::theme::{self, c, color, size};
use crate::workspace::{Workspace, keycap};
use futures::StreamExt;
use gpui::{
    App, ClipboardItem, Context, Entity, FocusHandle, Focusable, FontWeight, KeyDownEvent, Task,
    Window, div, prelude::*, px,
};
use myterm_nettools::{
    self as nt, Event, Hop, Outcome, PingEvent, PingOptions, PingSummary, PortState, Run,
    SocketRow, filter_rows,
};

/// Most result rows kept per tool (the engine already bounds every tool below this).
const MAX_ROWS: usize = 400;
/// Width of the RTT bar track, in logical pixels.
const BAR_W: f32 = 140.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tool {
    Ping,
    Ports,
    Sockets,
    Dns,
    Trace,
    Wol,
    Subnet,
    Tls,
}

const TOOLS: [(Tool, &str, &str); 8] = [
    (Tool::Ping, "Ping", "clock"),
    (Tool::Ports, "Port check", "plug"),
    (Tool::Sockets, "Local ports", "list"),
    (Tool::Dns, "DNS", "globe"),
    (Tool::Trace, "Traceroute", "link"),
    (Tool::Wol, "Wake-on-LAN", "bolt"),
    (Tool::Subnet, "Subnet", "globe"),
    (Tool::Tls, "TLS", "lock"),
];

impl Tool {
    fn index(self) -> usize {
        self as usize
    }

    fn name(self) -> &'static str {
        TOOLS[self.index()].1
    }
}

#[derive(Clone, PartialEq)]
enum Status {
    Idle,
    Running,
    Done,
    Stopped,
    TimedOut,
    Failed(String),
}

enum Row {
    Command(String),
    Note(String),
    Reply(nt::Reply),
    Lost { seq: u32, reason: Option<String> },
    Summary(PingSummary),
    Port { port: u16, state: Option<PortState> },
    Addr { kind: &'static str, ip: String },
    Timing(f64),
    Hop(Hop),
    Wol(String),
    Tls(nt::TlsReport),
    Socket(SocketRow),
}

#[derive(Default)]
struct ToolState {
    rows: Vec<Row>,
    status: Option<Status>,
    run: Option<Run>,
    /// Largest RTT so far (scales the ping bars; only grows during a run).
    max_rtt: f64,
    /// Per-echo RTTs for the sparkline (`None` = lost), in sequence order.
    spark: Vec<Option<f64>>,
    truncated: bool,
    _task: Option<Task<()>>,
}

impl ToolState {
    fn status(&self) -> Status {
        self.status.clone().unwrap_or(Status::Idle)
    }

    fn push(&mut self, row: Row) {
        if self.rows.len() < MAX_ROWS {
            self.rows.push(row);
        } else {
            self.truncated = true;
        }
    }
}

pub struct NettoolsView {
    /// The page's scroll position and scrollbar (BUG-110).
    pub(crate) scroll: crate::page_scroll::PageScroll,
    tool: Tool,
    states: [ToolState; TOOLS.len()],
    target: Entity<TextInput>,
    count: Entity<TextInput>,
    ports: Entity<TextInput>,
    mac: Entity<TextInput>,
    broadcast: Entity<TextInput>,
    tls_port: Entity<TextInput>,
    sockets_filter: Entity<TextInput>,
    sockets_listening: bool,
    sockets_source: Option<String>,
    sockets_note: Option<String>,
    sockets_seq: u64,
    sockets_filter_sub: Option<gpui::Subscription>,
    resolve_names: bool,
    /// The selected session's host, offered as a one-click target when it isn't the current one.
    suggestion: Option<String>,
    subnet_result: Option<String>,
    error: Option<String>,
    copied: bool,
    focus: FocusHandle,
}

impl Focusable for NettoolsView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

fn fmt_ms(v: f64) -> String {
    if v < 10.0 {
        format!("{v:.2} ms")
    } else if v < 100.0 {
        format!("{v:.1} ms")
    } else {
        format!("{v:.0} ms")
    }
}

impl NettoolsView {
    /// `prefill`: a host to put in the target field (the selected session's host). Nothing runs.
    pub fn new(prefill: Option<String>, cx: &mut Context<Self>) -> NettoolsView {
        let field = |placeholder: &str, value: &str, max: usize, cx: &mut Context<Self>| {
            let (p, v) = (placeholder.to_string(), value.to_string());
            cx.new(move |cx| {
                TextInput::new(&p, &v, cx)
                    .mono()
                    .first_line_paste()
                    .max_len(max)
            })
        };
        let sockets_filter = field("filter: port, state, process, pid", "", 120, cx);
        let sockets_filter_sub = cx.subscribe(
            &sockets_filter,
            |_this: &mut NettoolsView,
             _: Entity<TextInput>,
             _: &InputEvent,
             cx: &mut Context<Self>| {
                cx.notify();
            },
        );
        NettoolsView {
            scroll: crate::page_scroll::PageScroll::new(),
            tool: Tool::Ping,
            states: Default::default(),
            target: field(
                "host name or IP, e.g. 192.0.2.10 or switch01.lab.example",
                prefill.as_deref().unwrap_or(""),
                253,
                cx,
            ),
            count: field("4", "4", 3, cx),
            ports: field("e.g. 22,80,443,3389,8000-8010", "22,80,443", 200, cx),
            mac: field("e.g. 00:11:22:33:44:55 or 0011.2233.4455", "", 32, cx),
            broadcast: field("255.255.255.255", "", 15, cx),
            tls_port: field("443", "443", 5, cx),
            sockets_filter,
            sockets_listening: false,
            sockets_source: None,
            sockets_note: None,
            sockets_seq: 0,
            sockets_filter_sub: Some(sockets_filter_sub),
            resolve_names: false,
            suggestion: None,
            subnet_result: None,
            error: None,
            copied: false,
            focus: cx.focus_handle(),
        }
    }

    /// Offers `host` (the selected session's) as a target when the tab is shown again. Never runs anything.
    pub fn suggest(&mut self, host: Option<String>, cx: &mut Context<Self>) {
        let current = self.target.read(cx).text();
        self.suggestion = host.filter(|h| !h.is_empty() && *h != current.trim());
        cx.notify();
    }

    fn state(&self) -> &ToolState {
        &self.states[self.tool.index()]
    }

    fn select(&mut self, tool: Tool, window: &mut Window, cx: &mut Context<Self>) {
        self.tool = tool;
        self.error = None;
        self.subnet_result = None;
        self.copied = false;
        let should_refresh = tool == Tool::Sockets
            && matches!(
                self.states[tool.index()].status(),
                Status::Idle | Status::Failed(_)
            )
            && self.states[tool.index()].run.is_none();
        let field = if tool == Tool::Wol {
            &self.mac
        } else {
            &self.target
        };
        window.focus(&field.focus_handle(cx), cx);
        if should_refresh {
            self.refresh_sockets(cx);
        } else {
            cx.notify();
        }
    }

    /// Re-reads the local socket table on a worker thread and replaces the last result.
    fn refresh_sockets(&mut self, cx: &mut Context<Self>) {
        let idx = Tool::Sockets.index();
        if self.states[idx].status() == Status::Running {
            return;
        }
        self.states[idx].status = Some(Status::Running);
        self.states[idx].rows.clear();
        self.states[idx].truncated = false;
        self.sockets_source = None;
        self.sockets_note = None;
        let seq = self.sockets_seq + 1;
        self.sockets_seq = seq;
        cx.notify();
        let (tx, mut rx) =
            futures::channel::mpsc::unbounded::<(u64, Result<nt::Snapshot, String>)>();
        let notify = move |item| {
            let _ = tx.unbounded_send(item);
        };
        std::thread::spawn(move || {
            let r = nt::sockets::collect();
            notify((seq, r));
        });
        let task = cx.spawn(async move |this, cx| {
            while let Some((seen, r)) = rx.next().await {
                if seen != seq {
                    continue;
                }
                if this.update(cx, |v, cx| v.finish_sockets(r, cx)).is_err() {
                    break;
                }
            }
        });
        self.states[idx]._task = Some(task);
    }

    fn finish_sockets(&mut self, result: Result<nt::Snapshot, String>, cx: &mut Context<Self>) {
        let (rows, status, source, note) = match result {
            Ok(snap) => (
                snap.rows.into_iter().map(Row::Socket).collect(),
                Status::Done,
                Some(snap.source),
                snap.note,
            ),
            Err(e) => (Vec::new(), Status::Failed(e), None, None),
        };
        let st = &mut self.states[Tool::Sockets.index()];
        st.rows = rows;
        st.status = Some(status);
        st.truncated = false;
        self.sockets_source = source;
        self.sockets_note = note;
        cx.notify();
    }

    fn start(&mut self, cx: &mut Context<Self>) {
        let tool = self.tool;
        if tool == Tool::Subnet {
            let target = self.target.read(cx).text().trim().to_string();
            match myterm_nettools::subnet::calculate(&target) {
                Ok(s) => {
                    let bc = s
                        .broadcast
                        .map(|b| b.to_string())
                        .unwrap_or_else(|| "n/a (IPv6)".into());
                    let mask = if s.prefix <= 32 {
                        // compute netmask for ipv4
                        if target.contains(':') {
                            format!("/{}", s.prefix)
                        } else {
                            let m: u32 = if s.prefix == 0 {
                                0
                            } else {
                                !0u32 << (32 - s.prefix)
                            };
                            format!("{}", std::net::Ipv4Addr::from(m))
                        }
                    } else {
                        format!("/{}", s.prefix)
                    };
                    self.subnet_result = Some(format!(
                        "Network: {}\nBroadcast: {}\nPrefix: /{}\nHosts: {}\nNetmask: {}",
                        s.network, bc, s.prefix, s.host_count, mask
                    ));
                    self.error = None;
                }
                Err(e) => {
                    self.subnet_result = None;
                    self.error = Some(e);
                }
            }
            cx.notify();
            return;
        }
        if tool == Tool::Sockets {
            if self.states[Tool::Sockets.index()].status() != Status::Running {
                self.refresh_sockets(cx);
            }
            return;
        }
        if self.states[tool.index()].run.is_some() {
            return;
        }
        self.error = None;
        self.copied = false;
        let text = |e: &Entity<TextInput>, cx: &Context<Self>| e.read(cx).text().trim().to_string();
        let target = text(&self.target, cx);
        // The engine's events arrive on its worker thread; forward them to this view on the UI thread.
        let (tx, mut rx) = futures::channel::mpsc::unbounded::<Event>();
        let notify = move |e| {
            let _ = tx.unbounded_send(e);
        };
        let started = match tool {
            Tool::Ping => match text(&self.count, cx).parse::<u32>() {
                Ok(n @ 1..=100) => nt::ping(
                    &target,
                    PingOptions {
                        count: n,
                        ..PingOptions::default()
                    },
                    notify,
                ),
                _ => Err("Count: enter a number from 1 to 100.".into()),
            },
            Tool::Ports => nt::port_check(
                &target,
                &text(&self.ports, cx),
                nt::port::DEFAULT_TIMEOUT,
                notify,
            ),
            Tool::Dns => nt::dns_lookup(&target, notify),
            Tool::Trace => nt::traceroute(&target, self.resolve_names, notify),
            Tool::Wol => nt::wake_on_lan(&text(&self.mac, cx), &text(&self.broadcast, cx), notify),
            Tool::Subnet => {
                // handled above; unreachable
                Err("unused".into())
            }
            Tool::Sockets => Err("unused".into()),
            Tool::Tls => match tls_port(&text(&self.tls_port, cx)) {
                Ok(port) => nt::tls_inspect(&target, port, notify),
                Err(e) => Err(e),
            },
        };
        match started {
            Err(e) => self.error = Some(e),
            Ok(run) => {
                let task = cx.spawn(async move |this, cx| {
                    while let Some(e) = rx.next().await {
                        if this.update(cx, |v, cx| v.handle(tool, e, cx)).is_err() {
                            break;
                        }
                    }
                });
                // Replacing the state drops the previous run's task and handle.
                self.states[tool.index()] = ToolState {
                    status: Some(Status::Running),
                    run: Some(run),
                    _task: Some(task),
                    ..ToolState::default()
                };
            }
        }
        cx.notify();
    }

    fn stop(&mut self, cx: &mut Context<Self>) {
        if let Some(run) = &self.states[self.tool.index()].run {
            run.stop(); // the engine kills the tool and reports Finished(Stopped)
        }
        cx.notify();
    }

    fn handle(&mut self, tool: Tool, e: Event, cx: &mut Context<Self>) {
        let st = &mut self.states[tool.index()];
        match e {
            Event::Started(cmd) => st.push(Row::Command(cmd)),
            Event::Note(n) => st.push(Row::Note(n)),
            Event::Ping(PingEvent::Reply(r)) => {
                st.max_rtt = st.max_rtt.max(r.rtt_ms);
                st.spark.push(Some(r.rtt_ms));
                st.push(Row::Reply(r));
            }
            Event::Ping(PingEvent::Lost { seq, reason }) => {
                st.spark.push(None);
                st.push(Row::Lost { seq, reason });
            }
            Event::PingSummary(s) => st.push(Row::Summary(s)),
            Event::PortsPlanned { ports, .. } => {
                for port in ports {
                    st.push(Row::Port { port, state: None });
                }
            }
            Event::Port(r) => {
                if let Some(Row::Port { state, .. }) = st
                    .rows
                    .iter_mut()
                    .find(|row| matches!(row, Row::Port { port, .. } if *port == r.port))
                {
                    *state = Some(r.state);
                }
            }
            Event::Dns(a) => {
                for ip in a.v4 {
                    st.push(Row::Addr {
                        kind: "A",
                        ip: ip.to_string(),
                    });
                }
                for ip in a.v6 {
                    st.push(Row::Addr {
                        kind: "AAAA",
                        ip: ip.to_string(),
                    });
                }
                st.push(Row::Timing(a.elapsed_ms));
            }
            Event::Hop(h) => st.push(Row::Hop(h)),
            Event::Tls(r) => st.push(Row::Tls(r)),
            Event::WolSent { mac, to, copies } => st.push(Row::Wol(format!(
                "Sent {copies} magic packets for {mac} to {to}. The computer should wake within a few seconds if Wake-on-LAN is enabled on it."
            ))),
            Event::Finished(o) => {
                st.run = None;
                st.status = Some(match o {
                    Outcome::Done => Status::Done,
                    Outcome::Stopped => Status::Stopped,
                    Outcome::TimedOut => Status::TimedOut,
                    Outcome::Failed(m) => Status::Failed(m),
                });
            }
        }
        cx.notify();
    }

    fn results_text(&self) -> String {
        let st = self.state();
        let mut out = format!(
            "MyTerm {} \u{2014} {}\n",
            self.tool.name(),
            status_label(&st.status())
        );
        for row in &st.rows {
            out.push_str(&row_text(row));
            out.push('\n');
        }
        if st.truncated {
            out.push_str("(more results were not kept)\n");
        }
        out
    }

    fn on_key(&mut self, ev: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let k = &ev.keystroke;
        if k.modifiers.platform || k.modifiers.control || k.modifiers.alt {
            return;
        }
        match k.key.as_str() {
            "enter" if self.state().run.is_none() => self.start(cx),
            "escape" if self.state().run.is_some() => self.stop(cx),
            "tab" if k.modifiers.shift => window.focus_prev(cx),
            "tab" => window.focus_next(cx),
            _ => return,
        }
        cx.stop_propagation();
    }

    fn form(&self, cx: &mut Context<Self>) -> gpui::AnyElement {
        let row = |label: &'static str, control: gpui::AnyElement| {
            div()
                .flex()
                .items_center()
                .gap_3()
                .min_h(px(32.0))
                .child(
                    div()
                        .w(px(110.0))
                        .flex_none()
                        .text_color(c(color::TEXT_SECONDARY))
                        .child(label),
                )
                .child(div().flex_1().min_w_0().child(control))
        };
        let caption = |text: &'static str| {
            div()
                .text_size(px(size::UI_SECONDARY))
                .text_color(c(color::TEXT_TERTIARY))
                .child(text)
        };
        let mut d = div()
            .p_4()
            .rounded(px(crate::theme::size::R_LG))
            .bg(c(color::SURFACE))
            .border_1()
            .border_color(c(color::BORDER))
            .flex()
            .flex_col()
            .gap_2();
        if self.tool != Tool::Wol && self.tool != Tool::Sockets {
            d = d.child(row("Target", self.target.clone().into_any_element()));
            if let Some(host) = self.suggestion.clone() {
                let h = host.clone();
                d = d.child(row(
                    "",
                    div()
                        .id("nt-suggest")
                        .flex()
                        .items_center()
                        .gap_1()
                        .cursor_pointer()
                        .text_size(px(size::UI_SECONDARY))
                        .text_color(c(color::ACCENT))
                        .hover(|s| s.underline())
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let h = h.clone();
                            this.target.update(cx, |t, cx| t.set_text(&h, cx));
                            this.suggestion = None;
                            cx.notify();
                        }))
                        .child(icon("server", 12.0, color::ACCENT))
                        .child(format!("Use the selected session's host: {host}"))
                        .into_any_element(),
                ));
            }
        }
        match self.tool {
            Tool::Ping => {
                d = d.child(row(
                    "Count",
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(div().w(px(64.0)).child(self.count.clone()))
                        .child(caption(
                            "echo requests (1\u{2013}100), 2 s wait for each reply",
                        ))
                        .into_any_element(),
                ));
            }
            Tool::Ports => {
                d = d
                    .child(row("Ports", self.ports.clone().into_any_element()))
                    .child(row(
                        "",
                        caption("Up to 64 ports, 16 at a time, 3 s each. A reachability check with a full TCP connect, not a port scanner: no SYN scans, no host ranges.")
                            .into_any_element(),
                    ));
            }
            Tool::Sockets => {
                let listening = self.sockets_listening;
                let controls = div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(div().flex_1().min_w_0().child(self.sockets_filter.clone()))
                    .child(
                        div()
                            .id("nt-sockets-listening")
                            .flex()
                            .items_center()
                            .gap_1()
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.sockets_listening = !this.sockets_listening;
                                cx.notify();
                            }))
                            .child(
                                div()
                                    .size(px(14.0))
                                    .rounded(px(4.0))
                                    .border_1()
                                    .border_color(c(if listening {
                                        color::ACCENT
                                    } else {
                                        color::CONTROL_BORDER
                                    }))
                                    .when(listening, |d| {
                                        d.bg(c(color::ACCENT)).child(icon(
                                            "check",
                                            10.0,
                                            color::ON_FILL,
                                        ))
                                    }),
                            )
                            .child("listening only")
                            .child(caption("refresh re-reads the OS table")),
                    );
                d = d
                    .child(row("", controls.into_any_element()))
                    .child(row(
                        "",
                        caption("Read-only snapshot of this computer's TCP/UDP endpoints, with the owning PID/process (netstat -ano + tasklist on Windows, ss -tunap, or lsof -i -P -n on Unix). Refresh re-reads the table; no packets are sent. Sockets owned by other users may show no process name.")
                            .into_any_element(),
                    ));
            }
            Tool::Dns => {
                d = d.child(row(
                    "",
                    caption("A and AAAA records from this computer's resolver (hosts file, VPN DNS included). Reverse (PTR) lookup isn't available yet.")
                        .into_any_element(),
                ));
            }
            Tool::Trace => {
                let on = self.resolve_names;
                d = d.child(row(
                    "",
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(
                            div()
                                .id("nt-resolve")
                                .flex()
                                .items_center()
                                .gap_2()
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.resolve_names = !this.resolve_names;
                                    cx.notify();
                                }))
                                .child(
                                    div()
                                        .size(px(16.0))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .rounded(px(4.0))
                                        .border_1()
                                        .border_color(c(if on { color::ACCENT } else { color::CONTROL_BORDER }))
                                        .when(on, |d| d.bg(c(color::ACCENT)).child(icon("check", 12.0, color::ON_FILL))),
                                )
                                .child("Resolve hop names (slower)"),
                        )
                        .child(caption("Up to 30 hops, 3 probes per hop, 2 s wait, using this computer's traceroute."))
                        .into_any_element(),
                ));
            }
            Tool::Wol => {
                d = d
                    .child(row("MAC address", self.mac.clone().into_any_element()))
                    .child(row("Broadcast", self.broadcast.clone().into_any_element()))
                    .child(row(
                        "",
                        caption("Sends 3 magic packets to UDP port 9. Reaches the local network (or a directed broadcast such as 192.0.2.255 that your router forwards).")
                            .into_any_element(),
                    ));
            }
            Tool::Subnet => {
                d = d.child(row(
                    "",
                    caption("Enter a CIDR (IPv4 or IPv6), e.g. 192.168.1.0/24 or 2001:db8::/64, then press Run.")
                        .into_any_element(),
                ));
            }
            Tool::Tls => {
                d = d
                    .child(row(
                        "Port",
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(div().w(px(64.0)).child(self.tls_port.clone()))
                            .child(caption("e.g. 443, 8443, 993"))
                            .into_any_element(),
                    ))
                    .child(row(
                        "",
                        caption("TLS 1.2 or newer. Shows the protocol, cipher and the server's certificate (subject, issuer, names, validity, SHA-256 fingerprint). An untrusted certificate is described too, with the reason. No application data is sent.")
                            .into_any_element(),
                    ));
            }
        }
        let running = self.state().run.is_some();
        let has_rows = !self.state().rows.is_empty();
        d.when_some(self.error.clone(), |d, e| {
            d.child(div().text_color(c(color::ERROR)).child(e))
        })
        .when_some(self.subnet_result.clone(), |d, r| {
            d.child(
                div()
                    .text_color(c(color::TEXT_SECONDARY))
                    .whitespace_normal()
                    .child(r),
            )
        })
        .child(
            div()
                .flex()
                .items_center()
                .gap_3()
                .pt_1()
                .child(if self.tool == Tool::Sockets {
                    div()
                        .flex_1()
                        .text_size(px(size::CAPTION))
                        .text_color(c(color::TEXT_TERTIARY))
                        .child(
                            "refresh re-reads the OS table; nothing runs until you press Refresh",
                        )
                } else {
                    div()
                        .flex_1()
                        .flex()
                        .items_center()
                        .gap_1()
                        .text_size(px(size::CAPTION))
                        .text_color(c(color::TEXT_TERTIARY))
                        .child(keycap("↩"))
                        .child(if self.tool == Tool::Wol {
                            " send   "
                        } else {
                            " run   "
                        })
                        .child(keycap("esc"))
                        .child(" stop")
                })
                .child(
                    Workspace::button(
                        "nt-copy",
                        if self.copied { "check" } else { "copy" },
                        if self.copied {
                            "Copied"
                        } else {
                            "Copy results"
                        },
                        false,
                    )
                    .when(!has_rows, |d| d.opacity(0.5))
                    .when(has_rows, |d| {
                        d.on_click(cx.listener(|this, _, _, cx| {
                            let text = if this.tool == Tool::Sockets {
                                this.sockets_text(cx)
                            } else {
                                this.results_text()
                            };
                            cx.write_to_clipboard(ClipboardItem::new_string(text));
                            this.copied = true;
                            cx.notify();
                        }))
                    }),
                )
                .child(if self.tool == Tool::Sockets {
                    Workspace::button("nt-refresh", "refresh", "Refresh", true)
                        .on_click(cx.listener(|this, _, _, cx| this.refresh_sockets(cx)))
                } else if running {
                    Workspace::button("nt-stop", "close", "Stop", false)
                        .on_click(cx.listener(|this, _, _, cx| this.stop(cx)))
                } else {
                    Workspace::button(
                        "nt-run",
                        "chevron-right",
                        if self.tool == Tool::Wol {
                            "Send"
                        } else {
                            "Run"
                        },
                        true,
                    )
                    .on_click(cx.listener(|this, _, _, cx| this.start(cx)))
                }),
        )
        .into_any_element()
    }

    fn results(&self, cx: &mut Context<Self>) -> gpui::AnyElement {
        if self.tool == Tool::Sockets {
            return self.sockets_results(cx);
        }
        let st = self.state();
        let status = st.status();
        if status == Status::Idle {
            return div()
                .pt_6()
                .flex()
                .flex_col()
                .items_center()
                .gap_2()
                .text_color(c(color::TEXT_TERTIARY))
                .child(icon(TOOLS[self.tool.index()].2, 28.0, color::TEXT_TERTIARY))
                .child("Results appear here. Nothing runs until you press Run.")
                .into_any_element();
        }
        let (label_color, label) = (status_color(&status), status_label(&status));
        let mut list = div()
            .flex()
            .flex_col()
            .rounded(px(8.0))
            .border_1()
            .border_color(c(color::SEPARATOR))
            .bg(c(color::SURFACE))
            .px_3()
            .py_2()
            .gap(px(2.0))
            .font_family(theme::MONO_FONT)
            .text_size(px(size::UI_SECONDARY))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .pb_1()
                    .font_family(theme::UI_FONT)
                    .child(div().size(px(8.0)).rounded_full().bg(c(label_color)))
                    .child(
                        div()
                            .text_color(c(label_color))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(label),
                    ),
            );
        for row in &st.rows {
            list = list.child(self.row_view(row, st));
        }
        if st.truncated {
            list = list.child(
                div()
                    .text_color(c(color::TEXT_TERTIARY))
                    .child("(more results were not kept)"),
            );
        }
        list.into_any_element()
    }

    fn sockets_shown(&self, query: &str) -> Vec<&SocketRow> {
        let st = &self.states[Tool::Sockets.index()];
        let all: Vec<&SocketRow> = st
            .rows
            .iter()
            .filter_map(|row| match row {
                Row::Socket(s) => Some(s),
                _ => None,
            })
            .collect();
        filter_rows(all.iter().copied(), query, self.sockets_listening)
    }

    fn sockets_results(&self, cx: &mut Context<Self>) -> gpui::AnyElement {
        let st = &self.states[Tool::Sockets.index()];
        let status = st.status();
        let query = self.sockets_filter.read(cx).text();
        let shown = self.sockets_shown(&query);
        let all: Vec<&SocketRow> = st
            .rows
            .iter()
            .filter_map(|row| match row {
                Row::Socket(s) => Some(s),
                _ => None,
            })
            .collect();
        let header = match &status {
            Status::Running => div()
                .flex()
                .items_center()
                .gap_2()
                .pb_1()
                .font_family(theme::UI_FONT)
                .child(
                    div()
                        .size(px(8.0))
                        .rounded_full()
                        .bg(c(status_color(&status))),
                )
                .child(
                    div()
                        .text_color(c(color::ACCENT))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child("Reading the socket table…"),
                ),
            Status::Failed(msg) => div()
                .flex()
                .items_center()
                .gap_2()
                .pb_1()
                .font_family(theme::UI_FONT)
                .child(
                    div()
                        .size(px(8.0))
                        .rounded_full()
                        .bg(c(status_color(&status))),
                )
                .child(
                    div()
                        .text_color(c(color::ERROR))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(msg.clone()),
                ),
            _ => {
                let mut h = div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .pb_1()
                    .font_family(theme::UI_FONT)
                    .child(
                        div()
                            .size(px(8.0))
                            .rounded_full()
                            .bg(c(status_color(&status))),
                    )
                    .child(
                        div()
                            .text_color(c(status_color(&status)))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(format!("{} of {} sockets", shown.len(), all.len())),
                    );
                if let Some(source) = &self.sockets_source {
                    h = h.child(
                        div()
                            .text_color(c(color::TEXT_TERTIARY))
                            .child(format!("· {source}")),
                    );
                }
                h
            }
        };
        let mut list = div()
            .flex()
            .flex_col()
            .rounded(px(8.0))
            .border_1()
            .border_color(c(color::SEPARATOR))
            .bg(c(color::SURFACE))
            .px_3()
            .py_2()
            .gap(px(2.0))
            .font_family(theme::MONO_FONT)
            .text_size(px(size::UI_SECONDARY))
            .child(header);
        if let Some(note) = &self.sockets_note {
            list = list.child(
                div()
                    .text_color(c(color::TEXT_SECONDARY))
                    .child(note.clone()),
            );
        }
        if matches!(status, Status::Idle) {
            return div()
                .pt_6()
                .flex()
                .flex_col()
                .items_center()
                .gap_2()
                .text_color(c(color::TEXT_TERTIARY))
                .child(icon(
                    TOOLS[Tool::Sockets.index()].2,
                    28.0,
                    color::TEXT_TERTIARY,
                ))
                .child("Press Refresh to read the local socket table.")
                .into_any_element();
        }
        if matches!(status, Status::Failed(_)) {
            return list.into_any_element();
        }
        if all.is_empty() {
            list = list.child(
                div()
                    .text_color(c(color::TEXT_SECONDARY))
                    .child("No TCP/UDP sockets were reported."),
            );
            return list.into_any_element();
        }
        let cell = |w: f32, text: String, col: u32| {
            div().w(px(w)).flex_none().text_color(c(col)).child(text)
        };
        let state_color = |s: &SocketRow| match s.state.as_str() {
            "LISTEN" | "LISTENING" => color::OK,
            "ESTAB" | "ESTABLISHED" => color::ACCENT,
            _ => color::TEXT_SECONDARY,
        };
        list = list.child(
            div()
                .flex()
                .items_center()
                .gap_3()
                .pb_1()
                .text_size(px(size::CAPTION))
                .text_color(c(color::TEXT_TERTIARY))
                .child(cell(70.0, "PROTOCOL".into(), color::TEXT_TERTIARY))
                .child(cell(240.0, "LOCAL".into(), color::TEXT_TERTIARY))
                .child(cell(240.0, "REMOTE".into(), color::TEXT_TERTIARY))
                .child(cell(150.0, "STATE".into(), color::TEXT_TERTIARY))
                .child(cell(70.0, "PID".into(), color::TEXT_TERTIARY))
                .child(div().flex_1().min_w_0().child("PROCESS")),
        );
        for s in &shown {
            list = list.child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .min_h(px(20.0))
                    .child(cell(70.0, s.protocol.clone(), color::TEXT_TERTIARY))
                    .child(cell(240.0, s.local.clone(), color::TEXT))
                    .child(cell(240.0, s.remote.clone(), color::TEXT_SECONDARY))
                    .child(cell(150.0, s.state.clone(), state_color(s)))
                    .child(cell(70.0, s.pid_text(), color::TEXT_TERTIARY))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .overflow_hidden()
                            .child(s.process_text().to_string()),
                    ),
            );
        }
        if st.truncated {
            list = list.child(
                div()
                    .text_color(c(color::TEXT_TERTIARY))
                    .child("(more results were not kept)"),
            );
        }
        if !query.is_empty() || self.sockets_listening {
            list = list.child(div().text_color(c(color::TEXT_TERTIARY)).child(format!(
                "showing {} of {}",
                shown.len(),
                all.len()
            )));
        }
        list.into_any_element()
    }

    fn sockets_text(&self, cx: &mut Context<Self>) -> String {
        let query = self.sockets_filter.read(cx).text();
        let shown = self.sockets_shown(&query);
        let status = self.states[Tool::Sockets.index()].status();
        let mut out = format!("MyTerm Local ports — {}\n", status_label(&status));
        for s in &shown {
            out.push_str(&format!(
                "{}\t{}\t{}\t{}\t{}\t{}\n",
                s.protocol,
                s.local,
                s.remote,
                s.state,
                s.pid_text(),
                s.process_text()
            ));
        }
        if let Some(note) = &self.sockets_note {
            out.push_str(note);
            out.push('\n');
        }
        out
    }

    fn row_view(&self, row: &Row, st: &ToolState) -> gpui::AnyElement {
        let line = || div().flex().items_center().gap_3().min_h(px(18.0));
        let cell = |w: f32, text: String, col: u32| {
            div().w(px(w)).flex_none().text_color(c(col)).child(text)
        };
        match row {
            Row::Command(cmd) => line()
                .text_color(c(color::TEXT_TERTIARY))
                .child(format!("$ {cmd}"))
                .into_any_element(),
            Row::Note(n) => line()
                .text_color(c(color::TEXT_SECONDARY))
                .child(n.clone())
                .into_any_element(),
            Row::Reply(r) => {
                let frac = if st.max_rtt > 0.0 {
                    (r.rtt_ms / st.max_rtt).clamp(0.02, 1.0)
                } else {
                    0.02
                };
                line()
                    .child(cell(70.0, format!("seq {}", r.seq), color::TEXT_TERTIARY))
                    .child(cell(
                        64.0,
                        r.ttl.map_or_else(String::new, |t| format!("ttl {t}")),
                        color::TEXT_TERTIARY,
                    ))
                    .child(cell(
                        80.0,
                        if r.below {
                            format!("<{}", fmt_ms(r.rtt_ms))
                        } else {
                            fmt_ms(r.rtt_ms)
                        },
                        color::TEXT,
                    ))
                    .child(
                        div()
                            .w(px(BAR_W))
                            .h(px(6.0))
                            .rounded(px(3.0))
                            .bg(c(color::SEPARATOR))
                            .child(
                                div()
                                    .h_full()
                                    .w(px(BAR_W * frac as f32))
                                    .rounded(px(3.0))
                                    .bg(c(color::ACCENT)),
                            ),
                    )
                    .into_any_element()
            }
            Row::Lost { seq, reason } => line()
                .child(cell(70.0, format!("seq {seq}"), color::TEXT_TERTIARY))
                .child(div().text_color(c(color::WARN)).child(match reason {
                    Some(r) => format!("no reply \u{2014} {r}"),
                    None => "timeout, no reply".to_string(),
                }))
                .into_any_element(),
            Row::Summary(s) => {
                let max = st.spark.iter().flatten().copied().fold(0.0, f64::max);
                let mut spark = div().flex().items_end().gap(px(1.0)).h(px(18.0));
                for v in st.spark.iter().take(100) {
                    spark = spark.child(match v {
                        Some(v) => div()
                            .w(px(3.0))
                            .h(px((if max > 0.0 {
                                (v / max).clamp(0.1, 1.0)
                            } else {
                                0.1
                            } * 18.0) as f32))
                            .bg(c(color::ACCENT)),
                        None => div()
                            .w(px(3.0))
                            .h(px(18.0))
                            .bg(c(color::ERROR))
                            .opacity(0.6),
                    });
                }
                div()
                    .pt_1()
                    .mt_1()
                    .border_t_1()
                    .border_color(c(color::SEPARATOR))
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_color(c(if s.received == s.sent {
                                color::OK
                            } else if s.received == 0 {
                                color::ERROR
                            } else {
                                color::WARN
                            }))
                            .child(summary_text(s)),
                    )
                    .when(!st.spark.is_empty(), |d| d.child(spark))
                    .into_any_element()
            }
            Row::Port { port, state } => {
                let (col, text) = match state {
                    None => (color::TEXT_TERTIARY, "\u{2026}".to_string()),
                    Some(PortState::Open(ms)) => (color::OK, format!("open      {}", fmt_ms(*ms))),
                    Some(PortState::Closed) => (
                        color::TEXT_SECONDARY,
                        "closed    (connection refused)".into(),
                    ),
                    Some(PortState::Filtered) => (
                        color::WARN,
                        "filtered  (no answer before the timeout)".into(),
                    ),
                    Some(PortState::Error(e)) => (color::ERROR, format!("error     {e}")),
                };
                line()
                    .child(cell(80.0, format!("{port}/tcp"), color::TEXT))
                    .child(div().text_color(c(col)).child(text))
                    .into_any_element()
            }
            Row::Addr { kind, ip } => line()
                .child(cell(48.0, (*kind).to_string(), color::TEXT_TERTIARY))
                .child(div().text_color(c(color::TEXT)).child(ip.clone()))
                .into_any_element(),
            Row::Timing(ms) => line()
                .text_color(c(color::TEXT_TERTIARY))
                .child(format!("answered in {}", fmt_ms(*ms)))
                .into_any_element(),
            Row::Hop(h) => line()
                .child(cell(
                    28.0,
                    h.hop.map_or_else(String::new, |n| n.to_string()),
                    color::TEXT_TERTIARY,
                ))
                .child(cell(
                    300.0,
                    hop_addr(h),
                    if h.silent() {
                        color::TEXT_TERTIARY
                    } else {
                        color::TEXT
                    },
                ))
                .child(
                    div()
                        .text_color(c(color::TEXT_SECONDARY))
                        .child(hop_rtts(h)),
                )
                .into_any_element(),
            Row::Wol(text) => line()
                .text_color(c(color::OK))
                .child(text.clone())
                .into_any_element(),
            Row::Tls(r) => {
                let (col, label) = if r.trusted {
                    (color::OK, "Certificate trusted".to_string())
                } else {
                    (
                        color::WARN,
                        format!(
                            "Certificate not trusted: {}",
                            r.trust_error.as_deref().unwrap_or("unknown reason")
                        ),
                    )
                };
                let mut d = div().flex().flex_col().gap(px(2.0)).py_1().child(
                    div()
                        .text_color(c(col))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(label),
                );
                for (k, v) in tls_lines(r) {
                    d = d.child(
                        line()
                            .items_start()
                            .child(cell(96.0, k.to_string(), color::TEXT_TERTIARY))
                            .child(
                                div()
                                    .flex_1()
                                    .text_color(c(color::TEXT))
                                    .whitespace_normal()
                                    .child(v),
                            ),
                    );
                }
                d.into_any_element()
            }
            Row::Socket(s) => line()
                .child(cell(70.0, s.protocol.clone(), color::TEXT_TERTIARY))
                .child(cell(240.0, s.local.clone(), color::TEXT))
                .child(cell(240.0, s.remote.clone(), color::TEXT_SECONDARY))
                .child(cell(150.0, s.state.clone(), color::TEXT_SECONDARY))
                .child(cell(70.0, s.pid_text(), color::TEXT_TERTIARY))
                .child(div().flex_1().min_w_0().child(s.process_text().to_string()))
                .into_any_element(),
        }
    }
}

fn status_label(s: &Status) -> String {
    match s {
        Status::Idle => "Ready".into(),
        Status::Running => "Running\u{2026}".into(),
        Status::Done => "Done".into(),
        Status::Stopped => "Stopped".into(),
        Status::TimedOut => "Timed out (the run's time limit was reached)".into(),
        Status::Failed(m) => format!("Error: {m}"),
    }
}

fn status_color(s: &Status) -> u32 {
    match s {
        Status::Idle | Status::Stopped => color::TEXT_SECONDARY,
        Status::Running => color::ACCENT,
        Status::Done => color::OK,
        Status::TimedOut => color::WARN,
        Status::Failed(_) => color::ERROR,
    }
}

fn summary_text(s: &PingSummary) -> String {
    let mut t = format!(
        "{} sent \u{00b7} {} received \u{00b7} {:.0}% loss",
        s.sent,
        s.received,
        s.loss_pct()
    );
    if let (Some(min), Some(avg), Some(max)) = (s.min_ms, s.avg_ms, s.max_ms) {
        t.push_str(&format!(
            " \u{00b7} min/avg/max {min:.2}/{avg:.2}/{max:.2} ms"
        ));
    }
    t
}

fn hop_addr(h: &Hop) -> String {
    match (&h.host, h.ip) {
        (Some(name), Some(ip)) => format!("{name} ({ip})"),
        (Some(name), None) => name.clone(),
        (None, Some(ip)) => ip.to_string(),
        (None, None) => h.note.clone().unwrap_or_else(|| "* no answer".into()),
    }
}

fn hop_rtts(h: &Hop) -> String {
    let mut t = h
        .rtts
        .iter()
        .map(|r| r.map_or_else(|| "*".to_string(), fmt_ms))
        .collect::<Vec<_>>()
        .join("  ");
    if let Some(n) = h.note.as_ref().filter(|n| n.starts_with('!')) {
        t.push_str("  ");
        t.push_str(n);
    }
    t
}

fn row_text(row: &Row) -> String {
    match row {
        Row::Command(c) => format!("$ {c}"),
        Row::Note(n) => n.clone(),
        Row::Reply(r) => format!(
            "seq {:<4} {:<8} {}{}",
            r.seq,
            r.ttl.map_or_else(String::new, |t| format!("ttl {t}")),
            if r.below { "<" } else { "" },
            fmt_ms(r.rtt_ms)
        ),
        Row::Lost { seq, reason } => format!(
            "seq {seq:<4} no reply{}",
            reason
                .as_ref()
                .map_or_else(String::new, |r| format!(" ({r})"))
        ),
        Row::Summary(s) => summary_text(s),
        Row::Port { port, state } => format!(
            "{:<10} {}",
            format!("{port}/tcp"),
            match state {
                None => "not checked".to_string(),
                Some(PortState::Open(ms)) => format!("open ({})", fmt_ms(*ms)),
                Some(PortState::Closed) => "closed".into(),
                Some(PortState::Filtered) => "filtered (timeout)".into(),
                Some(PortState::Error(e)) => format!("error: {e}"),
            }
        ),
        Row::Addr { kind, ip } => format!("{kind:<5} {ip}"),
        Row::Timing(ms) => format!("answered in {}", fmt_ms(*ms)),
        Row::Hop(h) => format!(
            "{:>2}  {:<45} {}",
            h.hop.map_or_else(String::new, |n| n.to_string()),
            hop_addr(h),
            hop_rtts(h)
        ),
        Row::Wol(t) => t.clone(),
        Row::Socket(s) => format!(
            "{:<5} {:<32} {:<32} {:<15} {:>7} {}",
            s.protocol,
            s.local,
            s.remote,
            s.state,
            s.pid_text(),
            s.process_text()
        ),
        Row::Tls(r) => {
            let mut out = if r.trusted {
                "Certificate trusted".to_string()
            } else {
                format!(
                    "Certificate not trusted: {}",
                    r.trust_error.as_deref().unwrap_or("unknown reason")
                )
            };
            for (k, v) in tls_lines(r) {
                out.push_str(&format!("\n{k:<12} {v}"));
            }
            out
        }
    }
}

/// Parses the TLS tool's Port field (1 to 65535).
fn tls_port(input: &str) -> Result<u16, String> {
    match input.trim().parse::<u16>() {
        Ok(p @ 1..=65535) => Ok(p),
        _ => Err("Port: enter a number from 1 to 65535 (e.g. 443).".into()),
    }
}

/// The report lines of a TLS inspection (label, value).
fn tls_lines(r: &nt::TlsReport) -> Vec<(&'static str, String)> {
    let when = |ts: Option<i64>| ts.map(myterm_nettools::tls::format_utc).unwrap_or_default();
    let mut lines = vec![
        (
            "Target",
            format!(
                "{}:{}{}",
                r.host,
                r.port,
                r.peer.map(|p| format!(" ({p})")).unwrap_or_default()
            ),
        ),
        (
            "Protocol",
            r.version
                .clone()
                .unwrap_or_else(|| "handshake refused".into()),
        ),
        ("Cipher", r.cipher.clone().unwrap_or_else(|| "n/a".into())),
        ("Subject", r.cert.subject.clone()),
        ("Issuer", r.cert.issuer.clone()),
        ("Valid from", when(r.cert.not_before)),
        ("Valid until", when(r.cert.not_after)),
        (
            "Names",
            if r.cert.sans.is_empty() {
                "(none)".into()
            } else {
                r.cert.sans.join(", ")
            },
        ),
        ("SHA-256", myterm_tlstrust::fingerprint_hex(&r.cert.sha256)),
    ];
    if !r.trusted
        && !r.cert.error.is_empty()
        && r.trust_error.as_deref() != Some(r.cert.error.as_str())
    {
        lines.push(("Detail", r.cert.error.clone()));
    }
    lines
}

impl Render for NettoolsView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let header = div().flex().items_center().gap_3().child(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .child(
                    div()
                        .text_size(px(20.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(c(color::TEXT))
                        .child("Network tools"),
                )
                .child(
                    div()
                        .text_size(px(size::UI_SECONDARY))
                        .text_color(c(color::TEXT_TERTIARY))
                        .child(format!(
                            "Run from {}. Nothing is sent until you press Run.",
                            crate::platform::local_label()
                        )),
                ),
        );
        // DES-007 §5.12: the tool picker is one segmented control.
        let mut segments = div()
            .flex()
            .flex_wrap()
            .p(px(2.0))
            .gap(px(2.0))
            .rounded(px(crate::theme::size::R_LG))
            .bg(c(if crate::theme::theme() == crate::theme::Theme::Light {
                color::HOVER
            } else {
                color::APP
            }));
        for (i, (tool, label, icon_name)) in TOOLS.iter().copied().enumerate() {
            let on = self.tool == tool;
            let busy = self.states[i].run.is_some();
            segments = segments.child(
                crate::workspace::focusable(div().id(("nt-tool", i)))
                    .h(px(28.0))
                    .px_3()
                    .flex()
                    .items_center()
                    .gap_2()
                    .rounded(px(crate::theme::size::R_MD))
                    .cursor_pointer()
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .when(on, |d| {
                        d.bg(c(color::RAISED))
                            .border_1()
                            .border_color(c(color::BORDER))
                            .shadow(crate::theme::elevation(1))
                    })
                    .when(!on, |d| d.hover(|s| s.text_color(c(color::TEXT))))
                    .text_color(c(if on {
                        color::TEXT
                    } else {
                        color::TEXT_SECONDARY
                    }))
                    .on_click(cx.listener(move |this, _, window, cx| this.select(tool, window, cx)))
                    .child(icon(
                        icon_name,
                        14.0,
                        if on {
                            color::ACCENT
                        } else {
                            color::TEXT_TERTIARY
                        },
                    ))
                    .child(label)
                    // A running tool is marked (static dot, no animation).
                    .when(busy, |d| {
                        d.child(div().size(px(6.0)).rounded_full().bg(c(color::ACCENT)))
                    }),
            );
        }
        let page = div()
            .id("nettools")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key))
            .size_full()
            .overflow_y_scroll()
            .bg(c(color::TERMINAL))
            .text_size(px(size::UI_TEXT))
            .text_color(c(color::TEXT))
            .flex()
            .justify_center()
            .items_start() // BUG-098: the page keeps its own height, so it scrolls
            .child(
                div()
                    .w_full()
                    .max_w(px(size::TOOL_PAGE))
                    .px_6()
                    .py_6()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(header)
                    .child(segments)
                    .child(self.form(cx))
                    .child(self.results(cx)),
            );
        // BUG-110: the scroll position and the scrollbar.
        self.scroll.wrap(page)
    }
}

impl Drop for NettoolsView {
    fn drop(&mut self) {
        // Closing the tab stops every run and the socket refresh subscription.
        drop(self.sockets_filter_sub.take());
        for st in &self.states {
            if let Some(r) = &st.run {
                r.stop();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copied_text_is_plain_and_complete() {
        let reply = Row::Reply(nt::Reply {
            seq: 1,
            rtt_ms: 0.5,
            below: true,
            ttl: Some(64),
        });
        assert_eq!(row_text(&reply), "seq 1    ttl 64   <0.50 ms");
        let lost = Row::Lost {
            seq: 2,
            reason: None,
        };
        assert_eq!(row_text(&lost), "seq 2    no reply");
        let port = Row::Port {
            port: 22,
            state: Some(PortState::Closed),
        };
        assert_eq!(row_text(&port), "22/tcp     closed");
        let s = PingSummary {
            sent: 4,
            received: 3,
            min_ms: Some(1.0),
            avg_ms: Some(2.0),
            max_ms: Some(3.0),
        };
        assert_eq!(
            summary_text(&s),
            "4 sent \u{00b7} 3 received \u{00b7} 25% loss \u{00b7} min/avg/max 1.00/2.00/3.00 ms"
        );
        let hop = Hop {
            hop: Some(3),
            host: None,
            ip: None,
            rtts: vec![None, None, None],
            note: None,
        };
        assert!(row_text(&Row::Hop(hop)).contains("* no answer"));
    }

    #[test]
    fn tools_table_matches_the_enum() {
        for (i, (tool, _, _)) in TOOLS.iter().enumerate() {
            assert_eq!(tool.index(), i);
        }
    }

    #[test]
    fn tls_port_rejects_empty_and_out_of_range_values() {
        for bad in ["", "   ", "0", "65536", "abc", "-1", "443 \u{00b7} x"] {
            assert!(tls_port(bad).is_err(), "{bad:?}");
        }
        assert_eq!(tls_port("443").unwrap(), 443);
        assert_eq!(tls_port(" 993 ").unwrap(), 993);
        assert_eq!(tls_port("65535").unwrap(), 65535);
    }

    #[gpui::test]
    fn local_ports_state_filters_listeners_only(cx: &mut gpui::TestAppContext) {
        let (view, cx) = cx.add_window_view(|_, cx| NettoolsView::new(None, cx));
        view.update(cx, |v, cx| {
            v.finish_sockets(
                Ok(nt::Snapshot {
                    rows: vec![
                        SocketRow {
                            protocol: "TCP".into(),
                            local: "127.0.0.1:1234".into(),
                            remote: "0.0.0.0:*".into(),
                            state: "LISTENING".into(),
                            pid: Some(1),
                            process: "mine".into(),
                        },
                        SocketRow {
                            protocol: "TCP".into(),
                            local: "127.0.0.1:53".into(),
                            remote: "10.0.0.2:443".into(),
                            state: "ESTABLISHED".into(),
                            pid: Some(2),
                            process: "peer".into(),
                        },
                        SocketRow {
                            protocol: "UDP".into(),
                            local: "0.0.0.0:5353".into(),
                            remote: "*:*".into(),
                            state: "UNCONN".into(),
                            pid: Some(3),
                            process: "mdns".into(),
                        },
                    ],
                    source: "test".into(),
                    note: None,
                }),
                cx,
            );
            assert_eq!(v.sockets_shown("").len(), 3);
            assert_eq!(v.sockets_shown("443").len(), 1);
            assert_eq!(v.sockets_shown("443")[0].pid, Some(2));
            v.sockets_listening = true;
            let listening = v.sockets_shown("");
            assert_eq!(listening.len(), 2, "{listening:?}");
            assert!(
                listening
                    .iter()
                    .all(|s| s.state == "LISTENING" || s.state == "UNCONN")
            );
            v.sockets_listening = false;
            let text = v.sockets_text(cx);
            assert!(text.contains("MyTerm Local ports"));
            assert!(text.contains("10.0.0.2:443"));
            assert!(text.contains("peer\n"));
        });
    }

    #[test]
    fn an_untrusted_tls_report_shows_the_reason_and_is_not_called_trusted() {
        let cert = myterm_tlstrust::CertInfo {
            subject: "CN=localhost".into(),
            issuer: "CN=localhost".into(),
            sans: vec!["localhost".into()],
            not_before: None,
            not_after: None,
            sha256: [0u8; 32],
            error: "self-signed certificate".into(),
        };
        let untrusted = nt::TlsReport {
            host: "localhost".into(),
            port: 443,
            peer: None,
            version: None,
            cipher: None,
            trusted: false,
            trust_error: Some("self-signed certificate".into()),
            cert: cert.clone(),
        };
        let text = row_text(&Row::Tls(untrusted.clone()));
        assert!(text.starts_with("Certificate not trusted: self-signed certificate"));
        assert!(!text.contains("Certificate trusted"));
        let trusted = nt::TlsReport {
            trusted: true,
            trust_error: None,
            version: Some("TLSv1.3".into()),
            cipher: Some("TLS13_AES_256_GCM_SHA384".into()),
            cert,
            ..untrusted
        };
        let text = row_text(&Row::Tls(trusted));
        assert!(text.starts_with("Certificate trusted"));
        assert!(text.contains("TLSv1.3"));
        assert!(text.contains("TLS13_AES_256_GCM_SHA384"));
    }
}
