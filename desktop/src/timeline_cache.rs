// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Each conversation's last timeline, kept on disk so a chat, channel or
//! post thread opened for the first time since start shows its messages at
//! once while they load again, as Teams shows the messages it keeps in its
//! own store (TASK-0493 to TASK-0495). The service's answer replaces them a
//! moment later.
//!
//! The files are the account's own (one folder per profile, owner-only,
//! written atomically) and go with a sign-out or a removed profile. A file
//! names its conversation and owner inside, so a name collision or another
//! account's file is never shown; a file from another OST build (another
//! format or sanitizer) is ignored.

use std::path::{Path, PathBuf};

use teams_cli::api::messages::MessageView;

/// The newest messages kept per conversation: more than a window shows,
/// so the view looks the same until the fresh page lands.
pub const KEEP_MESSAGES: usize = 100;
/// Conversations kept; the least recently saved go first.
const KEEP_FILES: usize = 64;
/// Bump when what a file holds changes meaning.
const FORMAT: u32 = 1;

#[derive(serde::Serialize, serde::Deserialize)]
struct Stored {
    format: u32,
    /// The OST build that wrote it (`build_tag`): its HTML went through
    /// that build's sanitizer, so another build doesn't show it.
    version: String,
    /// The account's MRI (lower case).
    owner: String,
    /// The conversation ("<chat id>", or "<channel>;messageid=<post>").
    key: String,
    messages: Vec<MessageView>,
    /// What an open needs besides the messages, from the full read they
    /// came with (its facts, pins, saved marks, the older page's link), so
    /// a chat whose kept timeline is current opens from it with no read
    /// (TASK-0917). Opaque here; kept across saves that don't give it.
    #[serde(default)]
    open: Option<serde_json::Value>,
}

/// This build of OST: its version and its executable's size and time, so
/// a file written by another build (another sanitizer) is never shown.
fn build_tag() -> &'static str {
    static TAG: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    TAG.get_or_init(|| {
        let exe = std::env::current_exe()
            .and_then(std::fs::metadata)
            .ok()
            .map(|m| {
                let t = m
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map_or(0, |d| d.as_nanos());
                format!("{}-{t}", m.len())
            })
            .unwrap_or_default();
        format!("{}-{exe}", env!("CARGO_PKG_VERSION"))
    })
}

/// Tests' folder (none: tests keep nothing on disk), for every thread: a
/// load keeps its timeline from a blocking task.
#[cfg(test)]
pub(crate) static TEST_DIR: std::sync::Mutex<Option<PathBuf>> = std::sync::Mutex::new(None);

/// This profile's folder: `$XDG_CACHE_HOME/ost/timelines[-<profile>]`.
fn dir() -> Option<PathBuf> {
    #[cfg(test)]
    return TEST_DIR.lock().unwrap_or_else(|e| e.into_inner()).clone();
    #[allow(unreachable_code)]
    let base = teams_cli::api::disk_cache::base()?;
    Some(match teams_cli::config::profile() {
        Some(p) => base.join(format!("timelines-{p}")),
        None => base.join("timelines"),
    })
}

/// A conversation's file name: FNV-1a of its key (the key itself is
/// checked inside).
fn file_name(key: &str) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in key.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{h:016x}.json")
}

/// What is kept of `key`'s timeline: its newest `KEEP_MESSAGES` messages,
/// a post thread's post among them even when it is older (the thread's
/// view is drawn from its post).
pub fn kept_part(key: &str, timeline: &[MessageView]) -> Vec<MessageView> {
    let mut from = timeline.len().saturating_sub(KEEP_MESSAGES);
    let mut out = Vec::new();
    if let Some((_, root)) = key.split_once(";messageid=")
        && let Some(post) = timeline[..from].iter().find(|m| m.id == root)
    {
        out.push(post.clone());
        from += 1;
    }
    out.extend_from_slice(&timeline[from..]);
    out
}

/// The stored form of a timeline: what is kept of it (`kept_part`),
/// without what only held for the visit that loaded them (the "Last read"
/// line, Undo).
fn stored(key: &str, owner: &str, timeline: &[MessageView]) -> Stored {
    let messages = kept_part(key, timeline)
        .into_iter()
        .map(|mut m| {
            m.first_unread = false;
            m.undoable = false;
            m
        })
        .collect();
    Stored {
        format: FORMAT,
        version: build_tag().to_string(),
        owner: owner.to_ascii_lowercase(),
        key: key.to_string(),
        messages,
        open: None,
    }
}

