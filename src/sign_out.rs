// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! What a sign-out removes from this device: one function for both
//! sign-outs, the desktop's and `teams-cli logout`, so what one removes the
//! other does too (TASK-1293). [`remove_account`]: the profile's state
//! files ([`crate::profile_state`]), its kept timelines, GIFs and stickers,
//! its folder of account files (recordings, pasted pictures, documents
//! opened in an app) and what can be fetched again. Another profile's
//! files are never touched; documents edited in their app are moved to
//! Downloads, never deleted.

use std::path::{Path, PathBuf};

use crate::private_fs;

/// Where a sign-out looks, and for which profile.
#[derive(Clone, Debug, Default)]
pub struct Places {
    /// `<cache>`: OST's own folder is `ost` in it.
    pub cache: PathBuf,
    /// The state folder.
    pub state: Option<PathBuf>,
    /// This profile's config folder.
    pub config: Option<PathBuf>,
    /// This profile's folder of account files (`private_fs::account_root`).
    pub root: Option<PathBuf>,
    /// The same in the runtime folder (`private_fs::account_runtime_root`).
    pub runtime: Option<PathBuf>,
    /// None: the first account's.
    pub profile: Option<String>,
}

impl Places {
    /// This process's profile's. None without any cache folder.
    pub fn here() -> Option<Self> {
        Some(Self {
            cache: private_fs::cache_base()?,
            state: private_fs::state_dir(),
            config: crate::config::Config::config_dir().ok(),
            root: private_fs::account_root(),
            runtime: private_fs::account_runtime_root(),
            profile: crate::config::profile(),
        })
    }
}

/// Folders being deleted in the background ([`remove_soon`]).
#[derive(Debug, Default)]
pub struct Deleting(Vec<std::thread::JoinHandle<()>>);

impl Deleting {
    fn soon(&mut self, dir: &Path) {
        self.0.extend(remove_soon(dir));
    }

    /// Wait until they are gone: a process that ends sooner leaves them
    /// half deleted (`teams-cli logout`; the desktop goes on, and its next
    /// start deletes what a quit left).
    pub fn wait(self) {
        for h in self.0 {
            let _ = h.join();
        }
    }
}

/// What [`remove_account`] did.
#[derive(Debug, Default)]
pub struct Removed {
    /// Documents edited in their app, moved or kept.
    pub rescue: Rescue,
    /// Folders still being deleted.
    pub deleting: Deleting,
}

/// A sign-out's part on this device, both sign-outs' (TASK-1293): the
/// profile's state files, then [`remove_account_content`].
pub fn remove_account(at: &Places, downloads: Option<&Path>) -> Removed {
    if let Some(state) = &at.state {
        crate::profile_state::remove_signed_out(state, at.profile.as_deref());
    }
    remove_account_content(at, downloads)
}

/// What a profile keeps of its account beside the state files (the
/// desktop also when another account signed in to the profile, whose own
/// state files are there already): its timelines, GIFs and stickers, its
/// folders of account files, what can be fetched again.
pub fn remove_account_content(at: &Places, downloads: Option<&Path>) -> Removed {
    let mut deleting = Deleting::default();
    let suffix = at
        .profile
        .as_deref()
        .map(|p| format!("-{p}"))
        .unwrap_or_default();
    // (Those an ended sign-in set aside too, `timeline_cache`, TASK-0917.)
    for aside in ["", ".aside"] {
        let timelines = at
            .cache
            .join("ost")
            .join(format!("timelines{suffix}{aside}"));
        match std::fs::remove_dir_all(&timelines) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => tracing::warn!("signed out: the kept timelines not removed: {e}"),
        }
    }
    crate::api::emoticons::forget_fun_media(&at.cache.join("ost"), at.profile.as_deref());
    let rescue = remove_account_folders(
        at.root.clone(),
        at.runtime.clone(),
        downloads,
        &mut deleting,
    );
    let gone = remove_fetchable(at, &mut deleting);
    tracing::info!("signed out: {gone} cached folders and files removed");
    Removed { rescue, deleting }
}

