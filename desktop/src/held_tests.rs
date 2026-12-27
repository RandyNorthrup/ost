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

// Somebody signed in while a held message's pictures went up: it goes
// nowhere (a rich message's finish_rich, a clip's and files' own checks), so
// its held item, read again at that sign-in, mustn't be let go.
#[test]
fn a_message_from_before_a_sign_in_lets_go_of_nothing() {
    let id = || Some("123".to_string());
    assert_eq!(done_with(id(), 4, 4), id());
    assert_eq!(done_with(id(), 4, 5), None, "signed in since");
    assert_eq!(done_with(None, 4, 4), None, "it wasn't a held one");
}

#[test]
fn the_preset_id_goes_to_its_own_conversation_once() {
    preset_client_message_id("19:held-preset-a@thread.v2", "123");
    assert_eq!(
        take_client_message_id("19:held-preset-b@thread.v2"),
        None,
        "another chat's send doesn't take it"
    );
    assert_eq!(preset_for("19:held-preset-b@thread.v2"), None);
    assert_eq!(
        preset_for("19:held-preset-a@thread.v2").as_deref(),
        Some("123"),
        "asked for, and still there to take"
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

/// A tracing writer into a shared buffer.
#[derive(Clone, Default)]
struct Lines(std::sync::Arc<Mutex<Vec<u8>>>);

impl std::io::Write for Lines {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(b);
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

// What a held file says never reaches the log, whatever goes wrong with it:
// one that can't be read, and one that can't be written (a folder in its
// place), at every level.
#[test]
fn a_held_messages_text_never_reaches_the_log() {
    use std::sync::atomic::AtomicBool;
    let d = dir("log");
    let secret = "meet me at the harbour";
    let bad = d.join("held-bad.json");
    std::fs::write(&bad, format!("[{{\"id\":\"1\",\"text\":\"{secret}\"")).unwrap();
    let folder = d.join("held-folder.json");
    std::fs::create_dir_all(folder.join("x")).unwrap();
    let good = d.join("held.json");
    let items = format!(r#"[{{"id":"1","text":"{secret}"}},{{"id":"2","text":"{secret}"}}]"#);
    let out = Lines::default();
    let sink = out.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::new("trace"))
        .with_writer(move || sink.clone())
        .with_ansi(false)
        .finish();
    tracing::subscriber::with_default(subscriber, || {
        let writable = AtomicBool::new(true);
        assert!(read_for_sign_in(&bad, &[], &writable).is_empty());
        writable.store(true, std::sync::atomic::Ordering::SeqCst);
        assert!(!write_for_sign_in(&folder, &items, &writable));
        assert!(write_for_sign_in(&good, &items, &writable));
        assert_eq!(read_for_sign_in(&good, &["1".into()], &writable).len(), 1);
    });
    let log = String::from_utf8_lossy(&out.0.lock().unwrap()).to_string();
    assert!(log.contains("held messages file can't be read"), "{log}");
    assert!(log.contains("couldn't save the held messages"), "{log}");
    assert!(!log.contains("harbour"), "{log}");
    let _ = std::fs::remove_dir_all(&d);
}
