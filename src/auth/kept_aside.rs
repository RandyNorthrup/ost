// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! What the desktop keeps of an account for its next start (the chat list,
//! `chat-list.json`, its older slices as the service gave them,
//! `chat-older.json`, TASK-0908, and group chats' names, `chat-names.json`) when the
//! sign-in ends because its refresh token was refused (TASK-0886).
//!
//! An explicit sign-out deletes them at once. An involuntary end moves them
//! aside, tagged with the account's MRI and the time: Teams keeps its local
//! store across token renewals, and OST's desktop renews the same account's
//! sign-in silently right after (TASK-0849's 2026-12-18 re-measure read the
//! whole list and 18 group chats' threads again when they were deleted).
//! They come back only if the same MRI signs back in within [`ASIDE_FOR`];
//! any other account's sign-in deletes them before anything is loaded, and
//! so does [`ASIDE_FOR`] passing, checked at the next start too.

use std::path::{Path, PathBuf};

/// How long the files wait for the same account.
pub const ASIDE_FOR: std::time::Duration = std::time::Duration::from_secs(15 * 60);

/// The kept files, by name, in the profile's config folder.
const FILES: [&str; 3] = ["chat-names.json", "chat-list.json", "chat-older.json"];
/// The tag saying whose they are and since when.
const TAG: &str = "kept-aside.json";

/// Something else kept of the account for its next start (the desktop's
/// kept timelines, TASK-0917), that follows these files' rules: set aside
/// with them when the refresh token is refused, back with them for the
/// same account's sign-in within [`ASIDE_FOR`], and deleted with them
/// otherwise (another account, the deadline, an explicit sign-out).
pub trait Keeper: Sync {
    /// Move what is kept aside (anything aside before is gone).
    fn set_aside(&self);
    /// The same sign-in's end again ([`set_aside_again`]): what is aside
    /// stays, and what was kept since joins it, replacing older copies.
    fn set_aside_again(&self);
    /// Bring what is aside back.
    fn restore(&self);
    /// Delete what is aside.
    fn wipe_aside(&self);
    /// Delete what is kept.
    fn wipe(&self);
}

fn keepers() -> &'static std::sync::Mutex<Vec<&'static dyn Keeper>> {
    static K: std::sync::OnceLock<std::sync::Mutex<Vec<&'static dyn Keeper>>> =
        std::sync::OnceLock::new();
    K.get_or_init(Default::default)
}

/// `k` follows the kept files' rules from now on. Something of it still
/// aside with no tag beside it (the tag went while `k` wasn't following: a
/// deadline or `teams-cli logout` in another process) is nobody's: deleted.
pub fn also_keep(k: &'static dyn Keeper) {
    keepers().lock().unwrap_or_else(|e| e.into_inner()).push(k);
    if let Some(dir) = dir()
        && read_tag(&dir).is_none()
    {
        k.wipe_aside();
    }
}

