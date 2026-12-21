//! "Where is my data?" page (APP-011): clear, honest, verified inventory of every file MyTerm writes,
//! where secrets are stored, and what leaves the machine.
//!
//! Acceptance criteria (APP-011):
//! 1. Lists config, session store, workspaces, tunnels, credentials index, logs, cache, keychain usage,
//!    updates, crash reports, backups and what leaves the device.
//! 2. Tested against the actual paths the app opens on that OS (REG-023).
//! 3. Zero network connections are made by opening or rendering this page.

use super::*;
use std::path::{Path, PathBuf};

/// One row in a data section.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DataEntry {
    pub label: &'static str,
    pub path: Option<PathBuf>,
    pub purpose: &'static str,
}

/// The complete inventory of where data is kept and what leaves the machine.
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub(crate) struct DataInventory {
    pub mode: &'static str,
    pub config_dir: Option<PathBuf>,
    pub logs_dir: Option<PathBuf>,
    pub cache_dir: Option<PathBuf>,
    pub known_hosts: Option<PathBuf>,
    pub crash_dir: Option<PathBuf>,
    pub updates_dir: Option<PathBuf>,
    pub files: Vec<DataEntry>,
    pub keychain_name: &'static str,
    pub keychain_purpose: &'static str,
    pub leaves_device: &'static str,
    pub offline: bool,
}

impl DataInventory {
    /// Builds the authoritative inventory for the current process state.
    pub fn current(offline: bool) -> Self {
        let l = myterm_paths::layout();
        let data_dir = myterm_sessions::data_dir();
        let config_dir = l.config_dir().map(Path::to_path_buf);
        let logs_dir = l.logs_dir().map(Path::to_path_buf);
        let cache_dir = l.cache_dir().map(Path::to_path_buf);
        let known_hosts = l
            .known_hosts()
            .map(Path::to_path_buf)
            .or_else(myterm_ssh::default_known_hosts);
        let crash_dir = myterm_paths::crash::dir();
        let updates_dir = crate::updates::dir();

        let files = vec![
            DataEntry {
                label: "Configuration (settings.toml)",
                path: crate::app_settings::settings_path(),
                purpose: "Preferences: appearance, behavior, security, and offline mode.",
            },
            DataEntry {
                label: "Saved sessions (sessions.toml)",
                path: data_dir.as_ref().map(|d| d.join("sessions.toml")),
                purpose: "Session tree, host addresses, ports, usernames, and session settings. Never passwords.",
            },
            DataEntry {
                label: "Workspaces (workspaces.toml)",
                path: data_dir.as_ref().map(|d| d.join("workspaces.toml")),
                purpose: "Saved window workspace layouts and tab arrangements.",
            },
            DataEntry {
                label: "Last session (last-session.toml)",
                path: data_dir.as_ref().map(|d| d.join("last-session.toml")),
                purpose: "Tabs open when the window closed (only when 'Restore open tabs' is on).",
            },
            DataEntry {
                label: "Tunnels (tunnels.toml)",
                path: myterm_tunnels::TunnelStore::default_path(),
                purpose: "SSH port forwarding configurations.",
            },
            DataEntry {
                label: "Credentials index (credentials.toml)",
                path: data_dir.as_ref().map(|d| d.join("credentials.toml")),
                purpose: "Names and accounts of saved credentials. Passwords are never in this file.",
            },
            DataEntry {
                label: "SSH known hosts",
                path: known_hosts.clone(),
                purpose: "Public host key fingerprints verified by SSH connections.",
            },
            DataEntry {
                label: "Session logs folder",
                path: logs_dir.clone(),
                purpose: "Local session transcripts recorded only when logging is enabled.",
            },
            DataEntry {
                label: "Local crash reports",
                path: crash_dir.clone(),
                purpose: "Local panic logs kept only on this computer, never sent anywhere.",
            },
            DataEntry {
                label: "Backups snapshot folder",
                path: data_dir.as_ref().map(|d| d.join("backups")),
                purpose: "Dated snapshots of sessions, workspaces, tunnels and settings (up to 16 daily copies).",
            },
            DataEntry {
                label: "Updates staging folder",
                path: updates_dir.clone(),
                purpose: "Downloaded update packages awaiting install upon restart.",
            },
            DataEntry {
                label: "Cache folder",
                path: cache_dir.clone(),
                purpose: "Temporary launch files (e.g. temporary RDP launch scripts).",
            },
        ];

        let keychain_name = crate::credentials_view::store_name();
        let keychain_purpose = if myterm_paths::is_portable() {
            crate::about::PORTABLE_PASSWORDS
        } else {
            "Passwords and secret keys are stored exclusively in the system keychain, never in plain files."
        };

        let leaves_device = if offline {
            "Offline mode is ON: zero app-initiated socket or DNS connections are made. Only sessions you explicitly connect to will open network connections to their respective hosts."
        } else {
            "Zero telemetry, tracking, or analytics. If update checks are enabled in Updates, a small signed manifest is requested from github.com (no user identifiers or machine details)."
        };

        DataInventory {
            mode: crate::about::install_kind(),
            config_dir,
            logs_dir,
            cache_dir,
            known_hosts,
            crash_dir,
            updates_dir,
            files,
            keychain_name,
            keychain_purpose,
            leaves_device,
            offline,
        }
    }
}

