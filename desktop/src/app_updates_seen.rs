// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Which installed-app updates have already been seen by opening Manage
//! your apps (Teams' `appsBadgeRead`; TASK-0722).
//!
//! Kept per profile in `$XDG_STATE_HOME/ost/app-updates-seen[-<profile>].json`
//! (owner-only via `private_fs::write_private`), tagged with the account's
//! MRI so one account's mark never applies to another's. Listed in
//! `PROFILE_STATE_STEMS` so sign-out and another account signing into the
//! same profile remove the file.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::path::Path;
use std::sync::{Mutex, OnceLock};
use teams_cli::api::manage_apps::AppUpdate;

/// Profile state stem (`app-updates-seen[-<profile>].json`).
pub(crate) const STEM: &str = "app-updates-seen";

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Saved {
    account: String,
    #[serde(default)]
    seen: Vec<AppUpdate>,
}

fn lock() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
    LOCK.get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

fn normalize_account(account: &str) -> String {
    account.trim().to_ascii_lowercase()
}

/// Canonical, sorted, deduplicated list of updates (empty id/version dropped).
pub(crate) fn normalize(updates: &[AppUpdate]) -> Vec<AppUpdate> {
    let mut set = BTreeSet::new();
    for u in updates {
        let id = u.id.trim().to_ascii_lowercase();
        let version = u.version.trim().to_string();
        if !id.is_empty() && !version.is_empty() {
            set.insert(AppUpdate { id, version });
        }
    }
    set.into_iter().collect()
}

fn read_raw(path: &Path) -> Option<Saved> {
    let bytes = std::fs::read(path).ok()?;
    serde_json::from_slice(&bytes).ok()
}

/// Persist `seen` at `path` for `account`. Refuses to write without a known
/// account; removes the file when `seen` is empty so no stale account data
/// stays on disk.
pub(crate) fn save_at(path: &Path, account: &str, seen: &[AppUpdate]) -> bool {
    let me = normalize_account(account);
    if me.is_empty() {
        return false;
    }
    let clean = normalize(seen);
    if clean.is_empty() {
        match std::fs::remove_file(path) {
            Ok(()) => return true,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return true,
            Err(e) => {
                tracing::warn!("app updates seen file not removed: {e}");
                return false;
            }
        }
    }
    let payload = Saved {
        account: me,
        seen: clean,
    };
    let Ok(bytes) = serde_json::to_vec(&payload) else {
        return false;
    };
    if let Err(e) = teams_cli::private_fs::write_private(path, &bytes) {
        tracing::warn!("app updates seen not saved: {e}");
        return false;
    }
    true
}

/// On a successful read of `current` available updates for `account`, return
/// this account's seen updates still present in `current`, pruning removed or
/// updated apps from disk. Never touches a file belonging to another account.
pub(crate) fn reconcile_at(path: &Path, account: &str, current: &[AppUpdate]) -> Vec<AppUpdate> {
    let me = normalize_account(account);
    if me.is_empty() {
        return Vec::new();
    }
    let Some(saved) = read_raw(path) else {
        return Vec::new();
    };
    if normalize_account(&saved.account) != me {
        return Vec::new();
    }
    let old = normalize(&saved.seen);
    let current_set: BTreeSet<AppUpdate> = normalize(current).into_iter().collect();
    let pruned: Vec<AppUpdate> = old
        .iter()
        .filter(|u| current_set.contains(*u))
        .cloned()
        .collect();
    if pruned != old {
        let _ = save_at(path, &me, &pruned);
    }
    pruned
}

/// Gate for QML's `"appUpdatesSeen"` save: writes only while signed in and
/// when the request's account matches the currently signed-in account.
pub(crate) fn save_for_checked(
    signed_in: bool,
    current_account: &str,
    req_account: &str,
    path: Option<&Path>,
    updates: &[AppUpdate],
) -> bool {
    let me = normalize_account(current_account);
    let req = normalize_account(req_account);
    if !signed_in || me.is_empty() || req.is_empty() || req != me {
        return false;
    }
    let Some(path) = path else {
        return false;
    };
    let _g = lock();
    save_at(path, &me, updates)
}

