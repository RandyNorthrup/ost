//! Teams' "Don't need the floating window?" suggestion (Teams 26304:
//! accessibility-settings utils 540896, the call monitor's title bar in
//! calling-app, the floating UFD 211532).
//!
//! - Each click of the call monitor's (compact view's) own Minimize button
//!   counts, while `enableCallMonitorNotShownOnMinimize` is on (ECS: on),
//!   you're not sharing and the monitor is the lightweight or horizontal
//!   gallery view (OST's compact view always is).
//! - The count is the device's `clientPreferences` (category meeting)
//!   `callMonitorMinimizeClickCount`, kept across calls and restarts.
//!   Nothing resets it.
//! - Once it reaches the threshold (`callMonitorMinimizeSuggestionThreshold`,
//!   4), the suggestion shows (a floating UFD: warning, "Don't need the
//!   floating window?", [Hide window] and a Close X) and the count becomes
//!   threshold + 1, so it never shows again. After that, clicks no longer
//!   count.

/// Teams' default `callMonitorMinimizeSuggestionThreshold`.
pub const DEFAULT_THRESHOLD: u32 = 4;

/// The threshold as ECS sets it (4 by default).
pub fn threshold() -> u32 {
    crate::api::ecs::setting("calling", "callMonitorMinimizeSuggestionThreshold")
        .and_then(|v| v.as_u64())
        .and_then(|v| u32::try_from(v).ok())
        .unwrap_or(DEFAULT_THRESHOLD)
}

/// Whether the suggestion is on (`enableCallMonitorNotShownOnMinimize`,
/// on in Teams' ECS).
pub fn enabled() -> bool {
    crate::api::ecs::setting("calling", "enableCallMonitorNotShownOnMinimize")
        .and_then(|v| v.as_bool())
        .unwrap_or(true)
}

/// Whether a Minimize click counts (Teams' title bar `oi`: the flag on,
/// not sharing, a lightweight or horizontal gallery monitor).
pub fn counts(enabled: bool, sharing: bool, lightweight: bool) -> bool {
    enabled && !sharing && lightweight
}

/// One counted Minimize click (Teams' `callMonitorMinimizeClickCountUpdate`):
/// the count to keep and whether the suggestion shows now; None once the
/// count has reached the threshold (nothing changes then).
pub fn after_click(count: u32, threshold: u32) -> Option<(u32, bool)> {
    if count >= threshold {
        return None;
    }
    let next = count + 1;
    Some((next, next == threshold))
}

/// The count once the suggestion has shown (Teams'
/// `callMonitorMinimizeSuggestionHandled`): past the threshold for good.
pub fn handled(threshold: u32) -> u32 {
    threshold + 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fourth_counted_click_shows_it_once() {
        let t = DEFAULT_THRESHOLD;
        let mut count = 0;
        let mut shown = Vec::new();
        for _ in 0..3 {
            let (c, show) = after_click(count, t).unwrap();
            count = c;
            shown.push(show);
        }
        assert_eq!((count, shown), (3, vec![false, false, false]));
        assert_eq!(after_click(count, t), Some((4, true)));
        // Shown: marked handled, and never again.
        count = handled(t);
        assert_eq!(count, 5);
        assert_eq!(after_click(count, t), None);
    }

    #[test]
    fn a_count_left_at_the_threshold_stays() {
        assert_eq!(after_click(4, 4), None);
        assert_eq!(after_click(0, 1), Some((1, true)));
    }

    #[test]
    fn only_lightweight_clicks_without_sharing_count() {
        assert!(counts(true, false, true));
        assert!(!counts(false, false, true));
        assert!(!counts(true, true, true));
        assert!(!counts(true, false, false));
    }
}
