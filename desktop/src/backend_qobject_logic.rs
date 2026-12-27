// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The core Backend's pure helpers, apart from its Qt glue
//! (backend_qobject.rs), so they're measured and unit-tested.

use std::collections::HashMap;

/// A remembered `file://` URL whose file is gone (another profile's
/// sign-out removed the shared caches): to be fetched again. A cached
/// picture's URL ends in `#<write time>` (photo_url, TASK-0853): the file is
/// the part before that mark. A path whose own name holds a '#' (an URL
/// without a mark) still counts as there; it costs a second look only when
/// the first finds nothing.
fn file_url_gone(url: Option<&str>) -> bool {
    let Some(path) = url.and_then(|u| u.strip_prefix("file://")) else {
        return false;
    };
    let file = path.rsplit_once('#').map_or(path, |(file, _)| file);
    !std::path::Path::new(file).exists()
        && (file.len() == path.len() || !std::path::Path::new(path).exists())
}

/// The URL remembered for `key`, while its file is there; one whose file is
/// gone is forgotten (None), so the caller fetches it again (TASK-0995).
pub(crate) fn remembered_url(
    known: &mut HashMap<String, Option<String>>,
    key: &str,
) -> Option<Option<String>> {
    let url = known.get(key)?;
    if file_url_gone(url.as_deref()) {
        known.remove(key);
        return None;
    }
    Some(url.clone())
}

/// A sign-in page's address without its query or fragment (for the log).
pub(crate) fn sign_in_page_address(url: &str) -> &str {
    url.split(['?', '#']).next().unwrap_or_default()
}

// A remembered picture or thumbnail whose file another profile's sign-out
// removed is fetched again (TASK-0995); one whose file is there, its URL
// marked with the write time as main's photo_url makes it (TASK-0853), is
// answered from memory (the merge-back of 0.6.3 counted every marked one as
// gone).
#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod file_url_gone_tests {
    use super::{file_url_gone, remembered_url};
    use std::collections::HashMap;

    struct Dir(std::path::PathBuf);
    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    fn dir(name: &str) -> Dir {
        let d =
            std::env::temp_dir().join(format!("ost-file-url-gone-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        Dir(d)
    }

    #[test]
    fn a_marked_url_is_there_while_its_file_is() {
        let d = dir("marked");
        let jpg = d.0.join("abc.jpg");
        std::fs::write(&jpg, b"x").unwrap();
        let url = format!("file://{}#1797000000000", jpg.display());
        assert!(!file_url_gone(Some(&url)));
        std::fs::remove_file(&jpg).unwrap();
        assert!(file_url_gone(Some(&url)));
    }

    #[test]
    fn an_unmarked_url_is_there_while_its_file_is() {
        let d = dir("unmarked");
        let png = d.0.join("thumb.png");
        std::fs::write(&png, b"x").unwrap();
        let url = format!("file://{}", png.display());
        assert!(!file_url_gone(Some(&url)));
        std::fs::remove_file(&png).unwrap();
        assert!(file_url_gone(Some(&url)));
    }

    #[test]
    fn a_hash_in_the_files_own_name_isnt_a_mark() {
        let d = dir("hash");
        let named = d.0.join("C#notes.png");
        std::fs::write(&named, b"x").unwrap();
        let url = format!("file://{}", named.display());
        assert!(!file_url_gone(Some(&url)));
        // and with a mark after it
        assert!(!file_url_gone(Some(&format!("{url}#5"))));
        std::fs::remove_file(&named).unwrap();
        assert!(file_url_gone(Some(&url)));
    }

    #[test]
    fn nothing_or_no_file_url_is_never_gone() {
        assert!(!file_url_gone(None));
        assert!(!file_url_gone(Some("")));
        assert!(!file_url_gone(Some("https://example.com/a.png#1")));
        assert!(!file_url_gone(Some("image://fluent/person")));
    }

    #[test]
    fn a_marked_picture_is_answered_from_memory_until_its_file_goes() {
        let d = dir("memory");
        let jpg = d.0.join("8_orgid_x.jpg");
        std::fs::write(&jpg, b"x").unwrap();
        let url = format!("file://{}#1797000000000", jpg.display());
        let mut known = HashMap::from([("8:orgid:x\u{1f}Ann".to_string(), Some(url.clone()))]);
        let key = "8:orgid:x\u{1f}Ann";
        // asked twice: both from memory, the entry kept
        assert_eq!(remembered_url(&mut known, key), Some(Some(url.clone())));
        assert_eq!(remembered_url(&mut known, key), Some(Some(url.clone())));
        assert!(known.contains_key(key));
        // a remembered "no picture" stays too
        known.insert("none".into(), None);
        assert_eq!(remembered_url(&mut known, "none"), Some(None));
        // its file gone: forgotten, to be fetched again
        std::fs::remove_file(&jpg).unwrap();
        assert_eq!(remembered_url(&mut known, key), None);
        assert!(!known.contains_key(key));
        assert_eq!(remembered_url(&mut known, "never-asked"), None);
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod sign_in_page_address_tests {
    #[test]
    fn keeps_the_host_and_path_only() {
        assert_eq!(
            super::sign_in_page_address(
                "https://login.microsoftonline.com/common/oauth2/v2.0/authorize?client_id=x&login_hint=a%40b.c#frag"
            ),
            "https://login.microsoftonline.com/common/oauth2/v2.0/authorize"
        );
        assert_eq!(
            super::sign_in_page_address("https://login.microsoft.com/x/fido/get"),
            "https://login.microsoft.com/x/fido/get"
        );
        assert_eq!(super::sign_in_page_address("about:blank"), "about:blank");
    }
}
