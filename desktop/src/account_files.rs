// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Account content OST keeps on this device that can't be fetched again
//! (a clip's recordings, pasted pictures): each profile's own folder,
//! owner-only, under `<cache>/ost/accounts` (`private_fs::account_dir`).
//! Its files go once their message has gone (the outbox), the whole folder
//! at sign-out, and what nothing names any more at start. Earlier versions
//! kept them in folders every profile shared (`~/.cache/ost/recordings`,
//! `~/.cache/ost/pasted`): those are cleaned up once per version, only of
//! names OST made itself, old enough and named by no profile's draft or
//! outbox (TASK-0995/0996).

use std::path::{Path, PathBuf};
use std::time::Duration;
use teams_cli::private_fs;

/// Earlier versions' leftovers younger than this stay. An OST of an
/// earlier version may still be running in another profile after an
/// update (until that profile quits): its box can hold a recording or a
/// pasted picture that no draft names yet, in the shared folders, for as
/// long as it runs.
const LEGACY_MIN_AGE: Duration = Duration::from_secs(7 * 24 * 3600);
/// This profile's own files that nothing names are left this long (a
/// second start racing a quit).
const OWN_MIN_AGE: Duration = Duration::from_secs(3600);
/// The state file that says which version found the old folders gone.
const CLEANUP_MARK: &str = "account-files-cleanup";

/// A clip recorder's file: `recording-<ms>.mp4`, `frame-<ms>-<n>.jpg` or
/// `clip-<ms>.mp4` (VideoClipRecorder.qml, render_clip).
pub(crate) fn recorder_name(n: &str) -> bool {
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    if let Some(ms) = n
        .strip_prefix("recording-")
        .and_then(|r| r.strip_suffix(".mp4"))
    {
        return digits(ms);
    }
    if let Some(ms) = n.strip_prefix("clip-").and_then(|r| r.strip_suffix(".mp4")) {
        return digits(ms);
    }
    n.strip_prefix("frame-")
        .and_then(|r| r.strip_suffix(".jpg"))
        .and_then(|r| r.split_once('-'))
        .is_some_and(|(ms, i)| digits(ms) && digits(i))
}

/// A pasted (or Attach media) picture's file: `<uuid>.<picture type>`
/// (paste_compose_picture, compose_picture_copy).
pub(crate) fn pasted_name(n: &str) -> bool {
    let Some((stem, ext)) = n.rsplit_once('.') else {
        return false;
    };
    ["png", "jpg", "jpeg", "gif", "bmp", "webp"].contains(&ext)
        && uuid::Uuid::parse_str(stem).is_ok_and(|u| u.hyphenated().to_string() == stem)
}

/// What the state files `files` (drafts, outboxes) say, as one text a
/// file's name is looked for in: None when one exists and can't be read
/// (then nothing is deleted).
fn state_text(files: &[PathBuf]) -> Option<String> {
    let mut text = String::new();
    for f in files {
        match std::fs::read(f) {
            Ok(b) => text.push_str(&String::from_utf8_lossy(&b)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => {
                tracing::warn!("account files clean-up skipped: a state file can't be read ({e})");
                return None;
            }
        }
    }
    Some(text)
}

/// Every profile's drafts and outbox in the state folder `state`.
fn all_profiles_state(state: &Path) -> Option<Vec<PathBuf>> {
    let entries = match std::fs::read_dir(state) {
        Ok(e) => e,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Some(Vec::new()),
        Err(_) => return None,
    };
    Some(
        entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.file_name().and_then(|n| n.to_str()).is_some_and(|n| {
                    (n.starts_with("drafts") || n.starts_with("outbox")) && n.ends_with(".json")
                })
            })
            .collect(),
    )
}

/// Sweep `dir` of the names `ours` picks that `text` doesn't name and that
/// are at least `age` old. How many went.
fn sweep(dir: &Path, ours: fn(&str) -> bool, text: &str, age: Duration) -> usize {
    let keep = |p: &Path| {
        p.file_name()
            .and_then(|n| n.to_str())
            .is_none_or(|n| text.contains(n))
    };
    private_fs::sweep_files(dir, &ours, &keep, age)
}

