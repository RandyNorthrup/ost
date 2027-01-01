// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

use super::*;

/// A device two accounts are signed in on: the first account's profile and
/// "work2", each with every kind of file a sign-out removes.
struct Device {
    dir: PathBuf,
}

impl Device {
    fn new(tag: &str) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "ost-sign-out-{tag}-{}-{}",
            std::process::id(),
            uuid::Uuid::new_v4().simple()
        ));
        let d = Self { dir };
        for profile in [None, Some("work2")] {
            for f in d.own_files(profile) {
                std::fs::create_dir_all(f.parent().unwrap()).unwrap();
                std::fs::write(&f, b"{}").unwrap();
            }
        }
        d
    }

    fn places(&self, profile: Option<&str>) -> Places {
        let leaf = profile.map_or("first".to_string(), |p| format!("p-{p}"));
        let config = self.dir.join("config");
        Places {
            cache: self.dir.join("cache"),
            state: Some(self.dir.join("state")),
            config: Some(profile.map_or(config.clone(), |p| config.join("profiles").join(p))),
            root: Some(self.dir.join("cache/ost/accounts").join(&leaf)),
            runtime: Some(self.dir.join("run/accounts").join(&leaf)),
            profile: profile.map(str::to_string),
        }
    }

    /// The files that are `profile`'s alone.
    fn own_files(&self, profile: Option<&str>) -> Vec<PathBuf> {
        let at = self.places(profile);
        let suffix = profile.map(|p| format!("-{p}")).unwrap_or_default();
        let ost = at.cache.join("ost");
        let (root, config) = (at.root.unwrap(), at.config.unwrap());
        let mut files = vec![
            ost.join(format!("timelines{suffix}/x/t.json")),
            ost.join(format!("timelines{suffix}.aside/x/t.json")),
            ost.join(format!("fun-media{suffix}/a.gif")),
            ost.join(crate::api::ecs::cache_name(profile, false)),
            root.join("pasted/p.png"),
            root.join("recordings/recording-1.mp4"),
            at.runtime.unwrap().join("voicemail/v.wav"),
            config.join("hub.json"),
            config.join("topn-people.json"),
        ];
        files.extend(
            crate::profile_state::ALL
                .iter()
                .map(|&f| crate::profile_state::path(&self.dir.join("state"), f, profile)),
        );
        files
    }
}

impl Drop for Device {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// One profile signs out: every file of its own goes, its account folder
/// with them, and every one of the other profile's stays. Then the other
/// one; again, with nothing left, is fine.
#[test]
fn a_sign_out_removes_one_profiles_files_and_folder_only() {
    let d = Device::new("two");
    let (first, work) = (d.places(None), d.places(Some("work2")));
    remove_account(&work, None).deleting.wait();
    for f in d.own_files(Some("work2")) {
        assert!(!f.exists(), "{} goes", f.display());
    }
    assert!(!work.root.as_ref().unwrap().exists());
    assert!(!work.runtime.as_ref().unwrap().exists());
    for f in d.own_files(None) {
        assert!(f.exists(), "{} stays", f.display());
    }

    remove_account(&first, None).deleting.wait();
    for f in d.own_files(None) {
        assert!(!f.exists(), "{} goes", f.display());
    }
    let removed = remove_account(&first, None);
    assert_eq!(removed.rescue, Rescue::default());
    // (Nothing half deleted is left behind once waited for.)
    removed.deleting.wait();
    let left = std::fs::read_dir(d.dir.join("cache/ost/accounts"))
        .unwrap()
        .count();
    assert_eq!(left, 0);
}

/// A sign-out looks in OST's own folders, for this process's profile.
#[test]
fn the_places_are_this_profiles() {
    let home = private_fs::test_home::TestHome::new("sign-out-places");
    home.profile(Some("work2"));
    let at = Places::here().unwrap();
    let in_home = |sub: &str| Some(home.path().join(sub));
    assert_eq!(Some(at.cache), in_home("cache"));
    assert_eq!(at.state, in_home("state/ost"));
    assert_eq!(at.root, in_home("cache/ost/accounts/p-work2"));
    assert_eq!(at.runtime, private_fs::account_runtime_root());
    assert!(at.runtime.unwrap().starts_with(home.path().join("run")));
    assert_eq!(at.profile.as_deref(), Some("work2"));
}

/// Another account signed in to the profile: what it kept goes, but the
/// state files, which are the new account's by then, stay.
#[test]
fn another_accounts_sign_in_keeps_the_state_files() {
    let d = Device::new("another");
    let at = d.places(None);
    let state = at.state.clone().unwrap();
    remove_account_content(&at, None).deleting.wait();
    for f in d.own_files(None) {
        assert_eq!(f.exists(), f.starts_with(&state), "{}", f.display());
    }
}

/// What every profile shares and can be fetched again goes too; a link in
/// its place goes itself, what it points to stays. A document edited in
/// its app is moved to Downloads.
#[test]
fn shared_pictures_go_and_an_edited_document_is_moved() {
    let d = Device::new("shared");
    let at = d.places(Some("work2"));
    let ost = at.cache.join("ost");
    let theirs = d.dir.join("theirs");
    for dir in [&ost.join("images"), &ost.join("listings"), &theirs] {
        std::fs::create_dir_all(dir).unwrap();
        std::fs::write(dir.join("a.jpg"), b"x").unwrap();
    }
    std::os::unix::fs::symlink(&theirs, ost.join("thumbs")).unwrap();
    let open = at.root.as_ref().unwrap().join("open/01A");
    std::fs::create_dir_all(&open).unwrap();
    std::fs::write(open.join("Plan.docx"), b"as fetched").unwrap();
    crate::api::drive::record_copy(&open, "Plan.docx");
    std::fs::write(open.join("Plan.docx"), b"my edits").unwrap();
    let downloads = d.dir.join("Downloads");
    std::fs::create_dir_all(&downloads).unwrap();

    let removed = remove_account(&at, Some(&downloads));
    assert_eq!(
        removed.rescue,
        Rescue {
            moved: 1,
            kept_in: None
        }
    );
    removed.deleting.wait();
    assert!(!ost.join("images").exists() && !ost.join("listings").exists());
    assert!(ost.join("thumbs").symlink_metadata().is_err());
    assert!(theirs.join("a.jpg").exists());
    assert_eq!(
        std::fs::read(downloads.join(EDITED_COPIES).join("Plan.docx")).unwrap(),
        b"my edits"
    );
}

/// Both sign-outs go through [`remove_account`]: neither names a file of
/// its own.
#[test]
fn both_sign_outs_use_the_one_function() {
    let body = |src: &'static str, name: &str| -> &'static str {
        let f = &src[src.find(name).unwrap_or_else(|| panic!("no {name}"))..];
        &f[..f.find("\n}\n").unwrap()]
    };
    let backend = include_str!("../desktop/src/backend.rs");
    let desktop = body(backend, "fn remove_account_at(");
    let sign_out = body(backend, "fn remove_profile_state_files() {");
    assert_eq!(sign_out.matches("remove_account_at(").count(), 1);
    assert!(!sign_out.contains(".json") && !sign_out.contains("remove_dir"));
    let cli = body(
        include_str!("auth/oauth.rs"),
        "pub async fn logout() -> Result<()> {",
    );
    for (f, what) in [(desktop, "the desktop's"), (cli, "teams-cli's")] {
        assert_eq!(f.matches("sign_out::remove_account(").count(), 1, "{what}");
        assert!(!f.contains(".json") && !f.contains("remove_dir"), "{what}");
    }
}