/// Reconcile this profile's seen file on a successful `"appUpdates"` read.
pub(crate) fn reconcile_for(
    path: Option<&Path>,
    account: &str,
    current: &[AppUpdate],
) -> Vec<AppUpdate> {
    let Some(path) = path else {
        return Vec::new();
    };
    let _g = lock();
    reconcile_at(path, account, current)
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    fn load_at(path: &Path, account: &str) -> Vec<AppUpdate> {
        let me = normalize_account(account);
        if me.is_empty() {
            return Vec::new();
        }
        let Some(saved) = read_raw(path) else {
            return Vec::new();
        };
        if normalize_account(&saved.account) != me {
            return Vec::new();
        }
        normalize(&saved.seen)
    }

    fn unseen_updates(current: &[AppUpdate], seen: &[AppUpdate]) -> Vec<AppUpdate> {
        let seen_set: BTreeSet<AppUpdate> = normalize(seen).into_iter().collect();
        normalize(current)
            .into_iter()
            .filter(|u| !seen_set.contains(u))
            .collect()
    }

    fn upd(id: &str, version: &str) -> AppUpdate {
        AppUpdate {
            id: id.into(),
            version: version.into(),
        }
    }

    fn temp_file(tag: &str) -> (std::path::PathBuf, std::path::PathBuf) {
        let dir =
            std::env::temp_dir().join(format!("ost-n0722-seen-{tag}-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("app-updates-seen.json");
        (dir, file)
    }

    #[test]
    fn one_accounts_mark_never_applies_to_another() {
        let (dir, file) = temp_file("accounts");
        assert!(save_at(&file, "8:orgid:Alice", &[upd("App-1", "2.0")]));
        assert_eq!(load_at(&file, "8:orgid:alice"), vec![upd("app-1", "2.0")]);
        // Another account sees none of Alice's mark, and reconcile leaves Alice's file alone.
        assert!(load_at(&file, "8:orgid:bob").is_empty());
        assert!(reconcile_at(&file, "8:orgid:bob", &[upd("app-1", "2.0")]).is_empty());
        assert_eq!(load_at(&file, "8:orgid:alice"), vec![upd("app-1", "2.0")]);
        // Empty account neither loads nor saves.
        assert!(load_at(&file, "").is_empty());
        assert!(!save_at(&file, "", &[upd("app-1", "2.0")]));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn new_update_and_removed_or_updated_app_behave_cleanly() {
        let (dir, file) = temp_file("lifecycle");
        let a2 = upd("app-a", "2.0");
        let a21 = upd("app-a", "2.1");
        let b3 = upd("app-b", "3.0");

        // User opens Manage your apps while A@2.0 is available.
        assert!(save_at(&file, "8:orgid:me", std::slice::from_ref(&a2)));
        let seen = reconcile_at(&file, "8:orgid:me", std::slice::from_ref(&a2));
        assert!(unseen_updates(std::slice::from_ref(&a2), &seen).is_empty());

        // B@3.0 arrives later while A@2.0 is still pending -> badge only for B@3.0.
        let both = vec![a2.clone(), b3.clone()];
        let seen = reconcile_at(&file, "8:orgid:me", &both);
        assert_eq!(seen, vec![a2.clone()]);
        assert_eq!(unseen_updates(&both, &seen), vec![b3.clone()]);

        // A is updated/removed meanwhile AND B@3.0 is available -> A pruned, B unseen, file removed.
        let seen = reconcile_at(&file, "8:orgid:me", std::slice::from_ref(&b3));
        assert!(seen.is_empty());
        assert!(!file.exists(), "empty seen removes the file from disk");
        assert_eq!(
            unseen_updates(std::slice::from_ref(&b3), &seen),
            vec![b3.clone()]
        );

        // Same app publishes a newer version (A@2.0 seen, now A@2.1) -> badge returns for A@2.1.
        assert!(save_at(&file, "8:orgid:me", std::slice::from_ref(&a2)));
        let seen = reconcile_at(&file, "8:orgid:me", std::slice::from_ref(&a21));
        assert!(seen.is_empty());
        assert_eq!(unseen_updates(std::slice::from_ref(&a21), &seen), vec![a21]);

        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn save_gate_refuses_signed_out_and_mismatched_account() {
        let (dir, file) = temp_file("gate");
        let a2 = [upd("app-a", "2.0")];
        assert!(!save_for_checked(
            false,
            "8:orgid:alice",
            "8:orgid:alice",
            Some(&file),
            &a2
        ));
        assert!(!save_for_checked(
            true,
            "8:orgid:bob",
            "8:orgid:alice",
            Some(&file),
            &a2
        ));
        assert!(!save_for_checked(true, "8:orgid:bob", "", Some(&file), &a2));
        assert!(!file.exists());
        assert!(save_for_checked(
            true,
            "8:orgid:Bob",
            "8:orgid:bob",
            Some(&file),
            &a2
        ));
        assert_eq!(load_at(&file, "8:orgid:bob"), vec![upd("app-a", "2.0")]);

        // Corrupt JSON yields empty without panicking.
        std::fs::write(&file, b"{not json").unwrap();
        assert!(load_at(&file, "8:orgid:bob").is_empty());
        assert!(reconcile_at(&file, "8:orgid:bob", &a2).is_empty());

        std::fs::remove_dir_all(&dir).unwrap();
    }
}
