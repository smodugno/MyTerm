//! UI motion policy (UI_SPEC §3.10, APP-002 acceptance 5).
//!
//! Every UI transition is capped at [`TRANSITION_MS`] (120 ms) and is 0 ms when the OS asks for reduced motion
//! or the high-contrast theme is active. This GPUI build has no animation API, so the app currently has no
//! animated transitions at all; the module is the single source of truth for the durations the animation test
//! hook reads and the place a real fade/slide is added later.

use crate::theme;
use std::time::Duration;

/// UI_SPEC §3.10: overlay fades and slides are at most 120 ms.
pub(crate) const TRANSITION_MS: u64 = 120;

/// The transitions the spec covers: toast fade, overlay slide, tab reorder while dragging and drag feedback.
pub(crate) const TRANSITION_COUNT: usize = 4;

/// 0 ms with reduced motion or high contrast, else [`TRANSITION_MS`].
pub(crate) fn duration(theme: theme::Theme, os_reduced_motion: bool) -> Duration {
    if os_reduced_motion || theme == theme::Theme::HighContrast {
        Duration::ZERO
    } else {
        Duration::from_millis(TRANSITION_MS)
    }
}

/// The animation test hook: every UI transition for the current theme and OS signal.
pub(crate) fn durations(
    theme: theme::Theme,
    os_reduced_motion: bool,
) -> [Duration; TRANSITION_COUNT] {
    let d = duration(theme, os_reduced_motion);
    [d; TRANSITION_COUNT]
}

/// The OS signal. Windows has no per-app reduce-motion switch (its global "animation effects" toggle is not
/// exposed by this build), and macOS/Linux are not wired either; `true` simulates the OS signal for the hook.
pub(crate) fn os_reduced_motion() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_transition_is_120_ms_without_reduced_motion() {
        for theme in [theme::Theme::Dark, theme::Theme::Light] {
            assert_eq!(duration(theme, false), Duration::from_millis(TRANSITION_MS));
            assert!(
                durations(theme, false)
                    .iter()
                    .all(|d| *d == Duration::from_millis(TRANSITION_MS))
            );
        }
    }

    #[test]
    fn reduced_motion_or_hc_makes_every_transition_zero() {
        let hc = theme::Theme::HighContrast;
        for theme in [theme::Theme::Dark, theme::Theme::Light, hc] {
            for os in [false, true] {
                let got = durations(theme, os);
                assert_eq!(got, [duration(theme, os); TRANSITION_COUNT]);
                if theme == hc || os {
                    assert!(
                        got.iter().all(|d| *d == Duration::ZERO),
                        "{theme:?} os_reduced={os}: {got:?}"
                    );
                } else {
                    assert!(
                        got.iter()
                            .all(|d| *d == Duration::from_millis(TRANSITION_MS))
                    );
                }
                assert!(
                    got.iter()
                        .all(|d| *d <= Duration::from_millis(TRANSITION_MS))
                );
            }
        }
    }
}