/// At start: this profile's own recordings and pasted pictures that no
/// draft or outbox entry of its names (a box held them when OST quit),
/// and earlier versions' leftovers in the shared folders, at every start
/// until those folders are gone. `state`: the state folder; `own`: this profile's drafts and
/// outbox files; `cache`: `<cache>`; `root`: this profile's
/// `<cache>/ost/accounts/<profile>`. Counts are logged, never names.
pub(crate) fn clean_up_at_start(
    state: &Path,
    own: &[PathBuf],
    cache: &Path,
    root: &Path,
    version: &str,
) {
    // (What a sign-out's deleting left when OST quit before it was done.)
    for d in [cache.join("ost"), cache.join("ost").join("accounts")] {
        remove_gone(&d);
    }
    if let Some(text) = state_text(own) {
        let gone = sweep(&root.join("recordings"), recorder_name, &text, OWN_MIN_AGE)
            + sweep(&root.join("pasted"), pasted_name, &text, OWN_MIN_AGE);
        if gone > 0 {
            tracing::info!("account files: {gone} left by a box removed");
        }
    }
    // (At every start until the old folders are gone: what was too young
    // on the day of the update is looked at again.)
    let mark = state.join(CLEANUP_MARK);
    if std::fs::read_to_string(&mark).is_ok_and(|v| v.trim() == version) {
        return;
    }
    let Some(text) = all_profiles_state(state).and_then(|f| state_text(&f)) else {
        return;
    };
    let legacy = cache.join("ost");
    let (rec, pasted) = (legacy.join("recordings"), legacy.join("pasted"));
    let mut gone = sweep(&rec, recorder_name, &text, LEGACY_MIN_AGE)
        + sweep(&pasted, pasted_name, &text, LEGACY_MIN_AGE);
    // Folders only OST wrote in, everything in them its own: report
    // screenshots (feedback/<date>/...), Recognition photos. (Not copies
    // handed to an app, open/ and attachments/: someone may have edited
    // and saved one there, and earlier versions didn't record what they
    // wrote. They stay.)
    let trees = [("feedback", 1), ("capture", 0)];
    for (name, depth) in trees {
        gone += sweep_tree(&legacy.join(name), depth, LEGACY_MIN_AGE);
    }
    // (Empty now: the folder goes too; with anything left in it, it stays.)
    let all: Vec<PathBuf> = [rec, pasted]
        .into_iter()
        .chain(trees.iter().map(|(n, _)| legacy.join(n)))
        .collect();
    for d in &all {
        if std::fs::symlink_metadata(d).is_ok_and(|m| m.file_type().is_dir()) {
            let _ = std::fs::remove_dir(d);
        }
    }
    if gone > 0 {
        tracing::info!("account files: {gone} left by earlier versions removed");
    }
    // All gone (nothing of theirs left): done for this version.
    if all.iter().all(|d| std::fs::symlink_metadata(d).is_err())
        && let Err(e) = private_fs::write_private(&mark, version.as_bytes())
    {
        tracing::warn!("account files clean-up not recorded: {e}");
    }
}

/// The files at least `age` old in `dir`, a folder only OST writes in, and
/// in its folders `depth` levels down (emptied ones go too); links are
/// left alone, never followed. How many files went.
fn sweep_tree(dir: &Path, depth: u32, age: Duration) -> usize {
    let mut gone = private_fs::sweep_files(dir, &|_| true, &|_| false, age);
    if depth == 0 {
        return gone;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return gone;
    };
    for e in entries.flatten() {
        if e.file_type().is_ok_and(|t| t.is_dir()) {
            gone += sweep_tree(&e.path(), depth - 1, age);
            let _ = std::fs::remove_dir(e.path());
        }
    }
    gone
}