fn each_keeper(f: impl Fn(&dyn Keeper)) {
    let ks = keepers().lock().unwrap_or_else(|e| e.into_inner()).clone();
    for k in ks {
        f(k);
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Tag {
    /// The account's MRI, lowercase.
    mri: String,
    /// When they were set aside (seconds since the epoch).
    at: u64,
}

fn aside_path(dir: &Path, name: &str) -> PathBuf {
    dir.join(format!("{name}.aside"))
}

fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or_default()
}

/// The profile's config folder (none in unit tests: they name their own
/// folders, never the profile's).
fn dir() -> Option<PathBuf> {
    if cfg!(test) {
        None
    } else {
        crate::config::Config::config_dir().ok()
    }
}

/// The kept files moved aside for `mri` (the sign-in ended involuntarily).
/// Without an MRI there is nobody to give them back to: deleted.
pub fn set_aside(mri: Option<&str>) {
    if let Some(dir) = dir() {
        set_aside_in(&dir, mri, now_secs());
        // (Deleted at the deadline even when no sign-in comes: Codex on
        // #745.)
        if read_tag(&dir).is_some() {
            expire_later(dir, ASIDE_FOR);
        }
    }
}

/// The same sign-in's end again (a refused sign-in dropped before its
/// restart, `drop_refused_sign_in`): what an earlier end set aside stays,
/// never replaced by nothing. The kept files written since are this
/// account's and newer: they replace their aside copies. With nothing set
/// aside yet, as [`set_aside`].
pub fn set_aside_again(mri: Option<&str>) {
    if let Some(dir) = dir() {
        set_aside_again_in(&dir, mri, now_secs());
        if read_tag(&dir).is_some() {
            expire_later(dir, ASIDE_FOR);
        }
    }
}

fn set_aside_again_in(dir: &Path, mri: Option<&str>, now: u64) {
    let Some(tag) = read_tag(dir) else {
        set_aside_in(dir, mri, now);
        return;
    };
    // (Another account's MRI: not this sign-in's end. As a new end.)
    if mri.is_some_and(|m| !m.eq_ignore_ascii_case(&tag.mri)) {
        set_aside_in(dir, mri, now);
        return;
    }
    // (Its identity gone with the first end: whose the kept files written
    // since are, nobody can tell. Deleted; what is aside stays.)
    if mri.is_none() {
        wipe_in(dir);
        return;
    }
    for name in FILES {
        let from = dir.join(name);
        if from.exists() && std::fs::rename(&from, aside_path(dir, name)).is_err() {
            let _ = std::fs::remove_file(&from);
        }
    }
    each_keeper(|k| k.set_aside_again());
}

/// Delete what is set aside once `after` has passed, unless it was
/// claimed (or set aside anew) meanwhile: a thread that waits for it.
fn expire_later(dir: PathBuf, after: std::time::Duration) {
    let spawned = std::thread::Builder::new()
        .name("kept-aside-expiry".into())
        .spawn(move || {
            std::thread::sleep(after + std::time::Duration::from_secs(1));
            expire_in(&dir, now_secs());
        });
    if let Err(e) = spawned {
        tracing::debug!("kept files' expiry not scheduled: {e}");
    }
}

fn set_aside_in(dir: &Path, mri: Option<&str>, now: u64) {
    // (Anything set aside before is someone's older copy: gone.)
    wipe_aside_in(dir);
    let Some(mri) = mri.filter(|m| !m.is_empty()) else {
        wipe_in(dir);
        return;
    };
    let tag = Tag {
        mri: mri.to_ascii_lowercase(),
        at: now,
    };
    // (The tag first: files without one would never be claimed or cleared.)
    let tagged = serde_json::to_vec(&tag)
        .ok()
        .is_some_and(|b| crate::private_fs::write_private(&dir.join(TAG), &b).is_ok());
    if !tagged {
        wipe_in(dir);
        return;
    }
    for name in FILES {
        let from = dir.join(name);
        if from.exists() && std::fs::rename(&from, aside_path(dir, name)).is_err() {
            let _ = std::fs::remove_file(&from);
        }
    }
    each_keeper(|k| k.set_aside());
    tracing::info!("the account's kept chat list and names set aside for its sign-in");
}

/// A sign-in by `mri` is being saved: the files set aside come back if they
/// are this account's and recent; anyone else's (or old ones) are deleted.
/// Before anything is loaded.
pub fn signed_in(mri: Option<&str>) {
    if let Some(dir) = dir() {
        signed_in_in(&dir, mri, now_secs());
    }
}

fn read_tag(dir: &Path) -> Option<Tag> {
    std::fs::read(dir.join(TAG))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
}

fn signed_in_in(dir: &Path, mri: Option<&str>, now: u64) {
    let Some(tag) = read_tag(dir) else {
        // (Files without a tag: unclaimable.)
        wipe_aside_in(dir);
        return;
    };
    let same = mri.is_some_and(|m| m.eq_ignore_ascii_case(&tag.mri));
    let recent = now.saturating_sub(tag.at) < ASIDE_FOR.as_secs();
    if same && recent {
        for name in FILES {
            let to = dir.join(name);
            let from = aside_path(dir, name);
            // (A file written since is newer: the aside copy goes.)
            if !from.exists() || to.exists() || std::fs::rename(&from, &to).is_err() {
                let _ = std::fs::remove_file(&from);
            }
        }
        let _ = std::fs::remove_file(dir.join(TAG));
        each_keeper(|k| k.restore());
        tracing::info!("the account's kept chat list and names restored for its sign-in");
    } else {
        wipe_aside_in(dir);
    }
}

/// At a start: files set aside longer than [`ASIDE_FOR`] ago are deleted,
/// so they never outlive a crash, and those still waiting go at their
/// deadline, sign-in or not. Once per process. The desktop calls it before
/// its window: a refused sign-in restarts OST (TASK-1188), which ends the
/// wait of the process that set them aside, and the next one may stay at the
/// sign-in page, where nothing reads the kept files (TASK-0917).
pub fn at_start() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        if let Some(dir) = dir()
            && let Some(left) = at_start_in(&dir, now_secs())
        {
            expire_later(dir, left);
        }
    });
}