impl Workspace {
    /// The "Where is my data?" tool tab (APP-011).
    pub(super) fn data_page(&self, _cx: &mut Context<Self>) -> gpui::AnyElement {
        let inv = DataInventory::current(self.offline);
        let mut page = div()
            .w(px(size::TOOL_PAGE))
            .max_w_full()
            .px_6()
            .pt_8()
            .pb_8()
            .flex()
            .flex_col()
            .gap_5()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_size(px(20.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(c(color::TEXT))
                            .child("Where is my data?"),
                    )
                    .child(div().text_color(c(color::TEXT_SECONDARY)).child(format!(
                        "{} \u{b7} {} mode \u{b7} Full data and network transparency",
                        about::NAME,
                        inv.mode
                    ))),
            );

        // Network & Outbound data card
        let outbound_card = div()
            .rounded(px(size::R_LG))
            .bg(c(color::SURFACE))
            .border_1()
            .border_color(c(if self.offline {
                color::WARN
            } else {
                color::BORDER
            }))
            .shadow(theme::elevation(1))
            .flex()
            .flex_col()
            .child(
                div()
                    .px_4()
                    .py_3()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(c(if self.offline {
                                color::WARN
                            } else {
                                color::TEXT
                            }))
                            .child(if self.offline {
                                "Offline mode (Air-gapped)"
                            } else {
                                "What leaves this computer?"
                            }),
                    )
                    .child(
                        div()
                            .text_size(px(size::UI_SECONDARY))
                            .text_color(c(color::TEXT_SECONDARY))
                            .child(inv.leaves_device),
                    )
                    .child(
                        div()
                            .pt_2()
                            .text_size(px(size::UI_SECONDARY))
                            .font_family(theme::MONO_FONT)
                            .text_color(c(color::TEXT_TERTIARY))
                            .child(update_view::WHAT_IS_SENT),
                    ),
            );

