// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The core Backend's pure helpers, apart from its Qt glue
//! (backend_qobject.rs), so they're measured and unit-tested.

use super::{PhotoFetched, photo_dir, photo_store_lock};
use futures::FutureExt;
use futures::future::{BoxFuture, Shared, WeakShared};
use std::collections::HashMap;
use teams_cli::api;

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

/// How many times each group chat's picture was dropped (forget_photos):
/// its URL carries this, so a new picture loads anew although its file
/// keeps the chat's name (Qt's image cache keys by URL).
static CHAT_PICTURE_GEN: std::sync::Mutex<Option<std::collections::HashMap<String, u32>>> =
    std::sync::Mutex::new(None);

/// A group chat's picture dropped: its generation moves on.
pub(crate) fn bump_chat_picture_gen(chat: &str) {
    *CHAT_PICTURE_GEN
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get_or_insert_with(Default::default)
        .entry(chat.to_string())
        .or_default() += 1;
}

fn chat_picture_gen(chat: &str) -> u32 {
    CHAT_PICTURE_GEN
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .and_then(|m| m.get(chat).copied())
        .unwrap_or(0)
}

/// A group chat's picture fetch as it starts (TASK-0853): the chat and its
/// picture's generation, for [`chat_fetch_landed`] to check when it lands;
/// None for any other picture (nothing to check).
pub(crate) fn chat_fetch_start(
    owner: api::directory::PhotoOwner,
    oid: &str,
) -> Option<(String, u32)> {
    (owner == api::directory::PhotoOwner::Chat && !oid.ends_with(api::directory::MERGED_ONLY))
        .then(|| (oid.to_string(), chat_picture_gen(oid)))
}

/// Whether a fetched picture stands, for every fetch of one (an avatar's,
/// or a prefetch's): false when its group chat's picture was dropped while
/// it was on its way (forget_photos), when its files go, as they may show
/// the old picture, so no avatar takes them for fresh; else, after a fetch
/// that worked, the chat's note says which picture its file now shows.
pub(crate) fn chat_fetch_landed(started: Option<&(String, u32)>, key: &str, ok: bool) -> bool {
    chat_fetch_landed_in(photo_dir().as_deref(), started, key, ok)
}

/// [`chat_fetch_landed`] with the picture cache in `dir`.
fn chat_fetch_landed_in(
    dir: Option<&std::path::Path>,
    started: Option<&(String, u32)>,
    key: &str,
    ok: bool,
) -> bool {
    let Some((chat, gen0)) = started else {
        return true;
    };
    // (Under the picture's store lock: a stale file goes, or the note is
    // written, between stores, never in the middle of one.)
    let _one_at_a_time = photo_store_lock(key);
    if chat_picture_gen(chat) != *gen0 {
        if let Some(dir) = dir {
            let _ = std::fs::remove_file(dir.join(format!("{key}.jpg")));
            let _ = std::fs::remove_file(dir.join(format!("{key}.none")));
        }
        return false;
    }
    if ok && let Some(note) = chat_picture_note(chat) {
        // (An avatar's own fetch lands on the Qt thread: no wait for the
        // disk.)
        let _ = teams_cli::private_fs::write_private_cache(
            &note,
            api::thread_picture(chat).unwrap_or_default().as_bytes(),
        );
    }
    true
}

/// A group chat's picture URL with its generation mark ("#g{n}") once its
/// picture has been dropped; other pictures as they are.
pub(crate) fn with_picture_mark(id: &str, url: &str) -> String {
    let n = id.strip_prefix("chat:").map(chat_picture_gen).unwrap_or(0);
    if url.is_empty() || n == 0 {
        return url.to_string();
    }
    format!("{url}#g{n}")
}

/// The file noting which picture of its own a group chat's cached picture
/// shows (its thread's picture address, or empty for the merged one).
pub(crate) fn chat_picture_note(chat: &str) -> Option<std::path::PathBuf> {
    let h = chat.bytes().fold(0x811c9dc5u32, |h, b| {
        (h ^ b as u32).wrapping_mul(0x01000193)
    });
    Some(photo_dir()?.join(format!("chat-{h:08x}.pic")))
}

/// A picture's download, waited for by everyone who asked for the picture
/// while it was on its way; its error is everyone's too.
pub(crate) type PhotoDownload = Shared<PhotoDownloading>;
type PhotoDownloading = BoxFuture<'static, Result<PhotoFetched, std::sync::Arc<anyhow::Error>>>;

/// Downloads by sign-in session and the picture's name in the cache
/// (photo_key), each for as long as someone holds it.
type PhotoDownloads = HashMap<(u64, String), WeakShared<PhotoDownloading>>;

