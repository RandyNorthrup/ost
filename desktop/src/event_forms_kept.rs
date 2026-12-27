// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The webinar and town hall forms with something unsaved that a refused
//! sign-in closed (TASK-1245): kept beside the account's drafts
//! (`event-forms.json`, a state file of the profile's, owner-only), as OST
//! may restart into the sign-in page (TASK-1188), and given back once to the
//! same account's next sign-in. The file names its account; a sign-out and
//! another account's sign-in remove it with the other state files
//! (`teams_cli::profile_state`).

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

pub(crate) const STEM: teams_cli::profile_state::File = teams_cli::profile_state::File::EventForms;

/// The file: whose forms, and each by its template key ("webinar",
/// "townhall") as EventsView wrote it.
#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
struct Kept {
    me: String,
    forms: BTreeMap<String, String>,
}

fn read(path: &Path) -> Option<Kept> {
    serde_json::from_slice(&std::fs::read(path).ok()?).ok()
}

fn account(me: &str) -> String {
    me.trim().to_ascii_lowercase()
}

/// Keep `form` for `me`, beside the forms of `me` kept already; another
/// account's go.
pub(crate) fn keep(path: &Path, me: &str, key: &str, form: &str) -> anyhow::Result<()> {
    let me = account(me);
    anyhow::ensure!(!me.is_empty(), "whose form it is isn't known");
    let mut kept = read(path).filter(|k| k.me == me).unwrap_or_default();
    kept.me = me;
    kept.forms.insert(key.to_string(), form.to_string());
    if let Some(dir) = path.parent() {
        teams_cli::private_fs::create_private_dir(dir)?;
    }
    teams_cli::private_fs::write_private(path, serde_json::to_string(&kept)?.as_bytes())?;
    Ok(())
}

/// The forms kept for `me`, gone from the file with that. Another account's
/// are given to nobody and go too; while the account isn't known they stay.
pub(crate) fn take(path: &Path, me: Option<&str>) -> BTreeMap<String, String> {
    let Some(me) = me.map(account).filter(|m| !m.is_empty()) else {
        return BTreeMap::new();
    };
    let kept = read(path);
    match std::fs::remove_file(path) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
            tracing::warn!("the kept event forms weren't removed: {e}");
        }
        _ => {}
    }
    kept.filter(|k| k.me == me)
        .map(|k| k.forms)
        .unwrap_or_default()
}

/// A form couldn't be kept: the sign-in page says so.
static LOST: AtomicBool = AtomicBool::new(false);

pub(crate) fn lost() {
    LOST.store(true, Ordering::SeqCst);
}

/// Whether one was lost since this was last asked.
pub(crate) fn take_lost() -> bool {
    LOST.swap(false, Ordering::SeqCst)
}

#[cfg(test)]
#[path = "event_forms_kept_tests.rs"]
mod tests;
