// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The held messages' file and the outbox handover (TASK-1083).

use super::*;
use serde_json::json;

fn dir(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("ost-held-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn items_need_an_id() {
    let items = parse(r#"[{"id":"1","text":"a"},{"text":"no id"},{"id":" "},{"id":"2"}]"#).unwrap();
    assert_eq!(
        items.iter().filter_map(id_of).collect::<Vec<_>>(),
        ["1", "2"]
    );
    assert_eq!(
        parse(r#"{"1":{"text":"a"}}"#),
        None,
        "drafts.json's shape isn't a held list"
    );
    assert_eq!(parse("not json"), None);
}

#[test]
fn an_item_the_outbox_holds_is_dropped_one_it_doesnt_stays() {
    let items = vec![
        json!({"id": "111", "text": "went"}),
        json!({"id": "222", "text": "waits"}),
    ];
    let kept = not_handed_over(items, &["111".to_string(), "999".to_string()]);
    assert_eq!(kept, vec![json!({"id": "222", "text": "waits"})]);
}

#[test]
fn saved_whole_read_back_and_an_empty_list_removes_the_file() {
    let d = dir("save");
    let f = d.join("held.json");
    assert_eq!(load(&f), Loaded::Nothing);
    let items = vec![json!({"id": "1", "chat": "19:a@thread.v2", "text": "hi"})];
    save(&f, &items).unwrap();
    assert_eq!(load(&f), Loaded::Items(items));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            std::fs::metadata(&f).unwrap().permissions().mode() & 0o077,
            0,
            "owner-only"
        );
    }
    save(&f, &[]).unwrap();
    assert!(!f.exists());
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn an_unreadable_file_is_kept_as_it_is() {
    let d = dir("bad");
    let f = d.join("held.json");
    std::fs::write(&f, "{ half").unwrap();
    assert_eq!(load(&f), Loaded::Unreadable);
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn the_preset_id_goes_to_its_own_conversation_once() {
    preset_client_message_id("19:held-preset-a@thread.v2", "123");
    assert_eq!(
        take_client_message_id("19:held-preset-b@thread.v2"),
        None,
        "another chat's send doesn't take it"
    );
    assert_eq!(
        take_client_message_id("19:held-preset-a@thread.v2").as_deref(),
        Some("123")
    );
    assert_eq!(
        take_client_message_id("19:held-preset-a@thread.v2"),
        None,
        "only the first message"
    );
    preset_client_message_id("19:held-preset-a@thread.v2", "124");
    preset_client_message_id("19:held-preset-a@thread.v2", "");
    assert_eq!(
        take_client_message_id("19:held-preset-a@thread.v2"),
        None,
        "cleared after the send"
    );
    // After a picture upload: the message goes under its id, and a send
    // that didn't take it (refused) leaves nothing for the next one.
    let held = ("19:held-preset-a@thread.v2".to_string(), "125".to_string());
    let took = send_as(Some(&held), || {
        take_client_message_id("19:held-preset-a@thread.v2")
    });
    assert_eq!(took.as_deref(), Some("125"));
    send_as(Some(&held), || ());
    assert_eq!(
        take_client_message_id("19:held-preset-a@thread.v2"),
        None,
        "a refused send left its id for the next message"
    );
    assert_eq!(
        send_as(None, || take_client_message_id(
            "19:held-preset-a@thread.v2"
        )),
        None
    );
}

#[test]
fn a_file_gone_is_named() {
    let d = dir("gone");
    let here = d.join("here.pdf");
    std::fs::write(&here, b"x").unwrap();
    let here = here.to_string_lossy().into_owned();
    let gone = d.join("gone.pdf").to_string_lossy().into_owned();
    assert_eq!(
        missing(&[here.clone(), format!("file://{gone}"), String::new()]),
        [format!("file://{gone}")]
    );
    assert!(missing(&[format!("file://{here}")]).is_empty());
    let _ = std::fs::remove_dir_all(&d);
}

// TASK-1083: an unreadable held file is kept as it
// is and never written over in that sign-in; another account's file read
// next (none there) is written as usual.
#[test]
fn an_unreadable_file_stops_its_own_writes_only() {
    use std::sync::atomic::AtomicBool;
    let d = dir("writable");
    let a = d.join("held-a.json");
    let b = d.join("held-b.json");
    std::fs::write(&a, b"{not json").unwrap();
    let writable = AtomicBool::new(true);
    assert!(read_for_sign_in(&a, &[], &writable).is_empty());
    assert!(!write_for_sign_in(&a, r#"[{"id":"1"}]"#, &writable));
    assert_eq!(std::fs::read(&a).unwrap(), b"{not json", "written over");
    // B signs in: no file of its own.
    assert!(read_for_sign_in(&b, &[], &writable).is_empty());
    assert!(
        write_for_sign_in(&b, r#"[{"id":"2"}]"#, &writable),
        "B's held messages refused after A's unreadable file"
    );
    assert_eq!(read_for_sign_in(&b, &[], &writable).len(), 1);
    // The outbox has it under its id: dropped, and the file written so.
    assert!(read_for_sign_in(&b, &["2".to_string()], &writable).is_empty());
    assert!(!b.exists());
}