/// The downloads on their way.
static PHOTO_DOWNLOADS: std::sync::Mutex<Option<PhotoDownloads>> = std::sync::Mutex::new(None);

/// The download of the picture `key` that is on its way in this sign-in
/// session, else the one `start` makes. (A start's prefetch and the row's
/// avatar ask for the same picture: each asked the service, a group's for
/// its chat's thread as well.)
pub(crate) fn photo_download(
    session: u64,
    key: &str,
    start: impl FnOnce() -> PhotoDownloading,
) -> PhotoDownload {
    let mut downloads = PHOTO_DOWNLOADS.lock().unwrap_or_else(|e| e.into_inner());
    let downloads = downloads.get_or_insert_with(Default::default);
    downloads.retain(|_, d| d.upgrade().is_some());
    let at = (session, key.to_string());
    if let Some(on_its_way) = downloads.get(&at).and_then(WeakShared::upgrade) {
        return on_its_way;
    }
    let download = start().shared();
    if let Some(weak) = download.downgrade() {
        downloads.insert(at, weak);
    }
    download
}

/// Whether two pictures' names in the cache are of the same person, chat or
/// team (`<owner>-<id>-<name hash>`), whatever name each was asked with.
fn same_owner(a: &str, b: &str) -> bool {
    a.rsplit_once('-').map(|(owner, _)| owner) == b.rsplit_once('-').map(|(owner, _)| owner)
}

/// Whether a download of `key`'s owner's picture is on its way in this
/// sign-in session, or hasn't landed yet.
pub(crate) fn photo_on_its_way(session: u64, key: &str) -> bool {
    PHOTO_DOWNLOADS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .is_some_and(|m| {
            m.iter()
                .any(|((s, k), d)| *s == session && same_owner(k, key) && d.upgrade().is_some())
        })
}

/// `key`'s owner's picture was dropped: whoever asks from now on doesn't
/// join a download that may bring the old one.
pub(crate) fn forget_photo_downloads(key: &str) {
    if let Some(m) = PHOTO_DOWNLOADS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_mut()
    {
        m.retain(|(_, k), _| !same_owner(k, key));
    }
}