/// A profile's folders of account files go, all of it (never following a
/// link in them): the cache's (`root`) and the runtime folder's
/// (`runtime`: a voicemail played). Documents opened in an app and saved
/// there since are moved to `downloads` first (a folder of their own);
/// what can't be moved is set aside, never deleted ([`Rescue`]).
pub fn remove_account_folders(
    root: Option<PathBuf>,
    runtime: Option<PathBuf>,
    downloads: Option<&Path>,
    deleting: &mut Deleting,
) -> Rescue {
    let mut rescue = Rescue::default();
    let mut wipe_root = true;
    if let Some(r) = &root {
        let to = downloads.map(|d| d.join(EDITED_COPIES));
        let mut stuck = false;
        for kind in COPY_FOLDERS {
            let (moved, left) = rescue_edited_copies(&r.join(kind), to.as_deref());
            rescue.moved += moved;
            stuck |= left;
        }
        if stuck {
            rescue.kept_in = set_aside(r);
            if rescue.kept_in.is_none() {
                // (Not even that: the copies' folders stay where they
                // are, everything else of the account goes.)
                keep_only_copies(r, deleting);
                rescue.kept_in = Some(r.clone());
                wipe_root = false;
            }
            tracing::warn!("account files: edited copies kept on the device, not moved");
        }
    }
    let roots = [root.filter(|_| wipe_root), runtime];
    for root in roots.into_iter().flatten() {
        deleting.soon(&root);
    }
    if rescue.moved > 0 {
        tracing::info!(
            "account files: {} edited copies moved to Downloads",
            rescue.moved
        );
    }
    rescue
}

/// The folder in Downloads that documents edited in their app are moved
/// to when their account's files go.
pub const EDITED_COPIES: &str = "OST edited copies";

/// What [`remove_account_folders`] did with documents edited in their app.
#[derive(Debug, Default, PartialEq)]
pub struct Rescue {
    /// How many were moved to Downloads' [`EDITED_COPIES`].
    pub moved: usize,
    /// Where those that couldn't be moved are (no Downloads folder, a
    /// full or read-only disk, a folder that couldn't be read): their
    /// folders set aside beside the account's, which the start clean-up
    /// and later sign-outs never take; or, when even that failed, the
    /// account's own folder, left with them in it.
    pub kept_in: Option<PathBuf>,
}

/// The folders of copies handed to an app to open, where someone may
/// have saved their own changes: documents opened in their app
/// (`open/<item>/<name>`) and calendar attachments (`attachments/<name>`).
pub const COPY_FOLDERS: [&str; 2] = ["open", "attachments"];

/// The name a folder of edited copies set aside at a sign-out starts with.
pub const KEPT_PREFIX: &str = "kept-";

/// An app's lock file beside a document it has open (LibreOffice's
/// `.~lock.<name>#`, Microsoft Office's `~$<name>`): never a document.
pub fn app_lock_file(name: &str) -> bool {
    (name.starts_with(".~lock.") && name.ends_with('#')) || name.starts_with("~$")
}

/// Copies handed to an app in `dir` (and the folders in it) that were
/// changed since OST wrote them (saved from that app), or that OST has no
/// record of: moved into `to` (None: there's no Downloads folder),
/// owner-only, under a free name, so nothing typed there is lost with the
/// account's folder. Unchanged copies, OST's records and part files, an
/// app's lock files and links stay where they are. How many moved, and
/// whether any changed copy is left (one that couldn't be moved, or a
/// folder that couldn't be read).
pub fn rescue_edited_copies(dir: &Path, to: Option<&Path>) -> (usize, bool) {
    match std::fs::symlink_metadata(dir) {
        Ok(m) if m.file_type().is_dir() => {}
        Ok(_) => return (0, false),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return (0, false),
        Err(_) => return (0, true),
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return (0, true);
    };
    let (mut moved, mut left) = (0, false);
    for e in entries {
        let Ok(e) = e else {
            left = true;
            continue;
        };
        let Ok(t) = e.file_type() else {
            left = true;
            continue;
        };
        let name = e.file_name().to_string_lossy().into_owned();
        if t.is_dir() {
            let (m, l) = rescue_edited_copies(&e.path(), to);
            moved += m;
            left |= l;
            continue;
        }
        if !t.is_file()
            || crate::api::drive::is_copies_record(&name)
            || (name.starts_with(".ost-") && name.ends_with(".part"))
            || app_lock_file(&name)
            || crate::api::drive::copy_is_unchanged(dir, &name)
        {
            continue;
        }
        match to.map(|to| move_into(&e.path(), to, &name)) {
            Some(Ok(())) => moved += 1,
            Some(Err(e)) => {
                tracing::warn!("an edited copy couldn't be moved: {e}");
                left = true;
            }
            None => left = true,
        }
    }
    (moved, left)
}

/// The copies' folders of the account folder `root` ([`COPY_FOLDERS`]),
/// moved into a new owner-only folder beside it (`kept-<id>`), out of the
/// sign-out's way: its path. None when that failed (then any of them
/// still in `root` is there).
fn set_aside(root: &Path) -> Option<PathBuf> {
    let kept = new_kept_folder(root)?;
    let mut all = true;
    for kind in COPY_FOLDERS {
        let from = root.join(kind);
        // (Only a folder that surely isn't there, or isn't a folder, is
        // passed over: one that can't even be looked at may hold copies.)
        let moved = match std::fs::symlink_metadata(&from) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Ok(m) if !m.file_type().is_dir() => Ok(()),
            Ok(_) => std::fs::rename(&from, kept.join(kind)),
            Err(e) => Err(e),
        };
        if let Err(e) = moved {
            tracing::warn!("edited copies not set aside: {e}");
            all = false;
        }
    }
    all.then_some(kept)
}

