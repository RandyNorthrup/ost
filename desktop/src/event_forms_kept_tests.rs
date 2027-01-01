// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! An event's form kept over a refused sign-in (event_forms_kept.rs,
//! TASK-1245): given back once, to its own account only.

use super::*;

const A: &str = "8:orgid:0a0a0a0a-0000-4000-8000-00000000000a";
const B: &str = "8:orgid:0b0b0b0b-0000-4000-8000-00000000000b";

/// An empty folder of its own, and the file in it.
fn folder(test: &str) -> (std::path::PathBuf, std::path::PathBuf) {
    let dir = std::env::temp_dir().join(format!("ost-event-forms-{test}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(format!("{}.json", STEM.stem()));
    (dir, path)
}

#[test]
fn a_kept_form_comes_back_once_to_its_account() {
    let (dir, path) = folder("back");
    keep(&path, A, "webinar", "first").unwrap();
    keep(&path, A, "townhall", "hall").unwrap();
    keep(&path, A, "webinar", "as typed last").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&path).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600, "nobody else reads it");
    }
    // Not known who is signed in yet: it waits.
    assert!(take(&path, None).is_empty());
    assert!(take(&path, Some(" ")).is_empty());
    assert!(path.exists());
    let forms = take(&path, Some(&A.to_uppercase()));
    assert_eq!(
        forms,
        BTreeMap::from([
            ("townhall".to_string(), "hall".to_string()),
            ("webinar".to_string(), "as typed last".to_string()),
        ])
    );
    assert!(!path.exists());
    assert!(take(&path, Some(A)).is_empty(), "once");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn another_account_never_gets_it() {
    let (dir, path) = folder("other");
    keep(&path, A, "webinar", "A's words").unwrap();
    assert!(take(&path, Some(B)).is_empty());
    assert!(!path.exists(), "and it's gone");
    // Nor do B's own forms go beside A's.
    keep(&path, A, "webinar", "A's words").unwrap();
    keep(&path, B, "townhall", "B's words").unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(!text.contains("A's words"), "{text}");
    assert_eq!(
        take(&path, Some(B)),
        BTreeMap::from([("townhall".to_string(), "B's words".to_string())])
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Whose it is isn't known, or the file can't be written: an error, which
/// the sign-in page then tells once.
#[test]
fn a_form_that_cant_be_kept_is_said_to_be_lost() {
    let (dir, path) = folder("lost");
    assert!(keep(&path, " ", "webinar", "x").is_err());
    assert!(!path.exists());
    std::fs::create_dir_all(&path).unwrap();
    assert!(keep(&path, A, "webinar", "x").is_err());
    assert!(!take_lost());
    lost();
    assert!(take_lost());
    assert!(!take_lost(), "once");
    std::fs::remove_dir_all(&dir).unwrap();
}