/// Sign out: this profile's folders of account files go, all of it
/// (never following a link in them): the cache's and the runtime
/// folder's (a voicemail played).
pub(crate) fn remove_at_sign_out() {
    for root in [
        private_fs::account_root(),
        private_fs::account_runtime_root(),
    ]
    .into_iter()
    .flatten()
    {
        remove_soon(&root);
    }
}

/// The name a folder being deleted gets beside its old place.
const GONE_PREFIX: &str = ".gone-";

/// Delete `dir` without making anyone wait for it: renamed beside itself
/// at once (`.gone-<id>`), then deleted on a thread of its own; one left
/// half-deleted by a quit goes at the next start ([`remove_gone`]). A
/// link is removed itself, never followed; when the rename fails it's
/// deleted here.
pub(crate) fn remove_soon(dir: &Path) -> Option<std::thread::JoinHandle<()>> {
    let m = std::fs::symlink_metadata(dir).ok()?;
    let parent = dir.parent()?;
    let aside = parent.join(format!("{GONE_PREFIX}{}", uuid::Uuid::new_v4().simple()));
    if m.file_type().is_symlink() || std::fs::rename(dir, &aside).is_err() {
        if let Err(e) = private_fs::remove_private_dir(dir) {
            tracing::warn!("account files not removed: {e}");
        }
        return None;
    }
    std::thread::Builder::new()
        .name("ost-remove".into())
        .spawn(move || {
            if let Err(e) = private_fs::remove_private_dir(&aside) {
                tracing::warn!("account files not removed: {e}");
            }
        })
        .ok()
}

/// What [`remove_soon`] didn't finish in `dir` (OST quit meanwhile).
fn remove_gone(dir: &Path) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for e in entries.flatten() {
        if e.file_name()
            .to_str()
            .is_some_and(|n| n.starts_with(GONE_PREFIX))
        {
            let _ = private_fs::remove_private_dir(&e.path());
        }
    }
}

/// What can be fetched again, kept where every profile shares it: gone
/// at a sign-out for all of them (another profile signed in fetches it
/// again: a picture's file looked for before it's used, a profile picture
/// remembered by name fetched again when its file is gone).
const SHARED_CACHE_FOLDERS: [&str; 10] = [
    "images",
    "videos",
    "card-images",
    "thumbs",
    "thumbnails",
    "preview",
    "sitelogos",
    "photos",
    "custom-emoji",
    "tenant-backgrounds",
];

/// Where the sign-out wipe looks: `<cache>`, Qt's `<cache>/OST`, this
/// profile's config folder and the state folder.
pub(crate) struct SignOutPlaces {
    pub cache: PathBuf,
    pub qt_cache: PathBuf,
    pub config: Option<PathBuf>,
    pub state: Option<PathBuf>,
    pub profile: Option<String>,
}

/// A file OST made in Qt's cache folder: a cropped banner, a custom
/// emoji or a sticker drawn, as PNG.
fn qt_cache_name(n: &str) -> bool {
    ["announcement-", "custom-emoji-", "sticker-"]
        .iter()
        .any(|p| n.starts_with(p))
        && n.ends_with(".png")
}

/// Sign out: what can be fetched again goes, for every profile (the
/// shared caches), with this profile's tenant settings, people and hub
/// lists, and the list of downloads; the downloaded files themselves, in
/// Downloads, are never touched. Links are never followed. How many
/// folders and files went.
pub(crate) fn remove_fetchable_at_sign_out(at: &SignOutPlaces) -> usize {
    let ost = at.cache.join("ost");
    let mut gone = 0;
    for f in SHARED_CACHE_FOLDERS {
        let d = ost.join(f);
        if std::fs::symlink_metadata(&d).is_ok() {
            remove_soon(&d);
            gone += 1;
        }
    }
    let ecs = [false, true]
        .map(|personal| teams_cli::api::ecs::cache_name(at.profile.as_deref(), personal));
    for name in ecs.iter().map(String::as_str).chain(["link-apps-2.json"]) {
        gone += usize::from(private_fs::remove_file_inside(&ost, &ost.join(name)));
    }
    gone += private_fs::sweep_files(&at.qt_cache, &qt_cache_name, &|_| false, Duration::ZERO);
    if let Some(c) = &at.config {
        for name in ["hub.json", "topn-people.json"] {
            gone += usize::from(private_fs::remove_file_inside(c, &c.join(name)));
        }
    }
    if let Some(s) = &at.state {
        gone += usize::from(private_fs::remove_file_inside(s, &s.join("downloads.json")));
    }
    gone
}