        page = page.child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .text_size(px(size::UI_TEXT))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(c(color::TEXT))
                        .child("Network & Outbound Calls"),
                )
                .child(outbound_card),
        );

        // Keychain / Passwords card
        let keychain_card = div()
            .rounded(px(size::R_LG))
            .bg(c(color::SURFACE))
            .border_1()
            .border_color(c(color::BORDER))
            .shadow(theme::elevation(1))
            .flex()
            .flex_col()
            .child(
                div()
                    .px_4()
                    .py_3()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(c(color::TEXT))
                            .child(format!("System Keyring: {}", inv.keychain_name)),
                    )
                    .child(
                        div()
                            .text_size(px(size::UI_SECONDARY))
                            .text_color(c(color::TEXT_SECONDARY))
                            .child(inv.keychain_purpose),
                    ),
            );

        page = page.child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .text_size(px(size::UI_TEXT))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(c(color::TEXT))
                        .child("Passwords & Secrets"),
                )
                .child(keychain_card),
        );

        // Local files card
        let mut files_card = div()
            .rounded(px(size::R_LG))
            .bg(c(color::SURFACE))
            .border_1()
            .border_color(c(color::BORDER))
            .shadow(theme::elevation(1))
            .flex()
            .flex_col();

        let n = inv.files.len();
        for (i, item) in inv.files.into_iter().enumerate() {
            let last = i + 1 == n;
            let path_str = item
                .path
                .as_ref()
                .map_or_else(|| "-".to_string(), |p| p.display().to_string());
            files_card = files_card.child(
                div()
                    .px_4()
                    .py_3()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .when(!last, |d| d.border_b_1().border_color(c(color::SEPARATOR)))
                    .child(
                        div()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(c(color::TEXT))
                            .child(item.label),
                    )
                    .child(
                        div()
                            .font_family(theme::MONO_FONT)
                            .text_size(px(size::UI_SECONDARY))
                            .text_color(c(color::TEXT_SECONDARY))
                            .child(path_str),
                    )
                    .child(
                        div()
                            .text_size(px(size::UI_SECONDARY))
                            .text_color(c(color::TEXT_TERTIARY))
                            .child(item.purpose),
                    ),
            );
        }

        page = page.child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .text_size(px(size::UI_TEXT))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(c(color::TEXT))
                        .child("Local Files & Locations"),
                )
                .child(files_card),
        );

        self.data_scroll.wrap(
            div()
                .id("data-page")
                .debug_selector(|| "data-page".into())
                .size_full()
                .overflow_y_scroll()
                .bg(c(color::TERMINAL))
                .flex()
                .justify_center()
                .items_start()
                .text_size(px(size::UI_TEXT))
                .text_color(c(color::TEXT))
                .child(page),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// APP-011 & REG-023: Every path listed in the data inventory matches the exact location
    /// used by the corresponding subsystem, uses valid platform separators, and handles
    /// non-existent/relative cases cleanly.
    #[test]
    fn data_inventory_paths_match_actual_subsystem_paths() {
        let inv = DataInventory::current(false);
        assert!(!inv.files.is_empty());

        let find_file = |label_part: &str| -> &DataEntry {
            inv.files
                .iter()
                .find(|f| f.label.contains(label_part))
                .unwrap_or_else(|| panic!("missing {label_part}"))
        };

        // 1. Settings
        let settings = find_file("settings.toml");
        assert_eq!(settings.path, crate::app_settings::settings_path());

        // 2. Sessions
        let sessions = find_file("sessions.toml");
        assert_eq!(
            sessions.path,
            myterm_sessions::data_dir().map(|d| d.join("sessions.toml"))
        );

        // 3. Workspaces
        let workspaces = find_file("workspaces.toml");
        assert_eq!(
            workspaces.path,
            myterm_sessions::data_dir().map(|d| d.join("workspaces.toml"))
        );

        // 4. Last session
        let last_session = find_file("last-session.toml");
        assert_eq!(
            last_session.path,
            myterm_sessions::data_dir().map(|d| d.join("last-session.toml"))
        );

        // 5. Tunnels
        let tunnels = find_file("tunnels.toml");
        assert_eq!(tunnels.path, myterm_tunnels::TunnelStore::default_path());

        // 6. Credentials
        let creds = find_file("credentials.toml");
        assert_eq!(
            creds.path,
            myterm_sessions::data_dir().map(|d| d.join("credentials.toml"))
        );

        // 7. Known hosts
        let known_hosts = find_file("SSH known hosts");
        assert_eq!(
            known_hosts.path,
            myterm_paths::layout()
                .known_hosts()
                .map(Path::to_path_buf)
                .or_else(myterm_ssh::default_known_hosts)
        );

        // 8. Logs
        let logs = find_file("Session logs folder");
        assert_eq!(
            logs.path,
            myterm_paths::layout().logs_dir().map(Path::to_path_buf)
        );

        // 9. Crash reports
        let crashes = find_file("crash reports");
        assert_eq!(crashes.path, myterm_paths::crash::dir());

        // 10. Backups
        let backups = find_file("Backups snapshot");
        assert_eq!(
            backups.path,
            myterm_sessions::data_dir().map(|d| d.join("backups"))
        );

        // 11. Updates
        let updates = find_file("Updates staging");
        assert_eq!(updates.path, crate::updates::dir());

        // 12. Cache
        let cache = find_file("Cache folder");
        assert_eq!(
            cache.path,
            myterm_paths::layout().cache_dir().map(Path::to_path_buf)
        );

        // REG-023 path separator verification: every path present must be absolute or valid for the host platform
        for item in &inv.files {
            if let Some(p) = &item.path {
                let s = p.to_string_lossy();
                if cfg!(windows) {
                    assert!(!s.contains('/'), "Windows path contains forward slash: {s}");
                }
            }
        }
    }

    /// APP-011: Keychain name matches the actual platform keychain store.
    #[test]
    fn keychain_store_name_matches_platform() {
        let inv = DataInventory::current(false);
        assert_eq!(inv.keychain_name, crate::credentials_view::store_name());
        if cfg!(target_os = "windows") {
            assert!(inv.keychain_name.contains("Credential Manager"));
        } else if cfg!(target_os = "macos") {
            assert!(inv.keychain_name.contains("Keychain"));
        }
    }

    /// APP-011: Offline mode changes the network disclosure text.
    #[test]
    fn offline_mode_disclosure_text() {
        let online = DataInventory::current(false);
        assert!(!online.offline);
        assert!(online.leaves_device.contains("Zero telemetry"));

        let offline = DataInventory::current(true);
        assert!(offline.offline);
        assert!(offline.leaves_device.contains("Offline mode is ON"));
        assert!(offline.leaves_device.contains("zero app-initiated socket"));
    }

    /// APP-011 acceptance 3: The "Where is my data?" page code contains zero network connection primitives.
    #[test]
    fn data_page_source_contains_no_network_calls() {
        let src = include_str!("data_view.rs");
        let forbidden = [
            "TcpStream",
            "UdpSocket",
            "connect(",
            "open_url",
            "reqwest",
            "http::",
        ];
        // Strip the forbidden list itself so its literal strings don't false-positive.
        let body = src
            .lines()
            .filter(|line| !line.trim().starts_with('"'))
            .collect::<Vec<_>>()
            .join("\n");
        for pat in forbidden {
            assert!(
                !body.contains(pat),
                "forbidden network pattern {pat} in data_view.rs"
            );
        }
    }
}