// One picture asked for by several at once is downloaded once; the picture
// of another sign-in, or one dropped meanwhile, isn't taken for it.
#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod photo_download_tests {
    use super::*;
    use futures::channel::oneshot;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn picture(url: &str) -> PhotoFetched {
        PhotoFetched {
            url: Some(url.to_string()),
            changed: true,
        }
    }

    /// A download that ends when the sender says how, counted as it starts.
    fn asked(
        started: &Arc<AtomicUsize>,
    ) -> (
        oneshot::Sender<anyhow::Result<PhotoFetched>>,
        impl FnOnce() -> PhotoDownloading + use<>,
    ) {
        let (end, ends) = oneshot::channel();
        let started = started.clone();
        (end, move || {
            started.fetch_add(1, Ordering::SeqCst);
            Box::pin(async move { ends.await.expect("ended").map_err(Arc::new) })
        })
    }

    #[test]
    fn a_picture_on_its_way_is_joined_until_it_has_landed() {
        let started = Arc::new(AtomicUsize::new(0));
        let key = "chat-joined-00000001";
        let (end, first) = asked(&started);
        let prefetch = photo_download(1, key, first);
        let (_unused, second) = asked(&started);
        let avatar = photo_download(1, key, second);
        assert_eq!(started.load(Ordering::SeqCst), 1);
        assert!(photo_on_its_way(1, "chat-joined-00000002"), "any name");
        assert!(!photo_on_its_way(2, key), "another sign-in's");
        assert!(!photo_on_its_way(1, "chat-other-00000001"));
        end.send(Ok(picture("a"))).unwrap();
        assert_eq!(
            futures::executor::block_on(avatar).unwrap(),
            picture("a"),
            "whoever joined can wait alone"
        );
        // (Not landed yet: the prefetch still holds it.)
        assert!(photo_on_its_way(1, key));
        assert_eq!(futures::executor::block_on(prefetch).unwrap(), picture("a"));
        assert!(!photo_on_its_way(1, key));
        let (_end, third) = asked(&started);
        let _later = photo_download(1, key, third);
        assert_eq!(started.load(Ordering::SeqCst), 2, "asked for again");
    }

    #[test]
    fn a_failed_download_fails_for_everyone_and_the_next_ask_tries_again() {
        let started = Arc::new(AtomicUsize::new(0));
        let key = "chat-failed-00000001";
        let (end, first) = asked(&started);
        let a = photo_download(1, key, first);
        let (_unused, second) = asked(&started);
        let b = photo_download(1, key, second);
        assert_eq!(started.load(Ordering::SeqCst), 1);
        end.send(Err(anyhow::anyhow!("no answer"))).unwrap();
        for d in [a, b] {
            let e = futures::executor::block_on(d).unwrap_err();
            assert_eq!(e.to_string(), "no answer");
        }
        let (_end, third) = asked(&started);
        let _again = photo_download(1, key, third);
        assert_eq!(started.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn another_sign_in_or_a_dropped_picture_downloads_its_own() {
        let started = Arc::new(AtomicUsize::new(0));
        let (key, other) = ("chat-dropped-00000001", "chat-kept-00000001");
        let (_a, first) = asked(&started);
        let _old = photo_download(1, key, first);
        let (_b, second) = asked(&started);
        let _theirs = photo_download(2, key, second);
        assert_eq!(started.load(Ordering::SeqCst), 2, "another sign-in");
        let (_c, third) = asked(&started);
        let _other = photo_download(1, other, third);
        // The chat's picture is dropped, asked with whatever name.
        forget_photo_downloads("chat-dropped-00000002");
        assert!(!photo_on_its_way(1, key) && !photo_on_its_way(2, key));
        assert!(photo_on_its_way(1, other), "another chat's goes on");
        let (end, fourth) = asked(&started);
        let new = photo_download(1, key, fourth);
        assert_eq!(started.load(Ordering::SeqCst), 4, "not the old one");
        let (_e, fifth) = asked(&started);
        let joined = photo_download(1, key, fifth);
        assert_eq!(started.load(Ordering::SeqCst), 4, "the new one is joined");
        end.send(Ok(picture("new"))).unwrap();
        drop(new);
        assert_eq!(futures::executor::block_on(joined).unwrap(), picture("new"));
    }
}

// A group chat's picture fetched while the chat's picture was dropped (an
// avatar's fetch or a prefetch, TASK-0853 / Codex on #703) doesn't stand:
// its file goes, so no avatar takes the old picture for a fresh one.
#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod chat_fetch_tests {
    use super::*;

    #[test]
    fn a_picture_dropped_while_on_its_way_goes() {
        let dir = std::env::temp_dir().join(format!("ost-chat-fetch-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let chat = "19:chat-fetch-test@thread.v2";
        let started = chat_fetch_start(api::directory::PhotoOwner::Chat, chat);
        assert!(started.is_some());
        std::fs::write(dir.join("k.jpg"), b"old").unwrap();
        // the generation as it was: it stands, the file stays
        assert!(chat_fetch_landed_in(
            Some(&dir),
            started.as_ref(),
            "k",
            false
        ));
        assert!(dir.join("k.jpg").exists());
        // dropped meanwhile: it goes, with its file
        bump_chat_picture_gen(chat);
        assert!(!chat_fetch_landed_in(
            Some(&dir),
            started.as_ref(),
            "k",
            true
        ));
        assert!(!dir.join("k.jpg").exists());
        // a person's picture: nothing to check
        assert!(chat_fetch_start(api::directory::PhotoOwner::User, "abc").is_none());
        // and a landing waits for a store of its picture under way
        let held = photo_store_lock("k2");
        let started2 = started.clone();
        let (dir2, done) = (
            dir.clone(),
            std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
        );
        let worker = {
            let done = done.clone();
            std::thread::spawn(move || {
                let r = chat_fetch_landed_in(Some(&dir2), started2.as_ref(), "k2", false);
                done.store(true, std::sync::atomic::Ordering::SeqCst);
                r
            })
        };
        std::thread::sleep(std::time::Duration::from_millis(200));
        assert!(
            !done.load(std::sync::atomic::Ordering::SeqCst),
            "the landing waits for the store"
        );
        drop(held);
        assert!(!worker.join().unwrap());
        assert!(chat_fetch_landed_in(Some(&dir), None, "k", true));
        let _ = std::fs::remove_dir(&dir);
    }

    /// A dropped picture's URL changes each time, so the new one loads
    /// although its file keeps the name; any other URL is as it was.
    #[test]
    fn a_dropped_picture_has_a_new_mark() {
        let (id, url) = ("chat:19:picture-mark-test@thread.v2", "file:///p/k.jpg");
        assert_eq!(with_picture_mark(id, url), url);
        for n in 1..=2 {
            bump_chat_picture_gen(&id["chat:".len()..]);
            assert_eq!(with_picture_mark(id, url), format!("{url}#g{n}"));
        }
        assert_eq!(with_picture_mark(id, ""), "");
        assert_eq!(with_picture_mark("8:orgid:a", url), url);
    }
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
