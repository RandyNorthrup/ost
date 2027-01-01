// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

use super::*;

const NOW: i64 = 1_800_000_000_000;

fn one(id: &str, at_ms: i64, text: &str) -> Kept {
    Kept {
        id: id.into(),
        chat: "19:sent@thread.v2".into(),
        account: "8:orgid:aaaa".into(),
        at_ms,
        text: text_mark(text),
    }
}

/// Kept from the send until it's answered, over a restart: by id, without its
/// words, and gone from the disk with the last of them, at a sign-out or once
/// too old. Kept again with the same text there, it is as old as it was; with
/// another, as the later send.
#[test]
fn a_draft_to_delete_is_kept_until_it_is_answered() {
    let _one = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let dir = std::env::temp_dir().join(format!("ost-draft-deletes-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("draft-deletes.json");
    let again = || open(Some(path.clone()), NOW);
    assert_eq!(again(), []);
    let (a, b) = (
        one("7", NOW - 50, "<p>secret words</p>"),
        one("8", NOW - 40, "b"),
    );
    add(a.clone());
    add(b.clone());
    let disk = std::fs::read_to_string(&path).unwrap();
    assert!(disk.contains("\"7\"") && !disk.contains("secret"), "{disk}");
    assert_eq!(again(), [a.clone(), b.clone()]);
    add(Kept {
        at_ms: NOW - 10,
        ..a.clone()
    });
    assert_eq!(again(), [b.clone(), a.clone()], "the same text: as old");
    let later = one("7", NOW - 10, "<p>other words</p>");
    add(later.clone());
    assert_eq!(again(), [b.clone(), later], "another text: its own time");
    forget("7");
    forget("5");
    assert_eq!(again(), [b]);
    forget("8");
    assert!(!path.exists(), "the last one took the file along");
    add(a.clone());
    clear();
    assert!(!path.exists() && kept().is_empty(), "a sign-out");
    // A month old: not deleted any more.
    add(one("7", NOW - KEEP_MS, "a"));
    add(one("8", NOW - KEEP_MS + 1, "b"));
    assert_eq!(again().into_iter().map(|k| k.id).collect::<Vec<_>>(), ["8"]);
    // A file that can't be read is none.
    std::fs::write(&path, "[{").unwrap();
    assert_eq!(again(), []);
    open(None, NOW);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A list's decision: what was sent here goes, whatever the two clocks say;
/// a text another device wrote in it since the send is that device's.
#[test]
fn a_list_deletes_what_was_sent_here_and_no_other_text() {
    let sent = one("7", 100, "<p>on  my way</p>");
    let unknown = Kept {
        text: String::new(),
        ..sent.clone()
    };
    let there = |id: &str, time_ms: i64, content: &str| Roamed {
        id: id.into(),
        chat: sent.chat.clone(),
        reply_to: String::new(),
        client_message_id: String::new(),
        content: content.into(),
        mentions: String::new(),
        time_ms,
        deleted: content.is_empty(),
    };
    for (name, k, list, want) in [
        (
            "as sent",
            &sent,
            there("7", 90, "<p>on my way</p>"),
            ByList::Delete,
        ),
        (
            "as sent, the service's clock ahead",
            &sent,
            there("7", 900, "<p>on my way</p>"),
            ByList::Delete,
        ),
        (
            "an older text",
            &sent,
            there("7", 100, "<p>on</p>"),
            ByList::Delete,
        ),
        (
            "written in since",
            &sent,
            there("7", 101, "<p>on my way home</p>"),
            ByList::Theirs,
        ),
        (
            "not known what it was, older",
            &unknown,
            there("7", 100, "<p>on</p>"),
            ByList::Delete,
        ),
        (
            "not known what it was, newer",
            &unknown,
            there("7", 101, "<p>on</p>"),
            ByList::Theirs,
        ),
        ("deleted there", &sent, there("7", 900, ""), ByList::Gone),
    ] {
        assert_eq!(by_list(k, &[list]), want, "{name}");
    }
    // A list that doesn't show it says nothing of it: a full page of others
    // (the service gives 200), a short one, none at all.
    let others = |n: usize| -> Vec<_> {
        (0..n)
            .map(|i| there(&format!("9{i}"), 900, "<p>x</p>"))
            .collect()
    };
    for n in [200, 1, 0] {
        assert_eq!(by_list(&sent, &others(n)), ByList::Wait, "{n} others");
    }
}