fn parse(
    bytes: &[u8],
    key: &str,
    owner: &str,
) -> Option<(Vec<MessageView>, Option<serde_json::Value>)> {
    let s: Stored = serde_json::from_slice(bytes).ok()?;
    (s.format == FORMAT
        && s.version == build_tag()
        && !owner.is_empty()
        && s.owner == owner.to_ascii_lowercase()
        && s.key == key
        && !s.messages.is_empty())
    .then_some((s.messages, s.open))
}

/// The writes and the clears, one at a time, with the number of clears so
/// far: a write decided before a clear (a sign-out) never lands after it.
static GENERATION: std::sync::Mutex<u64> = std::sync::Mutex::new(0);

/// The timelines' generation now (taken when a load starts).
pub fn generation() -> u64 {
    *GENERATION.lock().unwrap_or_else(|e| e.into_inner())
}

/// The next snapshot's number: taken where a timeline is read for keeping
/// (under the lock it changes under), so writes that run out of order on
/// the blocking pool keep the newest (Codex on #824: an older snapshot
/// written last took the newer file's syncState, which would hide from the
/// next delta what it missed).
pub fn snapshot() -> u64 {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    NEXT.fetch_add(1, std::sync::atomic::Ordering::SeqCst)
}

/// Each kept file's newest snapshot written (by folder and key).
fn written() -> &'static std::sync::Mutex<std::collections::HashMap<String, u64>> {
    static MAP: std::sync::OnceLock<std::sync::Mutex<std::collections::HashMap<String, u64>>> =
        std::sync::OnceLock::new();
    MAP.get_or_init(Default::default)
}

/// Keep `timeline` (snapshot number `snapshot`) as `key`'s last one (off
/// the GUI thread: it writes), unless the timelines were cleared since
/// `generation` or a newer snapshot of it was written already. An empty one
/// (history removed, its last message deleted) forgets the kept one.
pub fn save(generation: u64, snapshot: u64, key: &str, owner: &str, timeline: &[MessageView]) {
    save_open(generation, snapshot, key, owner, timeline, None);
}

/// [`save`], with what an open of it needs besides the messages (`open`;
/// None keeps what the file had).
pub fn save_open(
    generation: u64,
    snapshot: u64,
    key: &str,
    owner: &str,
    timeline: &[MessageView],
    open: Option<serde_json::Value>,
) {
    if owner.is_empty() {
        return;
    }
    let Some(dir) = dir() else { return };
    save_at(&dir, generation, snapshot, key, owner, timeline, open);
}

fn save_at(
    dir: &Path,
    generation: u64,
    snapshot: u64,
    key: &str,
    owner: &str,
    timeline: &[MessageView],
    open: Option<serde_json::Value>,
) {
    let g = GENERATION.lock().unwrap_or_else(|e| e.into_inner());
    if *g != generation {
        return;
    }
    {
        let mut w = written().lock().unwrap_or_else(|e| e.into_inner());
        let last = w.entry(format!("{}|{key}", dir.display())).or_default();
        if *last > snapshot {
            return;
        }
        *last = snapshot;
    }
    save_in(dir, key, owner, timeline, open);
}

fn save_in(
    dir: &Path,
    key: &str,
    owner: &str,
    timeline: &[MessageView],
    open: Option<serde_json::Value>,
) {
    if timeline.is_empty() {
        let _ = std::fs::remove_file(dir.join(file_name(key)));
        return;
    }
    let mut kept = stored(key, owner, timeline);
    kept.open = open.or_else(|| {
        std::fs::read(dir.join(file_name(key)))
            .ok()
            .and_then(|b| serde_json::from_slice::<Stored>(&b).ok())
            .filter(|s| s.key == key && s.owner == kept.owner && s.version == kept.version)
            .and_then(|s| s.open)
    });
    let Ok(bytes) = serde_json::to_vec(&kept) else {
        return;
    };
    if let Err(e) = teams_cli::private_fs::write_private(&dir.join(file_name(key)), &bytes) {
        tracing::debug!("timeline not kept: {e}");
        return;
    }
    trim(dir, KEEP_FILES);
}

/// `key`'s last timeline, if this account kept one.
pub fn load(key: &str, owner: &str) -> Option<Vec<MessageView>> {
    load_in(&dir()?, key, owner).map(|(t, _)| t)
}