/// [`at_start`] in `dir`: how long what still waits there has left, none
/// when nothing waits.
fn at_start_in(dir: &Path, now: u64) -> Option<std::time::Duration> {
    expire_in(dir, now);
    let until = read_tag(dir)?.at + ASIDE_FOR.as_secs();
    Some(std::time::Duration::from_secs(until.saturating_sub(now)))
}

fn expire_in(dir: &Path, now: u64) {
    match read_tag(dir) {
        // (Either way: a time further ahead than that is no time they were
        // set aside at, and would keep them until the clock reaches it.)
        Some(tag) if now.abs_diff(tag.at) < ASIDE_FOR.as_secs() => {}
        _ => wipe_aside_in(dir),
    }
}

/// An explicit sign-out: the kept files and anything set aside, deleted.
pub fn sign_out() {
    if let Some(dir) = dir() {
        sign_out_in(&dir);
    }
}

fn sign_out_in(dir: &Path) {
    wipe_in(dir);
    wipe_aside_in(dir);
}

fn wipe_in(dir: &Path) {
    for name in FILES {
        let _ = std::fs::remove_file(dir.join(name));
    }
    each_keeper(|k| k.wipe());
}

fn wipe_aside_in(dir: &Path) {
    for name in FILES {
        let _ = std::fs::remove_file(aside_path(dir, name));
    }
    let _ = std::fs::remove_file(dir.join(TAG));
    each_keeper(|k| k.wipe_aside());
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    const ME: &str = "8:orgid:aaaa";
    const OTHER: &str = "8:orgid:bbbb";
    const T: u64 = 1_797_000_000;

    fn folder() -> PathBuf {
        let d = std::env::temp_dir().join(format!(
            "ost-kept-aside-{}-{}",
            std::process::id(),
            uuid::Uuid::new_v4().simple()
        ));
        std::fs::create_dir_all(&d).unwrap();
        for name in FILES {
            std::fs::write(d.join(name), format!("{name} of {ME}")).unwrap();
        }
        d
    }

    fn kept(dir: &Path) -> Vec<String> {
        FILES
            .iter()
            .filter_map(|n| std::fs::read_to_string(dir.join(n)).ok())
            .collect()
    }

    fn nothing_aside(dir: &Path) -> bool {
        FILES.iter().all(|n| !aside_path(dir, n).exists()) && !dir.join(TAG).exists()
    }

    thread_local! {
        /// What the test keeper was told on this thread (tests run on
        /// their own threads; the keepers are the process's).
        static TOLD: std::cell::RefCell<Vec<&'static str>> = const { std::cell::RefCell::new(Vec::new()) };
    }

    struct Told;

    impl Keeper for Told {
        fn set_aside(&self) {
            TOLD.with(|t| t.borrow_mut().push("set aside"));
        }
        fn set_aside_again(&self) {
            TOLD.with(|t| t.borrow_mut().push("set aside again"));
        }
        fn restore(&self) {
            TOLD.with(|t| t.borrow_mut().push("restore"));
        }
        fn wipe_aside(&self) {
            TOLD.with(|t| t.borrow_mut().push("wipe aside"));
        }
        fn wipe(&self) {
            TOLD.with(|t| t.borrow_mut().push("wipe"));
        }
    }

    fn told() -> Vec<&'static str> {
        TOLD.with(|t| std::mem::take(&mut *t.borrow_mut()))
    }

    /// Another keeper (the desktop's kept timelines, TASK-0917) follows the
    /// kept files: aside on a refused token, back for the same account in
    /// time, deleted for another account, at the deadline and on a
    /// sign-out.
    #[test]
    fn another_keeper_follows_the_kept_files() {
        static K: Told = Told;
        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(|| also_keep(&K));
        let d = folder();
        told();
        set_aside_in(&d, Some(ME), T);
        assert_eq!(told(), ["wipe aside", "set aside"]);
        // (The refused sign-in dropped before its restart, TASK-1188: what
        // is aside stays, also when nobody can tell whose the rest is.)
        set_aside_again_in(&d, Some(ME), T + 1);
        assert_eq!(told(), ["set aside again"]);
        set_aside_again_in(&d, None, T + 2);
        assert_eq!(told(), ["wipe"]);
        signed_in_in(&d, Some(ME), T + 60);
        assert_eq!(told(), ["restore"]);
        set_aside_in(&d, Some(ME), T);
        told();
        signed_in_in(&d, Some(OTHER), T + 60);
        assert_eq!(told(), ["wipe aside"]);
        set_aside_in(&d, Some(ME), T);
        told();
        expire_in(&d, T + ASIDE_FOR.as_secs() + 1);
        assert_eq!(told(), ["wipe aside"]);
        // (No account to keep them for: deleted, not set aside.)
        set_aside_in(&d, None, T);
        assert_eq!(told(), ["wipe aside", "wipe"]);
        wipe_in(&d);
        wipe_aside_in(&d);
        assert_eq!(told(), ["wipe", "wipe aside"]);
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn the_same_account_within_fifteen_minutes_gets_them_back() {
        let d = folder();
        set_aside_in(&d, Some("8:orgid:AAAA"), T);
        assert!(kept(&d).is_empty(), "moved, not left");
        signed_in_in(&d, Some(ME), T + ASIDE_FOR.as_secs() - 1);
        assert_eq!(kept(&d).len(), FILES.len());
        assert!(kept(&d)[0].ends_with(ME));
        assert!(nothing_aside(&d));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn another_account_deletes_them_at_once() {
        let d = folder();
        set_aside_in(&d, Some(ME), T);
        signed_in_in(&d, Some(OTHER), T + 1);
        assert!(kept(&d).is_empty());
        assert!(nothing_aside(&d));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn fifteen_minutes_passing_deletes_them_at_sign_in_or_start() {
        let d = folder();
        set_aside_in(&d, Some(ME), T);
        signed_in_in(&d, Some(ME), T + ASIDE_FOR.as_secs());
        assert!(kept(&d).is_empty() && nothing_aside(&d));
        // At a start (after a crash, say): still waiting within the 15
        // minutes, gone after.
        let d2 = folder();
        set_aside_in(&d2, Some(ME), T);
        expire_in(&d2, T + 60);
        assert!(!nothing_aside(&d2));
        expire_in(&d2, T + ASIDE_FOR.as_secs());
        assert!(nothing_aside(&d2));
        for d in [d, d2] {
            let _ = std::fs::remove_dir_all(&d);
        }
    }

    /// A refused sign-in restarts OST (TASK-1188): the wait of the process
    /// that set the files aside is gone with it, and the next one may stay
    /// at the sign-in page. Its start leaves what is within the 15 minutes,
    /// for the rest of them, and the same account's sign-in still gets it
    /// back; past them its start deletes it, with no sign-in (TASK-0917).
    #[test]
    fn a_start_after_a_refusals_restart_keeps_to_the_fifteen_minutes() {
        let all = ASIDE_FOR.as_secs();
        let refused = || {
            let d = folder();
            set_aside_in(&d, Some(ME), T);
            set_aside_again_in(&d, None, T + 1);
            d
        };
        // Within them, two starts: nothing goes, and the wait is the rest.
        let d = refused();
        let left = |secs: u64| Some(std::time::Duration::from_secs(secs));
        assert_eq!(at_start_in(&d, T + 2), left(all - 2));
        assert_eq!(at_start_in(&d, T + all - 1), left(1));
        assert!(kept(&d).is_empty(), "still aside, nobody signed in");
        signed_in_in(&d, Some(ME), T + all - 1);
        assert_eq!(kept(&d).len(), FILES.len(), "back for the same account");
        assert!(nothing_aside(&d));
        // At the deadline and after it: gone, and nothing waits.
        for late in [all, all + 1, 10 * all] {
            let d = refused();
            assert_eq!(at_start_in(&d, T + late), None);
            assert!(kept(&d).is_empty() && nothing_aside(&d), "{late} s");
            let _ = std::fs::remove_dir_all(&d);
        }
        // Files without a tag are nobody's, and a tag naming a time to come
        // (a clock set back since, a damaged file) isn't waited for: gone.
        let d2 = refused();
        std::fs::remove_file(d2.join(TAG)).unwrap();
        assert_eq!(at_start_in(&d2, T + 2), None);
        assert!(nothing_aside(&d2));
        let d3 = folder();
        set_aside_in(&d3, Some(ME), u64::MAX);
        assert_eq!(at_start_in(&d3, T), None);
        assert!(nothing_aside(&d3));
        for d in [d, d2, d3] {
            let _ = std::fs::remove_dir_all(&d);
        }
    }

    /// Codex on #745: what is set aside goes at the deadline even when no
    /// sign-in comes (here the deadline has passed and the wait is short).
    #[test]
    fn they_go_at_the_deadline_without_a_sign_in() {
        let d = folder();
        set_aside_in(&d, Some(ME), now_secs() - ASIDE_FOR.as_secs());
        assert!(!nothing_aside(&d));
        expire_later(d.clone(), std::time::Duration::ZERO);
        let gone = (0..50).any(|_| {
            std::thread::sleep(std::time::Duration::from_millis(100));
            nothing_aside(&d)
        });
        assert!(gone);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn an_explicit_sign_out_wipes_them_and_anything_aside() {
        let d = folder();
        set_aside_in(&d, Some(ME), T);
        for name in FILES {
            std::fs::write(d.join(name), "written since").unwrap();
        }
        sign_out_in(&d);
        assert!(kept(&d).is_empty() && nothing_aside(&d));
        // No account to give them back to: deleted, not set aside.
        let d2 = folder();
        set_aside_in(&d2, None, T);
        assert!(kept(&d2).is_empty() && nothing_aside(&d2));
        for d in [d, d2] {
            let _ = std::fs::remove_dir_all(&d);
        }
    }

    /// A refused sign-in's restart drops what is left of it (TASK-1188,
    /// `drop_refused_sign_in`): what the refusal set aside stays for the
    /// same account's sign-in within 15 minutes, never replaced by nothing
    /// (Codex on #1074: a sign-out's wipe threw it away). Another account,
    /// or an explicit sign-out after, still deletes it.
    #[test]
    fn a_refusals_restart_keeps_them_aside_for_the_same_accounts_sign_in() {
        // An ended session: the refusal set them aside and the identity
        // went with its tokens; the restart's end comes without an MRI.
        let d = folder();
        set_aside_in(&d, Some(ME), T);
        set_aside_again_in(&d, None, T + 60);
        signed_in_in(&d, Some(ME), T + 120);
        assert_eq!(kept(&d).len(), FILES.len(), "back for the same account");
        assert!(kept(&d).iter().all(|k| k.ends_with(ME)));
        assert!(nothing_aside(&d));
        // A renewal that needs the person: the tokens were still there,
        // nothing aside yet; the restart's end sets them aside.
        let d2 = folder();
        set_aside_again_in(&d2, Some(ME), T);
        assert!(kept(&d2).is_empty(), "moved, not left");
        signed_in_in(&d2, Some(ME), T + 60);
        assert_eq!(kept(&d2).len(), FILES.len());
        // Written since by the same account: newer, they replace the
        // aside copies.
        let d3 = folder();
        set_aside_in(&d3, Some(ME), T);
        std::fs::write(d3.join(FILES[0]), "newer").unwrap();
        set_aside_again_in(&d3, Some("8:orgid:AAAA"), T + 60);
        signed_in_in(&d3, Some(ME), T + 120);
        assert_eq!(std::fs::read_to_string(d3.join(FILES[0])).unwrap(), "newer");
        assert_eq!(kept(&d3).len(), FILES.len());
        // Another account signing in: gone.
        let d4 = folder();
        set_aside_in(&d4, Some(ME), T);
        set_aside_again_in(&d4, None, T + 60);
        signed_in_in(&d4, Some(OTHER), T + 120);
        assert!(kept(&d4).is_empty() && nothing_aside(&d4));
        // An explicit sign-out after: gone, as always.
        let d5 = folder();
        set_aside_in(&d5, Some(ME), T);
        set_aside_again_in(&d5, None, T + 60);
        sign_out_in(&d5);
        assert!(kept(&d5).is_empty() && nothing_aside(&d5));
        // The restart's drop is this end, never the sign-out's clearing.
        let src = include_str!("oauth.rs");
        let at = src.find("fn drop_refused_tokens()").unwrap();
        let body = &src[at..at + src[at..].find("\n}\n").unwrap()];
        assert!(body.contains("clear_tokens()") && body.contains("kept_aside::set_aside_again("));
        assert!(
            !body.contains("clear_stored_sign_in"),
            "not a sign-out: drop_refused_tokens clears the stored sign-in"
        );
        for d in [d, d2, d3, d4, d5] {
            let _ = std::fs::remove_dir_all(&d);
        }
    }
}
