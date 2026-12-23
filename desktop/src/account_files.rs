// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Account content OST keeps on this device that can't be fetched again
//! (a clip's recordings, pasted pictures): each profile's own folder,
//! owner-only, under `<cache>/ost/accounts` (`private_fs::account_dir`).
//! Its files go once their message has gone (the outbox), the whole folder
//! at sign-out (TASK-0995/0996).

use std::path::{Path, PathBuf};
use std::time::Duration;
use teams_cli::private_fs;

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
#[cfg(test)]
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

    const PIC: &str = "6f1c2d3e-4a5b-4c6d-8e9f-0a1b2c3d4e5f.png";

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
}
