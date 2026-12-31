// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Older files made private, failed writes cleaned up, locks that can't be
//! taken, the environment's folders, and the names and folders OST refuses
//! to write in.

use super::*;
use std::os::unix::fs::PermissionsExt;

fn scratch(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("ost-private-fs-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn mode(p: &Path) -> u32 {
    std::fs::metadata(p).unwrap().permissions().mode() & 0o777
}

#[test]
fn an_older_shared_file_is_made_owner_only() {
    let d = scratch("make");
    let f = d.join("settings.json");
    std::fs::write(&f, b"{}").unwrap();
    std::fs::set_permissions(&f, std::fs::Permissions::from_mode(0o644)).unwrap();
    make_private(&f);
    assert_eq!(mode(&f), 0o600);
    // Already private, a folder, or nothing there: left as it is.
    std::fs::set_permissions(&f, std::fs::Permissions::from_mode(0o400)).unwrap();
    make_private(&f);
    assert_eq!(mode(&f), 0o400);
    std::fs::set_permissions(&d, std::fs::Permissions::from_mode(0o755)).unwrap();
    make_private(&d);
    assert_eq!(mode(&d), 0o755);
    make_private(&d.join("absent"));
    std::fs::remove_dir_all(&d).unwrap();
}

#[test]
fn a_failed_write_leaves_no_temporary_file() {
    let d = scratch("fail");
    // The target is a folder with something in it: the rename fails.
    let target = d.join("taken");
    std::fs::create_dir(&target).unwrap();
    std::fs::write(target.join("inside"), b"x").unwrap();
    assert!(write_private(&target, b"new").is_err());
    let left: Vec<_> = std::fs::read_dir(&d)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    assert_eq!(left, ["taken"], "the temporary file is removed");
    std::fs::remove_dir_all(&d).unwrap();
}

#[test]
fn writing_makes_missing_folders_owner_only() {
    let d = scratch("deep");
    let f = d.join("a").join("b").join("f.txt");
    write_private(&f, b"hi").unwrap();
    assert_eq!(std::fs::read(&f).unwrap(), b"hi");
    assert_eq!(mode(&d.join("a")), 0o700);
    assert_eq!(mode(&d.join("a").join("b")), 0o700);
    assert_eq!(mode(&f), 0o600);
    // An existing shared folder is made owner-only.
    std::fs::set_permissions(d.join("a"), std::fs::Permissions::from_mode(0o755)).unwrap();
    create_private_dir(&d.join("a")).unwrap();
    assert_eq!(mode(&d.join("a")), 0o700);
    std::fs::remove_dir_all(&d).unwrap();
}

#[test]
fn a_lock_where_no_folder_can_be_made_is_none() {
    let d = scratch("lock");
    std::fs::write(d.join("file"), b"").unwrap();
    // Its folder would be under a file.
    assert!(FileLock::exclusive(&d.join("file").join("x.json")).is_none());
    // A lock in a new folder makes the folder.
    let lock = FileLock::exclusive(&d.join("new").join("x.json"));
    assert!(lock.is_some());
    assert!(d.join("new").join(".x.json.lock").exists());
    drop(lock);
    // The lock file can't be opened (a folder is in its place).
    std::fs::create_dir(d.join(".y.json.lock")).unwrap();
    assert!(FileLock::exclusive(&d.join("y.json")).is_none());
    std::fs::remove_dir_all(&d).unwrap();
}

#[test]
fn the_folders_follow_the_environment() {
    let env = |n: &str| match n {
        "XDG_STATE_HOME" => Some(std::ffi::OsString::from("/state")),
        "XDG_RUNTIME_DIR" => Some(std::ffi::OsString::from("/run/user/7")),
        _ => None,
    };
    assert_eq!(state_dir_from(&env), Some(PathBuf::from("/state/ost")));
    assert_eq!(
        runtime_dir_from(&env),
        Some(PathBuf::from("/run/user/7/ost"))
    );
    // This process's own: wherever its environment points, never /tmp.
    if let Some(s) = state_dir() {
        assert!(s.ends_with("ost"), "{}", s.display());
    }
    if let Some(r) = runtime_dir() {
        assert!(!r.starts_with("/tmp"), "{}", r.display());
    }
}

/// Each error's kind and words: some refusals share their kind with what the
/// system would say a step later.
fn refused<T>(r: std::io::Result<T>) -> (std::io::ErrorKind, String) {
    let e = r.err().expect("refused");
    (e.kind(), e.to_string())
}

#[test]
fn a_folder_name_that_leads_elsewhere_is_refused_and_changes_nothing() {
    use std::io::ErrorKind::InvalidInput;
    let d = scratch("names");
    let base = d.join("base");
    std::fs::create_dir_all(base.join("a")).unwrap();
    // (Open to others: a name let through would close the folder it opens.)
    for p in [&d, &base, &base.join("a")] {
        std::fs::set_permissions(p, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    for name in ["", ".", "..", "a/b"] {
        for r in [
            private_dirs_below(&base, &[name]),
            private_dirs_below_own_link(&base, &[name]),
            private_dirs_below(&base, &["ok", name]),
        ] {
            assert_eq!(
                refused(r),
                (InvalidInput, "bad folder name".into()),
                "{name:?}"
            );
        }
    }
    // Cut short at its NUL it would name `a`.
    assert_eq!(
        refused(private_dirs_below(&base, &["a\0b"])),
        (InvalidInput, "NUL in path".into())
    );
    assert!(!base.join("a").join("b").exists());
    for p in [&d, &base, &base.join("a")] {
        assert_eq!(mode(p), 0o755, "{}", p.display());
    }
    // An account's folder without a name, or for a profile whose name leads
    // elsewhere: refused before any is made.
    assert_eq!(
        refused(account_dir_in(&base, None, "")),
        (InvalidInput, "bad folder name".into())
    );
    assert_eq!(
        refused(account_dir_in(&base, Some("../x"), "pasted")),
        (InvalidInput, "bad profile name".into())
    );
    assert!(!base.join("ost").exists());
    std::fs::remove_dir_all(&d).unwrap();
}

#[test]
fn a_folder_of_someone_elses_is_refused_and_keeps_its_rights() {
    let d = scratch("theirs");
    // SAFETY: getuid has no preconditions.
    let root = unsafe { libc::getuid() } == 0;
    // Root (CI's container) gives a folder away. Never `/usr` there: it is
    // root's own, and would be closed to everybody else.
    let (base, name) = if root {
        let theirs = d.join("theirs");
        std::fs::create_dir(&theirs).unwrap();
        std::fs::set_permissions(&theirs, std::fs::Permissions::from_mode(0o755)).unwrap();
        std::os::unix::fs::chown(&theirs, Some(65534), None).unwrap();
        (d.clone(), "theirs")
    } else {
        (PathBuf::from("/"), "usr")
    };
    let before = mode(&base.join(name));
    assert_eq!(
        refused(private_dirs_below(&base, &[name])),
        (
            std::io::ErrorKind::PermissionDenied,
            "folder isn't ours".into()
        )
    );
    assert_eq!(mode(&base.join(name)), before);
    std::fs::remove_dir_all(&d).unwrap();
}

/// Why it can't be made, not that it is missing (what opening it would say).
/// In the terminals' folder nobody can make one, root neither.
#[cfg(target_os = "linux")]
#[test]
fn a_folder_that_cant_be_made_says_why() {
    let base = Path::new("/dev/pts");
    assert!(base.is_dir());
    let (kind, _) = refused(private_dirs_below(base, &["ost-test"]));
    assert_eq!(kind, std::io::ErrorKind::PermissionDenied);
}

#[test]
fn a_file_name_that_names_no_file_is_refused() {
    let d = scratch("file-names");
    for name in ["", ".", "..", "sub/x"] {
        assert_eq!(
            refused(create_private_file(&d, name)),
            (
                std::io::ErrorKind::InvalidInput,
                "bad file name".to_string()
            ),
            "{name:?}"
        );
    }
    assert_eq!(std::fs::read_dir(&d).unwrap().count(), 0);
    std::fs::remove_dir_all(&d).unwrap();
}

#[test]
fn a_folder_that_isnt_removed_is_told() {
    let d = scratch("not-removed");
    let file = d.join("file");
    std::fs::write(&file, b"keep").unwrap();
    // Nothing there is fine; not being able to look isn't.
    remove_private_dir(&d.join("none")).unwrap();
    assert!(remove_private_dir(&file.join("below")).is_err());
    // A file in the folder's place stays.
    assert!(remove_private_dir(&file).is_err());
    assert_eq!(std::fs::read(&file).unwrap(), b"keep");
    std::fs::remove_dir_all(&d).unwrap();
}