/// The state file that says which version removed earlier versions' logs.
const LOG_CLEANUP_MARK: &str = "log-cleanup";

/// The profile an OST log file in the state folder is for (None inside
/// for the first account's): `ost-desktop[-<profile>][.previous].log`.
fn log_owner(n: &str) -> Option<Option<String>> {
    let stem = n
        .strip_suffix(".previous.log")
        .or_else(|| n.strip_suffix(".log"))?;
    match stem.strip_prefix("ost-desktop") {
        Some("") => Some(None),
        Some(rest) => rest
            .strip_prefix('-')
            .filter(|p| teams_cli::config::valid_profile_name(p))
            .map(|p| Some(p.to_string())),
        None => None,
    }
}

/// At the first start of a version: earlier versions' logs go (they may
/// hold lines that version no longer writes: file names, search words),
/// every profile's, OST's own names only, never through a link. A log
/// another profile's OST is still writing (`running`, by its profile)
/// stays, and the clean-up is tried again at the next start. Call before
/// this profile's log is opened. How many went.
pub(crate) fn clean_up_old_logs(
    state: &Path,
    version: &str,
    running: &dyn Fn(Option<&str>) -> bool,
) -> usize {
    let mark = state.join(LOG_CLEANUP_MARK);
    if std::fs::read_to_string(&mark).is_ok_and(|v| v.trim() == version) {
        return 0;
    }
    let Ok(entries) = std::fs::read_dir(state) else {
        return 0;
    };
    let (mut gone, mut kept) = (0, 0);
    for e in entries.flatten() {
        let name = e.file_name();
        let Some(owner) = name.to_str().and_then(log_owner) else {
            continue;
        };
        if running(owner.as_deref()) {
            kept += 1;
        } else if private_fs::remove_file_inside(state, &e.path()) {
            gone += 1;
        }
    }
    if kept == 0
        && let Err(e) = private_fs::write_private(&mark, version.as_bytes())
    {
        tracing::warn!("log clean-up not recorded: {e}");
    }
    gone
}