/// A new owner-only folder beside the account folder `root`
/// (`kept-<id>`), which the start clean-up and later sign-outs never take:
/// for what couldn't be moved to Downloads and mustn't be lost.
pub fn new_kept_folder(root: &Path) -> Option<PathBuf> {
    let kept = root
        .parent()?
        .join(format!("{KEPT_PREFIX}{}", uuid::Uuid::new_v4().simple()));
    match private_fs::create_private_dir(&kept) {
        Ok(()) => Some(kept),
        Err(e) => {
            tracing::warn!("account files not set aside: {e}");
            None
        }
    }
}

/// Everything in the account folder `root` but the copies' folders goes.
fn keep_only_copies(root: &Path, deleting: &mut Deleting) {
    let Ok(entries) = std::fs::read_dir(root) else {
        return;
    };
    for e in entries.flatten() {
        let name = e.file_name();
        if COPY_FOLDERS.iter().any(|k| name == *k) {
            continue;
        }
        if e.file_type().is_ok_and(|t| t.is_dir()) {
            deleting.soon(&e.path());
        } else {
            private_fs::remove_file_inside(root, &e.path());
        }
    }
}

/// Move the file `from` into the folder `to` (made owner-only when
/// missing) as `name`, or `name (2)`... when that's taken: renamed, or
/// copied and then removed across file systems. Never over a file.
pub fn move_into(from: &Path, to: &Path, name: &str) -> std::io::Result<()> {
    if std::fs::symlink_metadata(to).is_err() {
        private_fs::create_private_dir(to)?;
    }
    if !std::fs::symlink_metadata(to)?.file_type().is_dir() {
        return Err(std::io::Error::other("not a folder"));
    }
    let (stem, ext) = match name.rsplit_once('.') {
        Some((s, e)) if !s.is_empty() => (s.to_string(), format!(".{e}")),
        _ => (name.to_string(), String::new()),
    };
    for i in 1..1000 {
        let n = if i == 1 {
            name.to_string()
        } else {
            format!("{stem} ({i}){ext}")
        };
        let target = to.join(&n);
        // (Made first, empty and new, so nothing already there is ever
        // replaced; then the file takes its place.)
        match private_fs::create_private_file(to, &n) {
            Ok(_) => {}
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
        return match std::fs::rename(from, &target) {
            Ok(()) => Ok(()),
            Err(_) => std::fs::copy(from, &target)
                .and_then(|_| std::fs::remove_file(from))
                .inspect_err(|_| {
                    let _ = std::fs::remove_file(&target);
                }),
        };
    }
    Err(std::io::Error::other("no free name"))
}

/// The name a folder being deleted gets beside its old place.
pub const GONE_PREFIX: &str = ".gone-";

/// Delete `dir` without making anyone wait for it: renamed beside itself
/// at once (`.gone-<id>`), then deleted on a thread of its own; one left
/// half-deleted by a quit goes at the desktop's next start. A
/// link is removed itself, never followed; when the rename fails it's
/// deleted here.
pub fn remove_soon(dir: &Path) -> Option<std::thread::JoinHandle<()>> {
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

/// What can be fetched again, kept where every profile shares it: gone
/// at a sign-out for all of them (another profile signed in fetches it
/// again: a picture's file looked for before it's used, a profile picture
/// remembered by name fetched again when its file is gone).
const SHARED_CACHE_FOLDERS: &[&str] = &[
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
    // Your organization's meeting theme pictures (video_effects.rs,
    // TASK-0780 on main), as its backgrounds above.
    "meeting-themes",
    // Files' listings (`drive_speed::DiskKept`, TASK-0511).
    "listings",
];

/// What can be fetched again goes, for every profile (the
/// shared caches), with this profile's tenant settings, people and hub
/// lists, and the list of downloads; the downloaded files themselves, in
/// Downloads, are never touched. Links are never followed. How many
/// folders and files went.
fn remove_fetchable(at: &Places, deleting: &mut Deleting) -> usize {
    let ost = at.cache.join("ost");
    let mut gone = 0;
    for f in SHARED_CACHE_FOLDERS {
        let d = ost.join(f);
        if std::fs::symlink_metadata(&d).is_ok() {
            deleting.soon(&d);
            gone += 1;
        }
    }
    let ecs =
        [false, true].map(|personal| crate::api::ecs::cache_name(at.profile.as_deref(), personal));
    for name in ecs.iter().map(String::as_str).chain(["link-apps-2.json"]) {
        gone += usize::from(private_fs::remove_file_inside(&ost, &ost.join(name)));
    }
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

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
#[path = "sign_out_tests.rs"]
mod tests;
