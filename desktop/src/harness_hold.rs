// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A chat-service hold made on purpose for a live check (TASK-1178;
//! test-harness builds only: a release build doesn't have this module and
//! never reads the variable). `OST_HARNESS_HOLD="edit:20,cancel:120"` notes
//! a hold of that many seconds in OST's own chat gate right before the
//! first scheduled-message edit or cancel of this run, as a 429 with that
//! Retry-After would (clipped to the gate's longest hold). Nothing is sent
//! to Microsoft to make it: the gate is local. Each fires once.

use std::sync::Mutex;
use std::time::Duration;

/// The seconds `spec` names for `what` ("edit", "cancel"), if any.
pub(crate) fn seconds(spec: &str, what: &str) -> Option<u64> {
    spec.split(',').find_map(|part| {
        let (name, secs) = part.trim().split_once(':')?;
        (name.trim() == what)
            .then(|| secs.trim().parse::<u64>().ok())
            .flatten()
    })
}

/// Note the hold `OST_HARNESS_HOLD` names for `what` on `url`'s chat
/// service, once a run.
#[cfg_attr(not(feature = "test-harness"), allow(dead_code))]
pub(crate) fn before(what: &str, url: &str) {
    static FIRED: Mutex<Vec<String>> = Mutex::new(Vec::new());
    let Some(secs) = std::env::var("OST_HARNESS_HOLD")
        .ok()
        .and_then(|spec| seconds(&spec, what))
    else {
        return;
    };
    {
        let mut fired = FIRED.lock().unwrap_or_else(|e| e.into_inner());
        if fired.iter().any(|f| f == what) {
            return;
        }
        fired.push(what.to_string());
    }
    let max = teams_cli::api::client::chat_gate::MAX_HOLD;
    let hold = Duration::from_secs(secs).min(max);
    teams_cli::api::client::chat_gate::note(url, 429, Some(hold));
    tracing::info!(what, "harness: hold noted for {} s", hold.as_secs());
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    #[test]
    fn the_variable_names_each_hold() {
        let spec = "edit:20, cancel:120";
        assert_eq!(seconds(spec, "edit"), Some(20));
        assert_eq!(seconds(spec, "cancel"), Some(120));
        assert_eq!(seconds(spec, "send"), None);
        assert_eq!(seconds("cancel:x", "cancel"), None);
        assert_eq!(seconds("", "cancel"), None);
    }

    // A release build doesn't have the hold at all: the module and every
    // call are behind the test-harness feature, and nothing else reads the
    // variable (TASK-1178).
    #[test]
    fn only_a_harness_build_has_the_hold() {
        let main = include_str!("main.rs");
        assert!(main.contains("#[cfg(any(test, feature = \"test-harness\"))]\nmod harness_hold;"));
        let chat = include_str!("backend_chat.rs");
        let calls: Vec<_> = chat.match_indices("crate::harness_hold::").collect();
        assert_eq!(calls.len(), 2);
        for (at, _) in calls {
            let before = &chat[..at];
            let line = before.rfind("#[cfg(").map(|c| &before[c..]).unwrap_or("");
            assert!(
                line.starts_with("#[cfg(feature = \"test-harness\")]")
                    && line.matches('\n').count() <= 2,
                "{line}"
            );
        }
        for (name, src) in [("main.rs", main), ("backend_chat.rs", chat)] {
            assert!(!src.contains("OST_HARNESS_HOLD"), "{name}");
        }
    }
}