#[cfg(all(test, unix))]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!(
            "ost-account-files-{name}-{}-{}",
            std::process::id(),
            uuid::Uuid::new_v4().simple()
        ));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    /// `path` written `days` old.
    fn old_file(path: &Path, days: u64) {
        std::fs::write(path, b"x").unwrap();
        let t = std::time::SystemTime::now() - Duration::from_secs(days * 24 * 3600 + 60);
        std::fs::File::options()
            .write(true)
            .open(path)
            .unwrap()
            .set_modified(t)
            .unwrap();
    }

    const PIC: &str = "6f1c2d3e-4a5b-4c6d-8e9f-0a1b2c3d4e5f.png";
    const PIC2: &str = "7f1c2d3e-4a5b-4c6d-8e9f-0a1b2c3d4e5f.png";
    const PIC3: &str = "8f1c2d3e-4a5b-4c6d-8e9f-0a1b2c3d4e5f.png";

    #[test]
    fn only_names_ost_made_are_its() {
        for n in [
            "recording-1766400000000.mp4",
            "clip-1.mp4",
            "frame-1766400000000-0.jpg",
        ] {
            assert!(recorder_name(n), "{n}");
        }
        for n in [
            "recording-.mp4",
            "clip-1.mp4.part",
            "my clip-1.mp4",
            "frame-1.jpg",
            "clip-1a.mp4",
            "notes.txt",
        ] {
            assert!(!recorder_name(n), "{n}");
        }
        assert!(pasted_name(PIC));
        assert!(pasted_name("6f1c2d3e-4a5b-4c6d-8e9f-0a1b2c3d4e5f.jpeg"));
        for n in [
            "holiday.png",
            "6f1c2d3e4a5b4c6d8e9f0a1b2c3d4e5f.png",
            "6F1C2D3E-4A5B-4C6D-8E9F-0A1B2C3D4E5F.png",
            "6f1c2d3e-4a5b-4c6d-8e9f-0a1b2c3d4e5f.txt",
        ] {
            assert!(!pasted_name(n), "{n}");
        }
    }

    /// The legacy clean-up: an old unnamed leftover goes; what must
    /// survive does: another profile's draft's picture, an unsent clip in
    /// another profile's outbox, a young one, another name, a link and its
    /// target, the user's own file next to them.
    #[test]
    fn earlier_versions_leftovers_go_once_and_only_those() {
        let (state, cache, out) = (tmp("state"), tmp("cache"), tmp("out"));
        let (rec, pasted) = (cache.join("ost/recordings"), cache.join("ost/pasted"));
        std::fs::create_dir_all(&rec).unwrap();
        std::fs::create_dir_all(&pasted).unwrap();
        old_file(&pasted.join(PIC), 30);
        old_file(&pasted.join(PIC2), 30);
        old_file(&pasted.join(PIC3), 1);
        old_file(&pasted.join("holiday.png"), 30);
        old_file(&rec.join("clip-1.mp4"), 30);
        old_file(&rec.join("clip-2.mp4"), 30);
        old_file(&out.join("clip-9.mp4"), 30);
        std::os::unix::fs::symlink(out.join("clip-9.mp4"), rec.join("clip-3.mp4")).unwrap();
        std::fs::write(
            state.join("drafts-work.json"),
            format!(
                "{{\"c\":{{\"media\":[{{\"path\":\"file://{}\"}}]}}}}",
                pasted.join(PIC2).display()
            ),
        )
        .unwrap();
        std::fs::write(
            state.join("outbox.json"),
            format!(
                "[{{\"local_files\":[\"{}\"]}}]",
                rec.join("clip-2.mp4").display()
            ),
        )
        .unwrap();
        let root = cache.join("ost/accounts/first");
        clean_up_at_start(&state, &[], &cache, &root, "0.6.3");
        assert!(!pasted.join(PIC).exists() && !rec.join("clip-1.mp4").exists());
        assert!(
            pasted.join(PIC2).exists(),
            "another profile's draft names it"
        );
        assert!(
            rec.join("clip-2.mp4").exists(),
            "an unsent message names it"
        );
        assert!(pasted.join(PIC3).exists(), "younger than 7 days");
        assert!(pasted.join("holiday.png").exists(), "not a name OST made");
        assert!(
            rec.join("clip-3.mp4").symlink_metadata().is_ok() && out.join("clip-9.mp4").exists()
        );
        // Something left: looked at again at the next start.
        assert!(!state.join(CLEANUP_MARK).exists());
        // Too young on the day of the update, old enough later: it goes then.
        let t = std::time::SystemTime::now() - Duration::from_secs(8 * 24 * 3600);
        std::fs::File::options()
            .write(true)
            .open(pasted.join(PIC3))
            .unwrap()
            .set_modified(t)
            .unwrap();
        clean_up_at_start(&state, &[], &cache, &root, "0.6.3");
        assert!(!pasted.join(PIC3).exists());
        // Once nothing is left, the folders go and the mark is set.
        for f in [
            pasted.join(PIC2),
            pasted.join("holiday.png"),
            rec.join("clip-2.mp4"),
            rec.join("clip-3.mp4"),
        ] {
            std::fs::remove_file(f).unwrap();
        }
        clean_up_at_start(&state, &[], &cache, &root, "0.6.3");
        assert!(!pasted.exists() && !rec.exists());
        assert_eq!(
            std::fs::read_to_string(state.join(CLEANUP_MARK)).unwrap(),
            "0.6.3"
        );
        // (The same version then lists nothing.)
        clean_up_at_start(&state, &[], &cache, &root, "0.6.3");
        for d in [&state, &cache, &out] {
            let _ = std::fs::remove_dir_all(d);
        }
    }

    /// Attachments, report screenshots and Recognition photos of earlier
    /// versions: old ones go, links' targets stay. Documents copied to open
    /// them stay, however old: one may have been edited and saved there.
    #[test]
    fn earlier_versions_folders_of_their_own_are_cleaned_up() {
        let (state, cache, out) = (tmp("state-t"), tmp("cache-t"), tmp("out-t"));
        let ost = cache.join("ost");
        for d in [
            "open/01ABC",
            "open/02DEF",
            "attachments",
            "feedback/2026-01-01 10-00-00",
            "capture",
        ] {
            std::fs::create_dir_all(ost.join(d)).unwrap();
        }
        old_file(&ost.join("open/01ABC/Budget.xlsx"), 30);
        old_file(&ost.join("open/02DEF/Plan.docx"), 1);
        old_file(&ost.join("attachments/agenda.pdf"), 30);
        old_file(
            &ost.join("feedback/2026-01-01 10-00-00/Screenshot 1.png"),
            30,
        );
        old_file(&ost.join("capture/face-front.jpg"), 30);
        old_file(&out.join("mine.docx"), 30);
        std::os::unix::fs::symlink(&out, ost.join("open/link")).unwrap();
        clean_up_at_start(
            &state,
            &[],
            &cache,
            &cache.join("ost/accounts/first"),
            "0.6.3",
        );
        assert!(
            ost.join("open/01ABC/Budget.xlsx").exists()
                && ost.join("open/02DEF/Plan.docx").exists()
                && ost.join("attachments/agenda.pdf").exists(),
            "a copy handed to an app is never deleted on a guess"
        );
        assert!(!ost.join("feedback").exists() && !ost.join("capture").exists());
        assert!(out.join("mine.docx").exists() && ost.join("open/link").symlink_metadata().is_ok());
        // (The folders it cleans are gone: done for this version.)
        assert!(state.join(CLEANUP_MARK).exists());
        for d in [&state, &cache, &out] {
            let _ = std::fs::remove_dir_all(d);
        }
    }

    /// A folder deleted in the background is out of its place at once;
    /// a link is removed itself, its target stays; what a quit left half
    /// deleted goes at the next start.
    #[test]
    fn a_large_folder_goes_without_waiting() {
        let (base, out) = (tmp("g-base"), tmp("g-out"));
        std::fs::create_dir_all(base.join("images/a")).unwrap();
        std::fs::write(base.join("images/a/1.jpg"), b"").unwrap();
        std::fs::write(out.join("keep.jpg"), b"").unwrap();
        std::os::unix::fs::symlink(&out, base.join("thumbs")).unwrap();
        let h = remove_soon(&base.join("images"));
        assert!(!base.join("images").exists());
        h.unwrap().join().unwrap();
        assert!(remove_soon(&base.join("thumbs")).is_none());
        assert!(base.join("thumbs").symlink_metadata().is_err() && out.join("keep.jpg").exists());
        // Left by a quit: gone at start; other names stay.
        std::fs::create_dir_all(base.join(".gone-1234/x")).unwrap();
        std::fs::write(base.join(".gone-1234/x/y"), b"").unwrap();
        std::fs::create_dir_all(base.join("photos")).unwrap();
        remove_gone(&base);
        assert!(!base.join(".gone-1234").exists() && base.join("photos").exists());
        assert_eq!(std::fs::read_dir(&base).unwrap().count(), 1);
        for d in [&base, &out] {
            let _ = std::fs::remove_dir_all(d);
        }
    }

    /// The sign-out wipe: shared caches, this profile's settings and
    /// lists, the downloads list go; the user's downloaded files, another
    /// profile's settings, account files of another profile's (drafts and
    /// outbox files are the state files', not touched here) and what a
    /// link points to stay.
    #[test]
    fn sign_out_takes_what_can_be_fetched_again_and_nothing_of_yours() {
        let (cache, config, state, dl, out) = (
            tmp("w-cache"),
            tmp("w-config"),
            tmp("w-state"),
            tmp("w-dl"),
            tmp("w-out"),
        );
        let ost = cache.join("ost");
        let qt = cache.join("OST");
        for d in ["images", "photos", "thumbnails", "accounts/first/pasted"] {
            std::fs::create_dir_all(ost.join(d)).unwrap();
        }
        std::fs::create_dir_all(&qt).unwrap();
        std::fs::write(ost.join("images/a.jpg"), b"").unwrap();
        std::fs::write(ost.join("accounts/first/pasted").join(PIC), b"").unwrap();
        std::fs::write(out.join("theirs.jpg"), b"").unwrap();
        std::os::unix::fs::symlink(&out, ost.join("thumbs")).unwrap();
        for f in [
            "ecs-work.json",
            "ecs-work-life.json",
            "ecs.json",
            "link-apps-2.json",
        ] {
            std::fs::write(ost.join(f), b"{}").unwrap();
        }
        for f in ["sticker-1.png", "custom-emoji-2.png", "notes.png"] {
            std::fs::write(qt.join(f), b"").unwrap();
        }
        for f in ["hub.json", "topn-people.json", "hub-pins.json"] {
            std::fs::write(config.join(f), b"{}").unwrap();
        }
        std::fs::write(dl.join("Report.pdf"), b"%PDF").unwrap();
        std::fs::write(
            state.join("downloads.json"),
            format!("[{{\"path\":\"{}\"}}]", dl.join("Report.pdf").display()),
        )
        .unwrap();
        let at = SignOutPlaces {
            cache: cache.clone(),
            qt_cache: qt.clone(),
            config: Some(config.clone()),
            state: Some(state.clone()),
            profile: Some("work".into()),
        };
        assert!(remove_fetchable_at_sign_out(&at) > 0);
        for gone in [
            ost.join("images"),
            ost.join("photos"),
            ost.join("thumbnails"),
            ost.join("ecs-work.json"),
            ost.join("ecs-work-life.json"),
            ost.join("link-apps-2.json"),
            qt.join("sticker-1.png"),
            qt.join("custom-emoji-2.png"),
            config.join("hub.json"),
            config.join("topn-people.json"),
            state.join("downloads.json"),
        ] {
            assert!(!gone.exists(), "{}", gone.display());
        }
        // Stays: the downloaded file, another profile's settings, a file of
        // another name, pinned orgs, an account folder (sign-out's other
        // step), the link's target.
        for kept in [
            dl.join("Report.pdf"),
            ost.join("ecs.json"),
            qt.join("notes.png"),
            config.join("hub-pins.json"),
            ost.join("accounts/first/pasted").join(PIC),
            out.join("theirs.jpg"),
        ] {
            assert!(kept.exists(), "{}", kept.display());
        }
        for d in [&cache, &config, &state, &dl, &out] {
            let _ = std::fs::remove_dir_all(d);
        }
    }

    /// Earlier versions' logs: every profile's goes, except one another
    /// OST still writes (then again at the next start); other files and
    /// links stay.
    #[test]
    fn earlier_versions_logs_go_once_unless_still_written() {
        let (state, out) = (tmp("logs"), tmp("logs-out"));
        for f in [
            "ost-desktop.log",
            "ost-desktop.previous.log",
            "ost-desktop-work.log",
            "ost-desktop-busy.log",
            "drafts.json",
            "ost-desktop-a b.log",
        ] {
            std::fs::write(state.join(f), b"x").unwrap();
        }
        std::fs::write(out.join("mine.log"), b"x").unwrap();
        std::os::unix::fs::symlink(out.join("mine.log"), state.join("ost-desktop-link.log"))
            .unwrap();
        let busy = std::cell::Cell::new(true);
        let running = |p: Option<&str>| busy.get() && p == Some("busy");
        assert_eq!(clean_up_old_logs(&state, "0.6.3", &running), 3);
        for f in [
            "ost-desktop.log",
            "ost-desktop.previous.log",
            "ost-desktop-work.log",
        ] {
            assert!(!state.join(f).exists(), "{f}");
        }
        assert!(
            state.join("ost-desktop-busy.log").exists()
                && state.join("drafts.json").exists()
                && state.join("ost-desktop-a b.log").exists()
        );
        assert!(out.join("mine.log").exists(), "a link's target");
        assert!(
            !state.join(LOG_CLEANUP_MARK).exists(),
            "one is still written"
        );
        busy.set(false);
        assert_eq!(clean_up_old_logs(&state, "0.6.3", &running), 1);
        assert_eq!(
            std::fs::read_to_string(state.join(LOG_CLEANUP_MARK)).unwrap(),
            "0.6.3"
        );
        std::fs::write(state.join("ost-desktop.log"), b"new").unwrap();
        assert_eq!(
            clean_up_old_logs(&state, "0.6.3", &running),
            0,
            "once per version"
        );
        let _ = std::fs::remove_dir_all(&state);
        let _ = std::fs::remove_dir_all(&out);
    }

    #[test]
    fn an_unreadable_state_file_deletes_nothing() {
        let (state, cache) = (tmp("state-u"), tmp("cache-u"));
        let pasted = cache.join("ost/pasted");
        std::fs::create_dir_all(&pasted).unwrap();
        old_file(&pasted.join(PIC), 30);
        // A folder where a drafts file is: it can't be read.
        std::fs::create_dir(state.join("drafts.json")).unwrap();
        clean_up_at_start(
            &state,
            &[],
            &cache,
            &cache.join("ost/accounts/first"),
            "0.6.3",
        );
        assert!(pasted.join(PIC).exists());
        assert!(!state.join(CLEANUP_MARK).exists());
        let _ = std::fs::remove_dir_all(&state);
        let _ = std::fs::remove_dir_all(&cache);
    }

    /// This profile's own folder: what its drafts or outbox name stays,
    /// another profile's folder isn't looked at.
    #[test]
    fn its_own_unnamed_files_go_at_start() {
        let (state, cache) = (tmp("state-o"), tmp("cache-o"));
        let root = cache.join("ost/accounts/p-work");
        let other = cache.join("ost/accounts/first/pasted");
        std::fs::create_dir_all(root.join("pasted")).unwrap();
        std::fs::create_dir_all(root.join("recordings")).unwrap();
        std::fs::create_dir_all(&other).unwrap();
        old_file(&root.join("pasted").join(PIC), 1);
        old_file(&root.join("pasted").join(PIC2), 1);
        old_file(&root.join("recordings/clip-1.mp4"), 1);
        old_file(&other.join(PIC3), 1);
        let drafts = state.join("drafts-work.json");
        std::fs::write(
            &drafts,
            format!("{{\"c\":{{\"media\":[{{\"path\":\"{PIC2}\"}}]}}}}"),
        )
        .unwrap();
        std::fs::write(state.join(CLEANUP_MARK), "0.6.3").unwrap();
        clean_up_at_start(
            &state,
            &[drafts, state.join("outbox-work.json")],
            &cache,
            &root,
            "0.6.3",
        );
        assert!(
            !root.join("pasted").join(PIC).exists() && !root.join("recordings/clip-1.mp4").exists()
        );
        assert!(root.join("pasted").join(PIC2).exists());
        assert!(other.join(PIC3).exists(), "another profile's own folder");
        let _ = std::fs::remove_dir_all(&state);
        let _ = std::fs::remove_dir_all(&cache);
    }
}