/// [`load`], with what an open of it needs besides the messages, if that
/// was kept with them.
pub fn load_open(key: &str, owner: &str) -> Option<(Vec<MessageView>, Option<serde_json::Value>)> {
    load_in(&dir()?, key, owner)
}

fn load_in(
    dir: &Path,
    key: &str,
    owner: &str,
) -> Option<(Vec<MessageView>, Option<serde_json::Value>)> {
    let bytes = std::fs::read(dir.join(file_name(key))).ok()?;
    parse(&bytes, key, owner)
}

/// Forget every timeline of this profile (sign-out, profile removed), those
/// set aside too: a `teams-cli logout` drops the tag they wait by, and only
/// the next start gets here.
pub fn clear() {
    let mut g = GENERATION.lock().unwrap_or_else(|e| e.into_inner());
    *g += 1;
    if let Some(dir) = dir() {
        remove_folder(&dir);
        remove_folder(&aside_of(&dir));
    }
}

/// Forget `key`'s kept timeline (its history removed): its file goes, and a
/// save of a snapshot taken before this one can't bring it back (TASK-0917,
/// Codex on #824).
pub fn forget(key: &str) {
    let Some(dir) = dir() else { return };
    forget_at(&dir, key);
}

fn forget_at(dir: &Path, key: &str) {
    // (Under the lock a save writes under: none is half way.)
    let _g = GENERATION.lock().unwrap_or_else(|e| e.into_inner());
    let fence = snapshot();
    {
        let mut w = written().lock().unwrap_or_else(|e| e.into_inner());
        let last = w.entry(format!("{}|{key}", dir.display())).or_default();
        *last = (*last).max(fence);
    }
    match std::fs::remove_file(dir.join(file_name(key))) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => tracing::warn!("couldn't remove a kept timeline: {e}"),
    }
}

/// Where the folder waits while it is set aside.
fn aside_of(dir: &Path) -> PathBuf {
    let mut name = dir.as_os_str().to_owned();
    name.push(".aside");
    PathBuf::from(name)
}

fn remove_folder(dir: &Path) {
    match std::fs::remove_dir_all(dir) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        // (Not its path: the profile's folder can name the account.)
        Err(e) => tracing::warn!("couldn't remove a kept timelines folder: {e}"),
    }
}

/// The kept timelines follow the kept chat list's rules
/// (`teams_cli::auth::kept_aside`, TASK-0917): set aside with it when the
/// refresh token is refused, back with it for the same account's sign-in
/// within its 15 minutes, deleted with it otherwise.
struct Timelines;

impl Timelines {
    fn set_aside_in(dir: &Path) {
        let aside = aside_of(dir);
        remove_folder(&aside);
        if dir.exists() && std::fs::rename(dir, &aside).is_err() {
            remove_folder(dir);
        }
    }

    /// The same sign-in's end again: the files written since join those
    /// aside, each replacing its older copy.
    fn set_aside_again_in(dir: &Path) {
        let aside = aside_of(dir);
        if !aside.exists() {
            Self::set_aside_in(dir);
            return;
        }
        for file in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let _ = std::fs::rename(file.path(), aside.join(file.file_name()));
        }
        remove_folder(dir);
    }

    fn restore_in(dir: &Path) {
        let aside = aside_of(dir);
        // (A folder written since is newer: the aside one goes.)
        if dir.exists() || std::fs::rename(&aside, dir).is_err() {
            remove_folder(&aside);
        }
    }
}

impl teams_cli::auth::kept_aside::Keeper for Timelines {
    fn set_aside(&self) {
        // (A write decided before this never lands after it.)
        let mut g = GENERATION.lock().unwrap_or_else(|e| e.into_inner());
        *g += 1;
        if let Some(dir) = dir() {
            Self::set_aside_in(&dir);
        }
    }

    fn set_aside_again(&self) {
        let mut g = GENERATION.lock().unwrap_or_else(|e| e.into_inner());
        *g += 1;
        if let Some(dir) = dir() {
            Self::set_aside_again_in(&dir);
        }
    }

    fn restore(&self) {
        let mut g = GENERATION.lock().unwrap_or_else(|e| e.into_inner());
        *g += 1;
        if let Some(dir) = dir() {
            Self::restore_in(&dir);
        }
    }

    fn wipe_aside(&self) {
        if let Some(dir) = dir() {
            remove_folder(&aside_of(&dir));
        }
    }

