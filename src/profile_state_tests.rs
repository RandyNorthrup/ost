// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

use super::*;

/// Every file is on the list once (a new one that isn't fails to build
/// here: the match names each).
#[test]
fn every_file_is_listed_once() {
    let at = |f: File| match f {
        File::Outbox => 0,
        File::Drafts => 1,
        File::ChatRequests => 2,
        File::Account => 3,
        File::ScheduledCancels => 4,
        File::MeetingMasks => 5,
        File::EventForms => 6,
        File::Held => 7,
        File::UserActions => 8,
        File::DraftDeletes => 9,
        File::MissedChannels => 10,
    };
    for (i, &f) in ALL.iter().enumerate() {
        assert_eq!(at(f), i, "{f:?}");
    }
    let mut stems: Vec<_> = ALL.iter().map(|f| f.stem()).collect();
    stems.sort_unstable();
    stems.dedup();
    assert_eq!(stems.len(), ALL.len(), "{stems:?}");
}

/// A sign-out removes this profile's files, every one on the list,
/// meeting-masks with its hidden people's real names among them, keeps
/// another profile's (also one whose name ends in "-<this profile>"), and
/// doesn't mind ones that aren't there.
#[test]
fn a_sign_out_removes_every_listed_file_of_this_profile_only() {
    let dir = std::env::temp_dir().join(format!("ost-profile-state-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for p in [None, Some("work2"), Some("x-work2")] {
        for &f in ALL {
            std::fs::write(path(&dir, f, p), "{}").unwrap();
        }
    }
    let there = |f: File, p: Option<&str>| path(&dir, f, p).exists();
    // What a write of the masks that was cut short left, each profile's.
    let cut_short = ["-work2", "", "-x-work2"]
        .map(|p| dir.join(format!(".meeting-masks{p}.json.4711.0a1b2c.tmp")));
    for f in &cut_short {
        std::fs::write(f, "{}").unwrap();
    }
    let left = || cut_short.each_ref().map(|f| f.exists());

    remove_signed_out(&dir, Some("work2"));
    for &f in ALL {
        assert!(!there(f, Some("work2")), "work2: {} goes", f.stem());
        assert!(there(f, None), "the first account's {} stays", f.stem());
        assert!(there(f, Some("x-work2")), "x-work2's {} stays", f.stem());
    }
    assert!(!dir.join("meeting-masks-work2.json").exists());
    assert_eq!(left(), [false, true, true], "work2's cut short goes too");

    remove_signed_out(&dir, None);
    for &f in ALL {
        assert!(!there(f, None), "the first account: {} goes", f.stem());
    }
    assert_eq!(left(), [false, false, true]);
    // Again, with nothing left: no harm.
    remove_signed_out(&dir, None);
    assert_eq!(
        std::fs::read_dir(&dir).unwrap().count(),
        ALL.len() + 1,
        "only x-work2's are left"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

/// The per-profile file names the code builds (a `format!` whose text ends
/// in ".json" or ".log" and puts the profile in: `{p}`, `{profile}` or
/// `{suffix}`), outside this file and tests: each is a [`File`]'s or on
/// [`KEPT_AT_SIGN_OUT`], so a new per-profile file can't be left out of the
/// sign-outs unnoticed (TASK-1222).
#[test]
fn every_per_profile_file_the_code_names_is_on_the_list() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut found = Vec::new();
    for dir in ["src", "desktop/src"] {
        names_in(&root.join(dir), &mut found);
    }
    assert!(
        found.iter().any(|(_, n)| n.starts_with("ost-desktop-")),
        "the scan finds the log's name: {found:?}"
    );
    let stems: Vec<_> = ALL.iter().map(|f| format!("{}-", f.stem())).collect();
    for (file, name) in &found {
        let start = &name[..name.find('{').unwrap_or(name.len())];
        assert!(
            stems.iter().any(|s| s == start) || KEPT_AT_SIGN_OUT.iter().any(|(k, _)| *k == start),
            "{file}: \"{name}\" is a per-profile file on neither list (profile_state)"
        );
    }
}

/// [`every_per_profile_file_the_code_names_is_on_the_list`]'s names in the
/// code under `dir` (not the `_tests.rs` files, not this module).
fn names_in(dir: &std::path::Path, found: &mut Vec<(String, String)>) {
    let mut entries: Vec<_> = std::fs::read_dir(dir).unwrap().flatten().collect();
    entries.sort_by_key(|e| e.path());
    for e in entries {
        let p = e.path();
        if p.is_dir() {
            names_in(&p, found);
            continue;
        }
        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or_default();
        if !name.ends_with(".rs")
            || name.ends_with("_tests.rs")
            || name.starts_with("profile_state")
        {
            continue;
        }
        let text = std::fs::read_to_string(&p).unwrap();
        for (i, _) in text.match_indices("format!(\"") {
            let lit = &text[i + 9..];
            let Some(end) = lit.find('"') else { continue };
            let lit = &lit[..end];
            let per_profile = ["{p}", "{profile}", "{suffix}", "{p:"]
                .iter()
                .any(|h| lit.contains(h));
            if per_profile && (lit.ends_with(".json") || lit.ends_with(".log")) {
                found.push((p.display().to_string(), lit.to_string()));
            }
        }
    }
}