    fn wipe(&self) {
        // (What is aside stays: kept_aside says when it goes.)
        let mut g = GENERATION.lock().unwrap_or_else(|e| e.into_inner());
        *g += 1;
        if let Some(dir) = dir() {
            remove_folder(&dir);
        }
    }
}

/// Once, at the start: see [`Timelines`].
pub fn follow_kept_aside() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    static T: Timelines = Timelines;
    ONCE.call_once(|| teams_cli::auth::kept_aside::also_keep(&T));
}

/// Keep the `keep` most recently written files.
fn trim(dir: &Path, keep: usize) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut files: Vec<(std::time::SystemTime, PathBuf)> = entries
        .flatten()
        .filter(|e| e.file_name().to_str().is_some_and(|n| n.ends_with(".json")))
        .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path())))
        .collect();
    if files.len() <= keep {
        return;
    }
    files.sort_by(|a, b| b.0.cmp(&a.0));
    for (_, path) in files.into_iter().skip(keep) {
        let _ = std::fs::remove_file(path);
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    fn msg(id: &str) -> MessageView {
        MessageView {
            id: id.into(),
            kind: "message".into(),
            html: format!("<p>{id}</p>"),
            first_unread: id == "2",
            undoable: true,
            ..Default::default()
        }
    }

    fn tmp() -> PathBuf {
        let d = std::env::temp_dir().join(format!(
            "ost-timeline-cache-{}",
            uuid::Uuid::new_v4().simple()
        ));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    /// TASK-0917: the kept timelines set aside on a refused token come back
    /// for the same account; a folder written since wins over them.
    #[test]
    fn kept_timelines_set_aside_come_back_unless_newer_ones_were_written() {
        let base = tmp();
        let d = base.join("timelines-p");
        teams_cli::private_fs::create_private_dir(&d).unwrap();
        let timeline: Vec<_> = (0..3).map(|i| msg(&i.to_string())).collect();
        save_in(&d, "19:a@thread.v2", "8:orgid:me", &timeline, None);
        Timelines::set_aside_in(&d);
        assert!(!d.exists());
        assert!(load_in(&d, "19:a@thread.v2", "8:orgid:me").is_none());
        assert!(aside_of(&d).is_dir());
        // (Owner-only while aside: the folder 0700, its files 0600.)
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode(&aside_of(&d)), 0o700);
            let files: Vec<_> = std::fs::read_dir(aside_of(&d)).unwrap().flatten().collect();
            assert_eq!(files.len(), 1);
            assert_eq!(mode(&files[0].path()), 0o600);
        }
        Timelines::restore_in(&d);
        assert!(!aside_of(&d).exists());
        assert_eq!(
            load_in(&d, "19:a@thread.v2", "8:orgid:me").unwrap().0.len(),
            3
        );
        // Aside again, and a newer folder written meanwhile: that one stays.
        Timelines::set_aside_in(&d);
        teams_cli::private_fs::create_private_dir(&d).unwrap();
        save_in(&d, "19:b@thread.v2", "8:orgid:me", &timeline[..1], None);
        Timelines::restore_in(&d);
        assert!(!aside_of(&d).exists());
        assert!(load_in(&d, "19:a@thread.v2", "8:orgid:me").is_none());
        assert!(load_in(&d, "19:b@thread.v2", "8:orgid:me").is_some());
        // A newer folder made but still empty is newer too: the aside one
        // doesn't replace it (a rename onto an empty folder would).
        Timelines::set_aside_in(&d);
        teams_cli::private_fs::create_private_dir(&d).unwrap();
        Timelines::restore_in(&d);
        assert!(!aside_of(&d).exists());
        assert_eq!(std::fs::read_dir(&d).unwrap().count(), 0);
        save_in(&d, "19:b@thread.v2", "8:orgid:me", &timeline[..1], None);
        // The same sign-in's end again (dropped before its restart,
        // TASK-1188): what waits stays, what was written since joins it,
        // its newer copy in the older one's place.
        Timelines::set_aside_in(&d);
        save_in(&d, "19:a@thread.v2", "8:orgid:me", &timeline[..2], None);
        save_in(&d, "19:b@thread.v2", "8:orgid:me", &timeline, None);
        Timelines::set_aside_again_in(&d);
        assert!(!d.exists());
        Timelines::set_aside_again_in(&d);
        Timelines::restore_in(&d);
        let count = |key: &str| load_in(&d, key, "8:orgid:me").map(|(t, _)| t.len());
        assert_eq!(count("19:a@thread.v2"), Some(2));
        assert_eq!(count("19:b@thread.v2"), Some(3));
        // (Nobody else reads them.)
        assert!(load_in(&d, "19:b@thread.v2", "8:orgid:other").is_none());
        // Nothing kept: nothing set aside, and a restore leaves nothing.
        let e = base.join("timelines-q");
        Timelines::set_aside_in(&e);
        Timelines::restore_in(&e);
        assert!(!e.exists() && !aside_of(&e).exists());
        std::fs::remove_dir_all(&base).unwrap();
    }

    /// Every sign-out's clear (also `teams-cli logout`'s, whose wipe waits
    /// for the next start) takes what is set aside with it.
    #[test]
    fn a_sign_outs_clear_takes_the_set_aside_ones_too() {
        // (The folder the open tests share: their turn's.)
        let _turn = crate::backend::KEPT_OPEN_TURN.blocking_lock();
        let base = tmp();
        let d = base.join("timelines");
        *TEST_DIR.lock().unwrap() = Some(d.clone());
        save_in(&d, "k", "me", &[msg("1")], None);
        teams_cli::auth::kept_aside::Keeper::set_aside(&Timelines);
        assert!(!d.exists() && aside_of(&d).is_dir());
        save_in(&d, "k", "me", &[msg("1")], None);
        clear();
        assert!(!d.exists() && !aside_of(&d).exists());
        *TEST_DIR.lock().unwrap() = None;
        std::fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn round_trip_keeps_the_newest_without_visit_marks() {
        let d = tmp();
        let timeline: Vec<_> = (0..150).map(|i| msg(&i.to_string())).collect();
        save_in(&d, "19:a@thread.v2", "8:orgid:me", &timeline, None);
        let back = load_in(&d, "19:a@thread.v2", "8:orgid:me").unwrap().0;
        assert_eq!(back.len(), KEEP_MESSAGES);
        assert_eq!(back.first().unwrap().id, "50");
        assert_eq!(back.last().unwrap().id, "149");
        assert_eq!(back.last().unwrap().html, "<p>149</p>");
        assert!(back.iter().all(|m| !m.first_unread && !m.undoable));
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn another_owner_or_conversation_sees_nothing() {
        let d = tmp();
        save_in(&d, "19:a@thread.v2", "8:orgid:me", &[msg("1")], None);
        assert!(load_in(&d, "19:a@thread.v2", "8:orgid:other").is_none());
        assert!(load_in(&d, "19:a@thread.v2", "").is_none());
        assert!(load_in(&d, "19:b@thread.v2", "8:orgid:me").is_none());
        // A file under the right name that names another conversation
        // (a collision) isn't shown either.
        std::fs::copy(
            d.join(file_name("19:a@thread.v2")),
            d.join(file_name("19:b@thread.v2")),
        )
        .unwrap();
        assert!(load_in(&d, "19:b@thread.v2", "8:orgid:me").is_none());
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_write_decided_before_a_clear_is_dropped() {
        let d = tmp();
        let before = generation();
        // (A clear: the generation moves on.)
        *GENERATION.lock().unwrap() += 1;
        save_at(&d, before, snapshot(), "k", "me", &[msg("1")], None);
        assert!(load_in(&d, "k", "me").is_none());
        save_at(&d, generation(), snapshot(), "k", "me", &[msg("1")], None);
        assert!(load_in(&d, "k", "me").is_some());
        std::fs::remove_dir_all(&d).unwrap();
    }

    /// TASK-0917 (Codex on #824): writes run on the blocking pool in any
    /// order; an older snapshot landing after a newer one is dropped, so it
    /// can't take the newer file's syncState.
    #[test]
    fn an_older_snapshot_written_late_is_dropped() {
        let d = tmp();
        let (older, newer) = (snapshot(), snapshot());
        let open = serde_json::json!({ "sync": "s2" });
        save_at(
            &d,
            generation(),
            newer,
            "k",
            "me",
            &[msg("1"), msg("2")],
            Some(open),
        );
        save_at(&d, generation(), older, "k", "me", &[msg("1")], None);
        let (t, o) = load_in(&d, "k", "me").unwrap();
        assert_eq!(t.len(), 2);
        assert_eq!(o.unwrap()["sync"], "s2");
        std::fs::remove_dir_all(&d).unwrap();
    }

    /// TASK-0917 (Codex on #824): a chat whose history was removed has its
    /// file go, and a save whose snapshot was taken before (on its way on
    /// the blocking pool) doesn't bring it back; a later one is kept.
    #[test]
    fn a_forgotten_timeline_stays_gone_after_a_late_save() {
        let d = tmp();
        save_at(&d, generation(), snapshot(), "k", "me", &[msg("1")], None);
        let late = snapshot();
        forget_at(&d, "k");
        assert!(load_in(&d, "k", "me").is_none());
        save_at(&d, generation(), late, "k", "me", &[msg("1")], None);
        assert!(
            load_in(&d, "k", "me").is_none(),
            "a late save brought it back"
        );
        save_at(&d, generation(), snapshot(), "k", "me", &[msg("2")], None);
        assert_eq!(load_in(&d, "k", "me").unwrap().0[0].id, "2");
        std::fs::remove_dir_all(&d).unwrap();
    }

    /// TASK-0917: what an open needs besides the messages is kept with
    /// them, and a later save that doesn't give it (messages shown from a
    /// push) keeps it.
    #[test]
    fn what_an_open_needs_stays_with_the_messages() {
        let d = tmp();
        let open = serde_json::json!({ "pinned": ["7"], "older": "token" });
        save_in(
            &d,
            "19:o@thread.v2",
            "8:orgid:me",
            &[msg("1")],
            Some(open.clone()),
        );
        assert_eq!(
            load_in(&d, "19:o@thread.v2", "8:orgid:me").unwrap().1,
            Some(open.clone())
        );
        save_in(
            &d,
            "19:o@thread.v2",
            "8:orgid:me",
            &[msg("1"), msg("2")],
            None,
        );
        let (t, kept) = load_in(&d, "19:o@thread.v2", "8:orgid:me").unwrap();
        assert_eq!(t.len(), 2);
        assert_eq!(kept, Some(open));
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_long_threads_post_is_kept_with_its_newest_replies() {
        let key = "19:c@thread.tacv2;messageid=0";
        let thread: Vec<_> = (0..150).map(|i| msg(&i.to_string())).collect();
        let kept = kept_part(key, &thread);
        assert_eq!(kept.len(), KEEP_MESSAGES);
        assert_eq!(kept[0].id, "0");
        assert_eq!(kept[1].id, "51");
        assert_eq!(kept.last().unwrap().id, "149");
        // Kept again (the write after keep_on_disk's): the same.
        let again = kept_part(key, &kept);
        assert_eq!(
            again.iter().map(|m| &m.id).collect::<Vec<_>>(),
            kept.iter().map(|m| &m.id).collect::<Vec<_>>()
        );
        // A chat keeps only its newest.
        assert_eq!(kept_part("19:a@thread.v2", &thread)[0].id, "50");
    }

    #[test]
    fn an_empty_timeline_forgets_the_kept_one() {
        let d = tmp();
        save_in(&d, "k", "me", &[msg("1")], None);
        save_in(&d, "k", "me", &[], None);
        assert!(load_in(&d, "k", "me").is_none());
        assert!(!d.join(file_name("k")).exists());
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn another_version_or_format_is_ignored() {
        let mut s = stored("k", "me", &[msg("1")]);
        s.version = "0.0.1".into();
        assert!(parse(&serde_json::to_vec(&s).unwrap(), "k", "me").is_none());
        let mut s = stored("k", "me", &[msg("1")]);
        s.format = FORMAT + 1;
        assert!(parse(&serde_json::to_vec(&s).unwrap(), "k", "me").is_none());
        assert!(parse(b"not json", "k", "me").is_none());
    }

    #[test]
    fn trim_keeps_the_most_recent_files() {
        let d = tmp();
        for i in 0..5 {
            save_in(&d, &format!("k{i}"), "me", &[msg("1")], None);
            // (Distinct modification times.)
            let t = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1000 + i);
            std::fs::File::options()
                .write(true)
                .open(d.join(file_name(&format!("k{i}"))))
                .unwrap()
                .set_modified(t)
                .unwrap();
        }
        trim(&d, 2);
        let left: Vec<_> = (0..5)
            .filter(|i| d.join(file_name(&format!("k{i}"))).exists())
            .collect();
        assert_eq!(left, vec![3, 4]);
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    #[cfg(unix)]
    fn files_are_owner_only() {
        use std::os::unix::fs::PermissionsExt;
        let d = tmp().join("sub");
        save_in(&d, "k", "me", &[msg("1")], None);
        let mode = std::fs::metadata(d.join(file_name("k")))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600);
        std::fs::remove_dir_all(d.parent().unwrap()).unwrap();
    }
}
