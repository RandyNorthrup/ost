// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A message with files that can't go comes back where it was typed
//! (TASK-1014): its text, quote, delivery option and files, those already
//! uploaded as their records; never under another sign-in. Before, the
//! status bar showed a cut-off error and everything was gone. When the
//! post went out and its answer was lost, it comes back all the same and
//! the status bar says to check the chat first.

use super::{
    FilesText, Returned, UPLOADED_LINE, box_beside_kept, current_upload, draft_row_name,
    file_line_names, file_stamp, files_back_draft, files_may_have_gone, files_not_sent_text,
    is_local_line, is_reply_key, keep_returned_files, named_files, offer_ends, offer_starts,
    reply_channel, returned_draft, returned_file_lines, returns_text, take_marker,
    take_returned_files_of,
};
use serde_json::json;
use std::collections::HashMap;
use teams_cli::api;

fn http(status: u16) -> anyhow::Error {
    anyhow::Error::new(api::client::HttpError {
        status,
        url: "https://teams.example/v1/users/ME/conversations/c/messages".into(),
        body: String::new(),
        retry_after: None,
    })
    .context("Chat POST failed")
}

/// A request's error from reqwest, as the post gets it: `listen` set, to
/// a port that takes the connection and never answers (a lost answer);
/// else to a port nothing listens on (no network).
fn reqwest_error(listen: bool) -> anyhow::Error {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    // (Not listening: closed before the request, so it's refused.)
    let _kept = if listen {
        Some(listener)
    } else {
        drop(listener);
        None
    };
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let e = rt
        .block_on(async {
            teams_cli::test_support::loopback_client()
                .timeout(std::time::Duration::from_millis(300))
                .build()
                .unwrap()
                .post(format!("http://127.0.0.1:{port}/messages"))
                .body("{}")
                .send()
                .await
        })
        .unwrap_err();
    anyhow::Error::new(e).context("Chat POST failed")
}

#[test]
fn a_throttled_or_refused_post_was_not_sent() {
    assert!(!files_may_have_gone(&http(429), true));
    assert!(!files_may_have_gone(&http(400), true));
    assert!(!files_may_have_gone(&http(403), true));
    // The shared chat-service gate refusing at once (its text only).
    assert!(!files_may_have_gone(
        &anyhow::anyhow!("chat service throttled: HTTP 429 (wait 30 s)"),
        true
    ));
}

#[test]
fn no_network_means_not_sent() {
    let e = reqwest_error(false);
    assert!(!files_may_have_gone(&e, true), "{e:#}");
}

#[test]
fn a_lost_answer_or_a_server_error_may_have_gone() {
    let e = reqwest_error(true);
    assert!(files_may_have_gone(&e, true), "{e:#}");
    assert!(files_may_have_gone(&http(503), true));
    assert!(files_may_have_gone(&http(500), true));
    // Before the post (an upload failed), it didn't, whatever the error.
    assert!(!files_may_have_gone(&e, false));
    assert!(!files_may_have_gone(&http(503), false));
    // Nothing reached the service (the sign-in, say).
    assert!(!files_may_have_gone(
        &anyhow::anyhow!("No skype token"),
        true
    ));
}

#[test]
fn the_status_says_where_it_is_and_never_that_a_sent_one_wasnt() {
    let names = vec!["report.docx".to_string(), "plan.xlsx".to_string()];
    assert_eq!(
        files_not_sent_text(Returned::Box, false, true, &names, true, None),
        "Couldn't confirm that the message with files was sent. It's back in its box. \
         Check the chat before you send it again."
    );
    assert_eq!(
        files_not_sent_text(Returned::Box, false, true, &names, false, None),
        "Couldn't send the message with files. It's back in its box."
    );
    // No box showed the chat: its draft and files are there when it opens.
    assert_eq!(
        files_not_sent_text(Returned::Kept, false, false, &names, false, None),
        "Couldn't send the message with files. It's back in its box when you open the chat."
    );
    // A channel post's reply: its reply box doesn't take it back. Its text
    // is in Drafts (its post's reply box takes it); its files are named
    // to attach again.
    assert_eq!(
        files_not_sent_text(Returned::Kept, true, true, &names, false, None),
        "Couldn't send the message with files. Its text is in Drafts. \
         Attach report.docx, plan.xlsx again."
    );
    // (No text: nothing in Drafts.)
    assert_eq!(
        files_not_sent_text(Returned::Kept, true, false, &names, false, None),
        "Couldn't send the message with files. Attach report.docx, plan.xlsx again."
    );
    // Many files: the first three, and how many more.
    let many: Vec<String> = ["a.pdf", "b.pdf", "c.pdf", "d.pdf", "e.pdf"]
        .map(String::from)
        .to_vec();
    assert_eq!(
        files_not_sent_text(Returned::Kept, true, false, &many, false, None),
        "Couldn't send the message with files. Attach a.pdf, b.pdf, c.pdf and 2 more again."
    );
    // Signed out since: nowhere, never "back in its box".
    let gone = files_not_sent_text(Returned::Nowhere, false, true, &names, false, None);
    assert!(
        !gone.contains("back in its box") && gone.contains("Attach"),
        "{gone}"
    );
}

/// Its files were up but couldn't be shared with the chat (TASK-1373): it
/// says that, and why.
#[test]
fn a_message_whose_files_couldnt_be_shared_says_so() {
    use teams_cli::api::{client::HttpError, files::NotShared};
    let refused = anyhow::Error::new(HttpError {
        status: 403,
        url: "https://graph.microsoft.com/v1.0/me/drive/items/1/invite".into(),
        body: String::new(),
        retry_after: None,
    })
    .context(NotShared);
    assert_eq!(
        files_not_sent_text(Returned::Box, false, true, &[], false, Some(&refused)),
        "The message wasn't sent, because its files couldn't be shared with the chat: \
         You don't have access to this. It's back in its box."
    );
    let nobody = anyhow::anyhow!("No address was found for anyone in the chat").context(NotShared);
    assert_eq!(
        files_not_sent_text(Returned::Box, false, true, &[], false, Some(&nobody)),
        "The message wasn't sent, because its files couldn't be shared with the chat: \
         No address was found for anyone in the chat. It's back in its box."
    );
}

/// A message with files that surely didn't go says why, as every refused
/// action does (TASK-1013's reason, kept through the 0.6.4 merge); one
/// that may have gone doesn't guess, and no reason known keeps the plain
/// sentence.
#[test]
fn the_status_says_why_a_message_with_files_didnt_go() {
    let names = vec!["report.docx".to_string()];
    let e = anyhow::anyhow!("The network is down");
    assert_eq!(
        files_not_sent_text(Returned::Box, false, true, &names, false, Some(&e)),
        "Couldn't send the message with files: The network is down. It's back in its box."
    );
    // (Its own full stop isn't doubled.)
    let dot = anyhow::anyhow!("The network is down.");
    assert_eq!(
        files_not_sent_text(Returned::Box, false, true, &names, false, Some(&dot)),
        "Couldn't send the message with files: The network is down. It's back in its box."
    );
    // A server's words with a link: the link isn't shown (short_error).
    let url = anyhow::anyhow!("error sending request for url (https://files.example/x?sig=1)");
    let said = files_not_sent_text(Returned::Box, false, true, &names, false, Some(&url));
    assert!(
        said.starts_with("Couldn't send the message with files: "),
        "{said}"
    );
    assert!(
        !said.contains("https://") && !said.contains("sig="),
        "{said}"
    );
    // A reason that passes with time (a throttle): the sentence isn't one
    // the next request that works clears (clear_status_after_success), so
    // "It's back in its box" and "Attach … again" stay.
    let busy = http(429);
    assert!(api::client::is_passing_error(&api::client::display_error(
        &busy, 200
    )));
    let said = files_not_sent_text(Returned::Kept, true, false, &names, false, Some(&busy));
    assert!(said.contains("Attach report.docx again."), "{said}");
    assert!(!api::client::is_passing_error(&said), "{said}");
    // Maybe sent: no reason, the same words as before.
    assert_eq!(
        files_not_sent_text(Returned::Box, false, true, &names, true, Some(&e)),
        "Couldn't confirm that the message with files was sent. It's back in its box. \
         Check the chat before you send it again."
    );
    // No reason known (none, or no words for it): the plain sentence.
    assert_eq!(
        files_not_sent_text(Returned::Box, false, true, &names, false, None),
        "Couldn't send the message with files. It's back in its box."
    );
    let blank = anyhow::anyhow!("");
    assert_eq!(
        files_not_sent_text(Returned::Box, false, true, &names, false, Some(&blank)),
        "Couldn't send the message with files. It's back in its box."
    );
    // The send's own failure is what it's given; not when a file is gone,
    // which is said instead.
    let src = include_str!("backend_chat.rs");
    assert!(
        src.contains("let why = Some(&e).filter(|_| gone.is_empty());")
            && src.contains("files_not_sent_text(to, reply, in_drafts, &names, maybe_sent, why)"),
        "the failed send passes its error"
    );
}

#[test]
fn three_files_are_named_and_more_are_counted() {
    let names = |n: &[&str]| n.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    assert_eq!(named_files(&names(&["a"])), "a");
    assert_eq!(named_files(&names(&["a", "b", "c"])), "a, b, c");
    assert_eq!(
        named_files(&names(&["a", "b", "c", "d"])),
        "a, b, c and 1 more"
    );
    // A name with "%2" in it is left as it is.
    assert_eq!(
        named_files(&names(&["50%2.xlsx", "b", "c", "d", "e", "f"])),
        "50%2.xlsx, b, c and 3 more"
    );
}

/// A channel reply's draft in Drafts: named by its channel, as Teams'
/// Drafts (before, by the chats list, which has no such id: no name).
#[test]
fn a_reply_draft_is_named_by_its_channel() {
    let teams = json!([{
        "name": "OST Team",
        "channels": [{ "id": "19:ch@thread.tacv2", "name": "General" }],
    }]);
    let chats = vec![
        json!({ "id": "19:a_b@unq.gbl.spaces", "name": "OST Test 2", "peerMri": "8:orgid:b" }),
    ];
    assert_eq!(
        draft_row_name("19:ch@thread.tacv2;messageid=1797900000001", &chats, &teams),
        ("OST Team > General".to_string(), String::new())
    );
    assert_eq!(
        draft_row_name("19:a_b@unq.gbl.spaces", &chats, &teams),
        ("OST Test 2".to_string(), "8:orgid:b".to_string())
    );
    // Its channel not listed (yet): no name, as before.
    assert_eq!(
        draft_row_name("19:other@thread.tacv2;messageid=1", &chats, &teams).0,
        ""
    );
}

#[test]
fn a_reply_is_told_apart_and_its_files_named() {
    assert!(is_reply_key("19:abc@thread.tacv2;messageid=1797900000001"));
    assert!(!is_reply_key("19:abc@thread.tacv2"));
    assert!(!is_reply_key("19:a_b@unq.gbl.spaces"));
    assert_eq!(
        reply_channel("19:abc@thread.tacv2;messageid=1797900000001"),
        "19:abc@thread.tacv2"
    );
    assert_eq!(reply_channel("19:abc@thread.tacv2"), "19:abc@thread.tacv2");
    let lines = vec![
        "file:///home/u/my%20notes.txt".to_string(),
        format!(
            "{UPLOADED_LINE}{}",
            json!({ "path": "/home/u/report.docx", "record": {} })
        ),
        format!(
            "reshare:{}",
            json!({ "id": "o", "path": "/home/u/photo.png" })
        ),
        format!("cloud:{}", json!({ "name": "plan.xlsx" })),
    ];
    assert_eq!(
        file_line_names(&lines),
        vec!["my notes.txt", "report.docx", "photo.png", "plan.xlsx"]
    );
}

/// An upload's record goes again only for the file as it was uploaded:
/// changed on disk since (its size or time), or gone, it's uploaded again.
#[test]
fn a_file_changed_since_its_upload_is_uploaded_again() {
    let dir = std::env::temp_dir().join(format!("ost-files-back-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let f = dir.join("report.txt");
    std::fs::write(&f, b"first").unwrap();
    // A time in ns is above 2^53: JavaScript would make this one
    // 1797900000123456800, so it goes to the box and back as a string.
    std::fs::File::options()
        .write(true)
        .open(&f)
        .unwrap()
        .set_modified(
            std::time::UNIX_EPOCH + std::time::Duration::from_nanos(1_797_900_000_123_456_789),
        )
        .unwrap();
    let (size, at) = file_stamp(&f).unwrap();
    assert_eq!(at, 1_797_900_000_123_456_789);
    let path = f.to_str().unwrap().to_string();
    let line = |size: u64, at: &str| json!({ "path": path, "record": { "fileName": "report.txt" }, "size": size, "mtime": at });
    let at = "1797900000123456789";
    assert_eq!(
        current_upload(&line(size, at)),
        Some(json!({ "fileName": "report.txt" }))
    );
    // As a number it isn't taken (JavaScript's, rounded, never matches).
    let mut number = line(size, at);
    number["mtime"] = json!(1_797_900_000_123_456_789_u64);
    assert_eq!(current_upload(&number), None);
    assert_eq!(current_upload(&line(size, "1797900000123456800")), None);
    // Corrected since: same name, other content.
    assert_eq!(current_upload(&line(size + 1, at)), None);
    assert_eq!(current_upload(&line(size, "1797900000123456790")), None);
    std::fs::write(&f, b"corrected!").unwrap();
    assert_eq!(current_upload(&line(size, at)), None);
    // No size or time kept, or the file gone: uploaded again.
    let mut bare = line(size, at);
    bare.as_object_mut().unwrap().remove("mtime");
    assert_eq!(current_upload(&bare), None);
    std::fs::remove_file(&f).unwrap();
    assert_eq!(current_upload(&line(size, at)), None);
    std::fs::remove_dir(&dir).unwrap();
}

#[test]
fn files_uploaded_before_a_failure_come_back_as_their_records() {
    let lines = vec![
        "/home/u/a.txt".to_string(),
        format!("cloud:{}", json!({ "name": "plan.xlsx" })),
        "file:///home/u/b%20c.txt".to_string(),
        "/home/u/d.txt".to_string(),
    ];
    // Uploads stopped at the third file (the first two made their records).
    let records = vec![
        json!({ "fileName": "a.txt" }),
        json!({ "fileName": "plan.xlsx" }),
    ];
    let stamps = vec![Some((5, 1_797_900_000_123_456_789)), None];
    let back = returned_file_lines(&lines, &records, &stamps);
    assert_eq!(back.len(), 4);
    let a: serde_json::Value =
        serde_json::from_str(back[0].strip_prefix(UPLOADED_LINE).unwrap()).unwrap();
    assert_eq!(
        a,
        json!({
            "path": "/home/u/a.txt",
            "record": { "fileName": "a.txt" },
            "size": 5,
            "mtime": "1797900000123456789",
        })
    );
    // As text in the line (its time as a string, JavaScript keeps it).
    assert!(
        back[0].contains(r#""mtime":"1797900000123456789""#),
        "{}",
        back[0]
    );
    // Its size and time unread as it went up: not kept as uploaded.
    assert_eq!(
        returned_file_lines(&lines[..1], &records[..1], &[None]),
        lines[..1].to_vec()
    );
    // A cloud file is only shared again: its line as it was.
    assert_eq!(back[1], lines[1]);
    // Not uploaded yet: as they were.
    assert_eq!(back[2], lines[2]);
    assert_eq!(back[3], lines[3]);
    // Every upload made, the post failed: all of them as records, a file
    // address as its path.
    let all = returned_file_lines(
        &lines[2..3],
        &[json!({ "fileName": "b c.txt" })],
        &[Some((3, 4))],
    );
    let b: serde_json::Value =
        serde_json::from_str(all[0].strip_prefix(UPLOADED_LINE).unwrap()).unwrap();
    assert_eq!(b["path"], "/home/u/b c.txt");
    // A record from an earlier try stays as it is.
    let again = returned_file_lines(&back[..1], &[json!({ "fileName": "a.txt" })], &[None]);
    assert_eq!(again, back[..1].to_vec());
    // Shared on this try, then the post failed: with its link, so the next
    // Send doesn't share it again (TASK-1373).
    let linked = json!({ "fileName": "a.txt", "fileInfo": { "shareUrl": "https://l/a" } });
    let again = returned_file_lines(&back[..1], std::slice::from_ref(&linked), &[None]);
    let v: serde_json::Value =
        serde_json::from_str(again[0].strip_prefix(UPLOADED_LINE).unwrap()).unwrap();
    assert_eq!(v["record"], linked);
    assert_eq!(
        (&v["path"], &v["size"], &v["mtime"]),
        (&a["path"], &a["size"], &a["mtime"])
    );
}

/// TASK-1373: a file is shared with its chat at Send, once every file is up
/// and before the message goes, never as it's attached; an edit's new files
/// the same way at Done.
#[test]
fn files_are_shared_after_the_uploads_and_before_the_message() {
    let src = include_str!("backend_chat.rs");
    let body = |head: &str| {
        let b = &src[src.find(head).unwrap()..];
        &b[..b.find("\n    }\n").unwrap()]
    };
    let attach = body("    pub fn start_attach_upload(");
    assert!(attach.contains("api::files::upload_for_chat("));
    assert!(!attach.contains("share_with_chat("));
    for (head, upload, last) in [
        (
            "    pub(super) fn send_files_in(",
            "api::files::upload_opened_for_chat(",
            "message.send(&client",
        ),
        (
            "    pub fn edit_message_with(",
            "api::files::upload_for_chat(",
            "api::messages::edit_message_with(",
        ),
    ] {
        let b = body(head);
        let order: Vec<usize> = [
            upload,
            "api::files::share_with_chat(",
            "api::cloud_attach::send_record_in(",
            last,
        ]
        .iter()
        .map(|w| {
            assert_eq!(b.matches(w).count(), 1, "{head} {w}");
            b.find(w).unwrap()
        })
        .collect();
        assert!(order.is_sorted(), "{head} {order:?}");
    }
}

#[test]
fn the_message_comes_back_as_its_box_had_it() {
    let plain = files_back_draft("see the notes\nsecond line", None, "urgent");
    assert_eq!(plain["text"], "see the notes\nsecond line");
    assert_eq!(plain["html"], "<p>see the notes<br>second line</p>");
    assert_eq!(plain["importance"], "urgent");
    assert_eq!(plain["scheduleAt"], 0);
    assert!(plain["quote"].is_null());
    assert!(returns_text(&plain));

    let quote = api::messages::Quote {
        message_id: "1797900000001".into(),
        sender_name: "OST Test 2".into(),
        preview: "the quoted words".into(),
        ..Default::default()
    };
    let rich = FilesText {
        html: "<html><body><p>with <b>bold</b></p></body></html>".into(),
        media: vec![api::messages::ComposeMedia {
            src: "file:///home/u/.cache/ost/pasted/p.png".into(),
            kind: "pasted".into(),
            ..Default::default()
        }],
        quote: Some(quote),
    };
    let r = files_back_draft("", Some(&rich), "high");
    assert_eq!(r["html"], rich.html);
    assert_eq!(r["text"].as_str().unwrap().trim(), "with bold");
    assert_eq!(r["quote"]["preview"], "the quoted words");
    assert_eq!(r["media"][0]["kind"], "pasted");
    assert_eq!(r["importance"], "high");

    // Files alone: nothing for a draft (they're kept for the chat's box).
    assert!(!returns_text(&files_back_draft("", None, "")));
}

/// TASK-1024 (Codex on #901): a clip's announcement with no text whose
/// banner picture couldn't upload, with no box to take it, keeps its post's
/// fields as its channel's draft: a post's fields count as something to
/// bring back, and that draft has no text of its own (not a picture's
/// placeholder the box would take as its text). An untouched composer's
/// fields don't count.
#[test]
fn a_posts_fields_alone_come_back_as_its_draft() {
    let fields = |subject: &str| {
        json!({ "subject": subject, "title": "", "theme": "", "image": "", "imageWidth": 0,
                "imageHeight": 0, "replyPermission": "", "crossPost": [] })
    };
    let back = |post: serde_json::Value| {
        json!({ "text": "", "html": "", "media": [], "quote": null, "importance": "",
                "scheduleAt": 0, "richExport": true, "post": post })
    };
    assert!(returns_text(&back(fields("Plans"))));
    let mut banner = fields("");
    banner["theme"] = json!("0");
    banner["image"] = json!("/tmp/banner.png");
    assert!(returns_text(&back(banner)));
    assert!(!returns_text(&back(fields(" "))));
    assert!(!returns_text(&back(serde_json::Value::Null)));
    let d = returned_draft(back(fields("Plans")), super::Draft::default());
    assert_eq!(d.text, "");
    assert_eq!(d.post.as_ref().unwrap()["subject"], "Plans");
    // With a draft typed since: that text alone, no empty line first.
    let since = super::Draft {
        text: "typed since".into(),
        ..Default::default()
    };
    let d = returned_draft(back(fields("Plans")), since);
    assert_eq!(d.text, "typed since");
    assert_eq!(d.post.as_ref().unwrap()["subject"], "Plans");
    // (Its pictures alone still show one in Drafts.)
    let mut pictures = back(serde_json::Value::Null);
    pictures["media"] = json!([{ "src": "file:///tmp/p.png", "kind": "pasted" }]);
    pictures["html"] = json!("<p><img src=\"file:///tmp/p.png\"></p>");
    assert_eq!(
        returned_draft(pictures, super::Draft::default()).text,
        "\u{1F5BC}"
    );
}

/// A scheduled message's kept edit back in its chat's box (TASK-1001) is the
/// edit box's RichText export: read back as such, never as Qt's HTML, so
/// its code blocks, quote blocks and inline code keep their form (Codex on
/// #1011).
#[test]
fn a_gone_scheduled_edit_comes_back_as_a_rich_export() {
    let back = crate::edit_drafts::EditBack {
        html: "<pre>let x = 1;</pre><p>see <code>x</code></p>".into(),
        ..Default::default()
    };
    let d = returned_draft(
        crate::edit_drafts::as_box_draft(&back),
        super::Draft::default(),
    );
    assert!(!d.qt_html, "the box's own export, not Qt's HTML");
    assert_eq!(d.html, back.html);
}

/// A box with every field set, its send failed: what comes back is what a
/// second Send sends, field by field. Its HTML (RichText's export) goes
/// back through the importer (not as Qt's HTML, which drops code blocks,
/// quotes and inline code); a delivery option set back to normal comes
/// back normal; a message with files has no clip to bring back (a clip
/// goes on its own first, and one taken off stays off).
#[test]
fn every_field_comes_back_as_it_was_sent() {
    let html = "<p>run <code>ls -l</code> first</p><blockquote><p>the quoted words</p></blockquote>\
                <p itemtype=\"http://schema.skype.com/CodeBlockEditor\" id=\"codeBlockEditor-1\">&nbsp;</p>\
                <pre class=\"language-rust\" itemid=\"codeBlockEditor-1\"><code>let a = 1;</code></pre>\
                <p><img src=\"file:///home/u/.cache/ost/pasted/p.png\"></p>";
    let rich = FilesText {
        html: html.into(),
        media: vec![api::messages::ComposeMedia {
            src: "file:///home/u/.cache/ost/pasted/p.png".into(),
            kind: "pasted".into(),
            ..Default::default()
        }],
        quote: Some(api::messages::Quote {
            message_id: "1797900000001".into(),
            sender_name: "OST Test 2".into(),
            preview: "quoted".into(),
            ..Default::default()
        }),
    };
    // Important set back to normal before Send: "".
    let d = files_back_draft("", Some(&rich), "");
    assert_eq!(d["html"], html);
    assert_eq!(d["media"], serde_json::to_value(&rich.media).unwrap());
    assert_eq!(d["quote"], serde_json::to_value(&rich.quote).unwrap());
    assert_eq!(d["importance"], "");
    assert_eq!(d["scheduleAt"], 0);
    assert!(d.get("clip").is_none(), "{d}");
    // Read by the importer (setDraftState's importRich), not Qt's HTML.
    assert!(d.get("qtHtml").is_none(), "{d}");
    assert_eq!(d["richExport"], true);
    // What the importer gets from it: the code block, the quote and the
    // inline code as the box's own.
    let blocks = api::compose_blocks::compose_blocks(html);
    assert!(
        blocks
            .iter()
            .any(|b| b.kind == "code" && b.lang == "rust" && b.text == "let a = 1;"),
        "{blocks:?}"
    );
    assert!(
        blocks
            .iter()
            .any(|b| b.quote && b.html.contains("the quoted words")),
        "{blocks:?}"
    );
    assert!(
        blocks
            .iter()
            .any(|b| b.html.contains(api::compose_blocks::INLINE_CODE_MARK)),
        "{blocks:?}"
    );
    // Kept for its chat (no box showed it): the draft is RichText's too,
    // with nothing it didn't have.
    let kept = returned_draft(d.clone(), Default::default());
    assert!(!kept.qt_html);
    assert_eq!(kept.html, html);
    assert_eq!(kept.importance, "");
    assert_eq!(kept.schedule_ms, 0);
    assert_eq!(kept.quote, rich.quote);
    // A plain one too.
    let plain = files_back_draft("a\nb", None, "urgent");
    assert!(
        plain.get("qtHtml").is_none() && plain["richExport"] == true,
        "{plain}"
    );
    assert!(!returned_draft(plain, Default::default()).qt_html);
}

#[test]
fn kept_files_go_to_their_chat_once_under_the_same_sign_in() {
    let mut kept = HashMap::new();
    keep_returned_files(
        &mut kept,
        "19:a@thread.v2",
        7,
        vec!["/x".into(), "/y".into()],
    );
    keep_returned_files(
        &mut kept,
        "19:a@thread.v2",
        7,
        vec!["/y".into(), "/z".into()],
    );
    assert!(take_returned_files_of(&mut kept, "19:b@thread.v2", 7).is_empty());
    assert_eq!(
        take_returned_files_of(&mut kept, "19:a@thread.v2", 7),
        vec!["/x", "/y", "/z"]
    );
    assert!(take_returned_files_of(&mut kept, "19:a@thread.v2", 7).is_empty());
    // Signed in again since: not handed to the other sign-in.
    keep_returned_files(&mut kept, "19:a@thread.v2", 7, vec!["/x".into()]);
    assert!(take_returned_files_of(&mut kept, "19:a@thread.v2", 8).is_empty());
    assert!(kept.is_empty());
    // Kept under a newer sign-in, the older ones go.
    keep_returned_files(&mut kept, "19:a@thread.v2", 7, vec!["/old".into()]);
    keep_returned_files(&mut kept, "19:a@thread.v2", 8, vec!["/new".into()]);
    assert_eq!(
        take_returned_files_of(&mut kept, "19:a@thread.v2", 8),
        vec!["/new"]
    );
}

/// A chat in its own window sends its message and its files with the
/// delivery option its box set just before (ComposeSend's "window" path);
/// 0.6.4 sent them without their Important or Urgent mark.
#[test]
fn a_chat_windows_sends_take_its_delivery_option() {
    let src = include_str!("backend_chat.rs");
    // (The message's: window_send, send_paths_tests.)
    for name in ["window_send", "send_chat_window_files"] {
        let at = src
            .find(&format!("    pub fn {name}("))
            .or_else(|| src.find(&format!("    pub(super) fn {name}(")))
            .unwrap();
        let b = &src[at..];
        let body = &b[..b.find("\n    }\n").unwrap()];
        assert!(
            body.contains("std::mem::take(&mut ") && body.contains("next_importance)"),
            "{name}"
        );
        assert!(!body.contains("String::new(),\n        );"), "{name}");
        assert!(!body.contains("None, String::new())"), "{name}");
    }
}

/// Every way a message with files goes (a chat's box, its formatted
/// text, a chat window and the Shared tab, a thread's reply with or
/// without formatting) ends in send_files_in, whose failure hands the
/// message back through give_back; nothing is left as a raw error.
#[test]
fn every_file_send_hands_a_failure_back() {
    let src = include_str!("backend_chat.rs");
    let body = |name: &str| {
        let at = src
            .find(&format!("    pub(super) fn {name}("))
            .or_else(|| src.find(&format!("    pub fn {name}(")))
            .unwrap();
        let b = &src[at..];
        b[..b.find("\n    }\n").unwrap()].to_string()
    };
    for caller in [
        "send_files",
        "send_chat_files_html_as",
        "send_chat_window_files",
        "send_thread_files",
        "send_thread_files_html_as",
    ] {
        assert!(body(caller).contains("self.send_files_in("), "{caller}");
    }
    let f = body("send_files_in");
    assert!(f.contains("this.as_mut().give_back_to(RichBack {"));
    assert!(f.contains("files_back_draft(&text, editor_html.as_ref(), &with.importance)"));
    assert!(f.contains("returned_file_lines(&lines, &files, &stamps)"));
    // (Its post's fields and time with it: FilesWith::onto.)
    assert!(f.contains("with.onto(&mut back);"));
    assert!(f.contains("message.send(&client, files.clone(), &mut posted)"));
    // Files that are gone are named, whatever else is said.
    assert!(f.contains("message.with_gone_files(to, message.not_sent_words(to, said), &gone)"));
    // A changed file's upload isn't sent: its record only while current.
    assert!(f.contains("match current_upload(&v) {"));
    assert!(f.contains("files_may_have_gone(&e, posted)"));
    // A reply with text: "In Drafts" (its post's reply box takes it).
    assert!(f.contains("let in_drafts = reply && returns_text(&draft);"));
    assert!(!f.contains("Err(e) => core_status(QString::from(short_error(&e)"));
    // A reply's uploaded pictures stay until it has gone (they come back
    // with it otherwise).
    assert!(!body("send_thread_files_html_as").contains("Self::remove_uploaded_pictures(&media)"));
    assert!(f.contains("Self::remove_uploaded_pictures(&pictures)"));
}

/// A message that fails twice in a row comes back both times: each offer
/// starts with no box having taken it and ends clearing the marker, and
/// every way back (a message with pictures, with files, a scheduled one)
/// offers it through hand_back. Before, a message with pictures left the
/// marker set, so its second failure was refused by the box and only its
/// options were kept: the text was lost.
#[test]
fn a_second_failure_in_a_row_comes_back_too() {
    let mut marker = None;
    for round in 0..2 {
        offer_starts(&mut marker);
        assert!(
            take_marker(&mut marker, "19:a@thread.v2", false),
            "round {round}"
        );
        // (One box only: a second box offered the same message refuses it.)
        assert!(!take_marker(&mut marker, "19:a@thread.v2", false));
        assert_eq!(
            offer_ends(&mut marker, "19:a@thread.v2"),
            (true, false),
            "round {round}"
        );
        assert_eq!(marker, None);
    }
    // No box took it, or a box of another chat: kept, not shown.
    offer_starts(&mut marker);
    assert_eq!(offer_ends(&mut marker, "19:a@thread.v2"), (false, false));
    offer_starts(&mut marker);
    assert!(take_marker(&mut marker, "19:b@thread.v2", true));
    assert_eq!(offer_ends(&mut marker, "19:a@thread.v2"), (false, false));
    assert_eq!(marker, None);

    // Every offer goes through hand_back, the only emitter.
    let src = include_str!("backend_chat.rs");
    assert_eq!(src.matches(".compose_returned(").count(), 1);
    let body = |name: &str| {
        let at = src.find(&format!("fn {name}(")).unwrap();
        let b = &src[at..];
        b[..b.find("\n    }\n").unwrap()].to_string()
    };
    assert!(body("hand_back").contains(".compose_returned("));
    assert!(body("hand_back").contains("offer_starts("));
    assert!(body("hand_back").contains("offer_ends("));
    assert!(body("give_back_to").contains("self.as_mut().hand_back(&back, &handed);"));
    // A message with pictures no box took goes on to its kept draft.
    let rich = body("rich_failed");
    let (took, kept) = rich
        .split_once("let (taker, _) = self.as_mut().hand_back(&back, &back.draft);")
        .expect("offered in rich_failed")
        .1
        .split_once("let drafts = self.as_mut().drafts_mut();")
        .expect("its kept draft after that");
    assert!(took.contains("if let Some(key) = taker {") && took.contains("return;"));
    // Its options go into the draft of the box that took it (TASK-1112).
    assert!(took.contains("returned_options_kept(self.as_mut().drafts_mut(), &key, &back.draft)"));
    assert!(kept.contains("drafts.insert(back.chat.clone(), draft);"));
    assert!(rich.contains("returned_draft(back.draft, old)"));
}

/// What a box held at a refused sign-in (Codex on #976), as its
/// draftsDue sends it: text, RichText's HTML, pictures, options, post
/// fields, and the text the box took from its kept draft.
/// A box at a refusal: one that took the draft (`took`) owns it, as a
/// reply box says (draft_keys.mjs' held).
fn held(text: &str, took: &str) -> serde_json::Value {
    json!({ "text": text, "html": format!("<p>{text}</p>"), "media": [], "quote": null,
            "importance": "", "scheduleAt": 0, "post": null, "owns": !took.is_empty(), "took": took })
}

/// Two boxes with the same key (a post's reply box and its thread's
/// window), each with its own text: both are kept, the later box's first.
#[test]
fn two_boxes_with_one_key_keep_both_texts() {
    let (first, joined) = box_beside_kept(held("the reply box's", ""), None).expect("kept");
    assert!(!joined, "nothing was kept before it");
    assert_eq!(first.text, "the reply box's");
    let (both, joined) =
        box_beside_kept(held("the thread window's", ""), Some(first)).expect("kept");
    assert!(joined, "the first box's kept beside it");
    assert_eq!(both.text, "the thread window's\nthe reply box's");
    assert!(
        both.html.contains("<p>the thread window's</p>")
            && both.html.contains("<p>the reply box's</p>")
    );
}

/// The same composition a second time from a box that doesn't own the
/// draft: left as it is, never doubled. The text the box took and typed
/// on from: its own, replaced.
#[test]
fn the_same_text_is_kept_once() {
    let (once, _) = box_beside_kept(held("the reply", ""), None).unwrap();
    let (again, joined) = box_beside_kept(held("the reply", ""), Some(once.clone())).unwrap();
    assert!(joined, "not its own");
    assert_eq!(again, once, "kept once");
    let taken = super::Draft {
        text: "taken".into(),
        html: "<p>taken</p>".into(),
        ..Default::default()
    };
    let (on, joined) = box_beside_kept(held("taken, and typed on", "taken"), Some(taken)).unwrap();
    assert!(!joined, "the box's own draft");
    assert_eq!(on.text, "taken, and typed on");
}

/// A channel's window's new post where the channel holds a draft of its
/// own: both, the post's fields with them; a post with only its title is
/// kept too; a box with nothing in it keeps nothing.
#[test]
fn a_new_post_beside_the_channels_draft_and_a_title_alone() {
    let mut post = held("a new post", "");
    post["post"] = json!({ "subject": "Plans", "title": "", "theme": "", "image": "", "replyPermission": "", "crossPost": [] });
    let own = super::Draft {
        text: "the channel's own".into(),
        html: "<p>the channel's own</p>".into(),
        importance: "urgent".into(),
        schedule_ms: 1_798_561_020_000,
        ..Default::default()
    };
    let (both, joined) = box_beside_kept(post.clone(), Some(own.clone())).unwrap();
    assert!(joined);
    assert_eq!(both.text, "a new post\nthe channel's own");
    assert_eq!(both.post.as_ref().unwrap()["subject"], "Plans");
    // (The box set no option: the kept draft's stay, its time too.)
    assert_eq!(both.importance, "urgent");
    assert_eq!(both.schedule_ms, 1_798_561_020_000);
    // The box's own option wins over the kept one.
    let mut high = post.clone();
    high["importance"] = json!("high");
    assert_eq!(
        box_beside_kept(high, Some(own.clone()))
            .unwrap()
            .0
            .importance,
        "high"
    );
    // Its title alone.
    let mut title = held("", "");
    title["html"] = json!("");
    title["post"] = post["post"].clone();
    let (alone, joined) = box_beside_kept(title.clone(), None).unwrap();
    assert!(!joined);
    assert_eq!(alone.text, "");
    assert_eq!(alone.post.as_ref().unwrap()["subject"], "Plans");
    let (with, joined) = box_beside_kept(title, Some(own)).unwrap();
    assert!(joined);
    assert_eq!(with.text, "the channel's own");
    assert_eq!(with.post.as_ref().unwrap()["subject"], "Plans");
    // Nothing in the box.
    let mut empty = held("", "");
    empty["html"] = json!("");
    assert!(box_beside_kept(empty, None).is_none());
}

/// The box's own draft (it took it, with a time and a quote, and the
/// person removed both): the box is right about its options as a whole,
/// neither comes back at the refusal. Another box's title alone stays.
#[test]
fn the_boxs_own_draft_takes_its_options_from_the_box() {
    let taken = super::Draft {
        text: "taken".into(),
        html: "<p>taken</p>".into(),
        quote: Some(api::messages::Quote {
            message_id: "1797900000001".into(),
            sender_mri: "8:orgid:a".into(),
            sender_name: "Ay".into(),
            preview: "quoted".into(),
        }),
        importance: "urgent".into(),
        schedule_ms: 1_798_561_020_000,
        ..Default::default()
    };
    let (d, joined) = box_beside_kept(held("taken, and typed on", "taken"), Some(taken)).unwrap();
    assert!(!joined);
    assert_eq!(
        (d.quote.is_none(), d.importance.as_str(), d.schedule_ms),
        (true, "", 0),
        "neither the time nor the quote comes back"
    );
    // A title alone kept by another box: its fields stay.
    let title = super::Draft {
        post: Some(json!({ "subject": "Plans" })),
        ..Default::default()
    };
    let (d, _) = box_beside_kept(held("a reply", ""), Some(title)).unwrap();
    assert_eq!(d.post.as_ref().unwrap()["subject"], "Plans");
}

/// A box that stays open after its reply was kept beside another's: the
/// next refusal finds its text in the draft already and leaves it as it
/// is, whichever came first; each text is there once.
#[test]
fn a_second_refusal_keeps_each_text_once() {
    // The thread's window first, the reply box beside it (it gave up the
    // key): its text leads.
    let (first, _) = box_beside_kept(held("the window's", ""), None).unwrap();
    let (both, joined) = box_beside_kept(held("the reply box's", ""), Some(first)).unwrap();
    assert!(joined);
    let (again, joined) = box_beside_kept(held("the reply box's", ""), Some(both.clone())).unwrap();
    assert!(joined);
    assert_eq!(again.text, "the reply box's\nthe window's", "once each");
    assert_eq!(again, both);
    // The reply box first (it keeps the key, its own text taken), the
    // window's beside it: its text ends the draft.
    let (first, _) = box_beside_kept(held("the reply box's", ""), None).unwrap();
    let (both, _) = box_beside_kept(held("the window's", ""), Some(first)).unwrap();
    let (again, joined) = box_beside_kept(
        held("the reply box's", "the reply box's"),
        Some(both.clone()),
    )
    .unwrap();
    assert!(joined);
    assert_eq!(again.text, "the window's\nthe reply box's", "once each");
}

/// Codex on #976: a box that doesn't own the draft never replaces it, the
/// same text included; it is left as it is only when it holds all of the
/// box. Every combination: owns × text (the same, another, a part of the
/// kept one) × pictures (none, the same, another) × formatting (the same,
/// another) × post fields (none, the same, others), each at a first and a
/// second refusal: nothing of either is lost, and nothing is doubled where
/// the kept draft holds the box.
#[test]
fn whose_draft_it_is_every_combination() {
    let pic = |n: &str| json!({ "kind": "image", "path": format!("/p/{n}.png"), "src": format!("file:///p/{n}.png") });
    let has = |list: &[serde_json::Value], m: &serde_json::Value| {
        list.iter().any(|x| x["path"] == m["path"])
    };
    let untimed = |mut d: super::Draft| {
        d.time = 0;
        d
    };
    let kept_post = json!({ "subject": "Kept title" });
    let mut rows = 0;
    for owns in [false, true] {
        for txt in ["same", "other", "part"] {
            for pics in ["none", "same", "other"] {
                for fmt in ["same", "other"] {
                    for post in ["none", "same", "other"] {
                        let row = format!(
                            "owns {owns}, text {txt}, pictures {pics}, formatting {fmt}, post {post}"
                        );
                        let (kept_text, kept_html) = if txt == "part" {
                            (
                                "box text\nanother box's",
                                "<p>box text</p><p>another box's</p>",
                            )
                        } else {
                            ("kept text", "<p>kept text</p>")
                        };
                        let kept = super::Draft {
                            text: kept_text.into(),
                            html: kept_html.into(),
                            media: vec![pic("one")],
                            post: Some(kept_post.clone()),
                            ..Default::default()
                        };
                        let text = if txt == "same" {
                            "kept text"
                        } else {
                            "box text"
                        };
                        let html = if fmt == "same" {
                            format!("<p>{text}</p>")
                        } else {
                            format!("<p><b>{text}</b></p>")
                        };
                        let media = match pics {
                            "none" => vec![],
                            "same" => vec![pic("one")],
                            _ => vec![pic("two")],
                        };
                        let box_post = match post {
                            "none" => serde_json::Value::Null,
                            "same" => kept_post.clone(),
                            _ => json!({ "subject": "Box title" }),
                        };
                        let back = json!({ "text": text, "html": html, "media": media, "quote": null, "importance": "",
                                           "scheduleAt": 0, "post": box_post, "owns": owns,
                                           "took": if owns { kept_text } else { "" } });
                        let (first, joined) =
                            box_beside_kept(back.clone(), Some(kept.clone())).expect(&row);
                        if owns {
                            assert!(!joined, "{row}");
                            assert_eq!(
                                (first.text.as_str(), first.html.as_str()),
                                (text, html.as_str()),
                                "{row}: replaced as a whole"
                            );
                            assert_eq!(first.media, media, "{row}");
                            assert_eq!(
                                first.post,
                                Some(box_post.clone()).filter(|p| p.is_object()),
                                "{row}"
                            );
                        } else {
                            assert!(joined, "{row}: never its own");
                            let holds = txt != "other"
                                && pics != "other"
                                && fmt == "same"
                                && post != "other";
                            if holds {
                                assert_eq!(first, kept, "{row}: left as it is");
                            } else {
                                // Nothing of either lost.
                                for t in [text, kept_text] {
                                    assert!(
                                        first.text.contains(t),
                                        "{row}: text {t:?} in {:?}",
                                        first.text
                                    );
                                }
                                for h in [html.as_str(), kept_html] {
                                    assert!(
                                        first.html.contains(h),
                                        "{row}: html {h:?} in {:?}",
                                        first.html
                                    );
                                }
                                for m in media.iter().chain(&kept.media) {
                                    assert!(has(&first.media, m), "{row}: picture {m}");
                                }
                                assert_eq!(
                                    first.post,
                                    Some(kept_post.clone()),
                                    "{row}: the kept post's fields"
                                );
                                if post == "other" {
                                    assert!(
                                        first.text.starts_with("Box title\n"),
                                        "{row}: the box's title kept: {:?}",
                                        first.text
                                    );
                                }
                            }
                        }
                        // A second refusal (the box still open): nothing doubled.
                        let mut again = back.clone();
                        again["owns"] = json!(!joined);
                        again["took"] = json!(if joined {
                            String::new()
                        } else {
                            first.text.clone()
                        });
                        let (second, joined2) =
                            box_beside_kept(again, Some(first.clone())).expect(&row);
                        assert_eq!(joined2, joined, "{row}");
                        assert_eq!(
                            untimed(second),
                            untimed(first.clone()),
                            "{row}: the second refusal changes nothing"
                        );
                        rows += 1;
                    }
                }
            }
        }
    }
    assert_eq!(rows, 108);
}

/// Codex on #976, the options: a box that isn't the draft's owner and
/// whose content the draft holds gives it the quote, delivery option or
/// time it lacks (the text once); one the draft has set otherwise keeps
/// both, the box's over it. A second refusal changes nothing.
#[test]
fn options_the_kept_draft_lacks_come_from_the_box() {
    let quote = |id: &str| json!({ "message_id": id, "sender_mri": "8:orgid:a", "sender_name": "Ay", "preview": "quoted" });
    let options: [(&str, serde_json::Value, serde_json::Value); 3] = [
        ("quote", quote("1797900000001"), quote("1797900000002")),
        ("importance", json!("high"), json!("urgent")),
        (
            "scheduleAt",
            json!(1_798_561_020_000_i64),
            json!(1_798_561_080_000_i64),
        ),
    ];
    let set = |d: &mut super::Draft, k: &str, v: &serde_json::Value| match k {
        "quote" => d.quote = serde_json::from_value(v.clone()).ok(),
        "importance" => d.importance = v.as_str().unwrap().into(),
        _ => d.schedule_ms = v.as_i64().unwrap(),
    };
    let get = |d: &super::Draft, k: &str| match k {
        "quote" => serde_json::to_value(&d.quote).unwrap(),
        "importance" => json!(d.importance),
        _ => json!(d.schedule_ms),
    };
    let untimed = |mut d: super::Draft| {
        d.time = 0;
        d
    };
    for (k, mine, theirs) in options {
        let kept = super::Draft {
            text: "the reply".into(),
            html: "<p>the reply</p>".into(),
            ..Default::default()
        };
        let mut back = held("the reply", "");
        back[k] = mine.clone();
        // The kept draft has none: filled, the text once.
        let (filled, joined) = box_beside_kept(back.clone(), Some(kept.clone())).unwrap();
        assert!(joined, "{k}: not its own");
        assert_eq!(get(&filled, k), mine, "{k}: filled from the box");
        assert_eq!(filled.text, "the reply", "{k}: the text once");
        let (again, _) = box_beside_kept(back.clone(), Some(filled.clone())).unwrap();
        assert_eq!(
            untimed(again),
            untimed(filled),
            "{k}: the second refusal changes nothing"
        );
        // The kept draft has another: both, the box's over it.
        let mut other = kept.clone();
        set(&mut other, k, &theirs);
        let (both, joined) = box_beside_kept(back.clone(), Some(other)).unwrap();
        assert!(joined, "{k}");
        assert_eq!(both.text, "the reply\nthe reply", "{k}: beside it");
        assert_eq!(get(&both, k), mine, "{k}: the box's over it");
        let (again, _) = box_beside_kept(back, Some(both.clone())).unwrap();
        assert_eq!(
            untimed(again),
            untimed(both),
            "{k}: the second refusal changes nothing"
        );
    }
}

/// A refused sign-in's writes, replayed in the order
/// a_refused_accounts_windows_go makes them (Codex on #976): the main
/// window's box open on a channel (`main_post`: its post composer's fields,
/// None when closed) and the channel's own window's new post
/// (`window_post`, its title alone). What the channel's draft holds after.
fn refusal_in_source_order(
    kept: Option<super::Draft>,
    main_post: Option<serde_json::Value>,
    window_post: &serde_json::Value,
) -> Option<super::Draft> {
    let src = include_str!("backend_qobject.rs");
    let f = &src[src
        .find("fn a_refused_accounts_windows_go() {")
        .expect("the refusal")..];
    let f = &f[..f.find("\n}\n").unwrap()];
    let mut steps: Vec<(usize, &str)> = [
        "c.boxes_save_due()",
        "c.drafts_due()",
        "seal_drafts_for_sign_in()",
        "forget_shown_account()",
    ]
    .iter()
    .filter_map(|s| f.find(s).map(|at| (at, *s)))
    .collect();
    steps.sort();
    const CHANNEL: &str = "19:general@thread.tacv2";
    let mut drafts: HashMap<String, super::Draft> =
        kept.map(|d| (CHANNEL.to_string(), d)).into_iter().collect();
    let mut sealed = false;
    // The main box saving as its leaving does (Conversation's saveDraft and
    // keepOptions): its options replace the draft's. It showed the
    // channel's draft and its text is unchanged, so no text is saved.
    let main_saves = |drafts: &mut HashMap<String, super::Draft>| {
        let options =
            json!({ "quote": null, "importance": "", "scheduleAt": 0, "post": main_post });
        super::box_options_into_drafts(drafts, CHANNEL, &options);
        super::options_into_drafts(drafts, CHANNEL, &options, 1_798_000_000_000);
    };
    for (_, step) in steps {
        match step {
            "c.boxes_save_due()" if !sealed => main_saves(&mut drafts),
            "c.drafts_due()" if !sealed => {
                // The channel's window's post (DraftKeys.keepPost).
                let mut back = held("", "");
                back["html"] = json!("");
                back["post"] = window_post.clone();
                if let Some((d, _)) = box_beside_kept(back, drafts.get(CHANNEL).cloned()) {
                    drafts.insert(CHANNEL.to_string(), d);
                }
            }
            "seal_drafts_for_sign_in()" => sealed = true,
            // The open chat goes: the main box leaves it.
            "forget_shown_account()" if !sealed => main_saves(&mut drafts),
            _ => {}
        }
    }
    drafts.remove(CHANNEL)
}

/// A channel's window's new post with its title alone, kept beside the
/// channel's draft at a refused sign-in, while the main window shows the
/// channel with its post composer closed: the title is still in the draft
/// once the main box has left the channel, whether the channel held a
/// draft or not. With the main composer open on another title, both
/// titles are kept (box_beside_kept). Codex on #976: the main box's leaving
/// came after the post was kept and replaced its fields.
#[test]
fn the_main_boxs_leaving_doesnt_undo_a_post_kept_beside() {
    let post = |subject: &str| json!({ "subject": subject, "title": "", "theme": "", "image": "", "replyPermission": "", "crossPost": [] });
    let title = refusal_in_source_order(None, None, &post("From the window"))
        .expect("the window's title alone is kept");
    assert_eq!(
        title.post.as_ref().map(|p| p["subject"].clone()),
        Some(json!("From the window")),
        "the window's title, the main composer closed"
    );
    let own = super::Draft {
        text: "the channel's own".into(),
        html: "<p>the channel's own</p>".into(),
        ..Default::default()
    };
    let beside = refusal_in_source_order(Some(own), None, &post("From the window"))
        .expect("the channel's draft");
    assert_eq!(beside.text, "the channel's own");
    assert_eq!(
        beside.post.as_ref().map(|p| p["subject"].clone()),
        Some(json!("From the window")),
        "the window's title beside the channel's draft"
    );
    let both = refusal_in_source_order(
        None,
        Some(post("From the main box")),
        &post("From the window"),
    )
    .expect("both posts");
    assert_eq!(
        both.post.as_ref().map(|p| p["subject"].clone()),
        Some(json!("From the main box")),
        "the main composer's title"
    );
    assert!(
        both.text.contains("From the window"),
        "the window's title too: {:?}",
        both.text
    );
}

// A held message's files that couldn't go (TASK-1083): the held messages
// are told where its message is now, under its id, once it's back there; and
// that they went when they did. (HeldMessages.qml's onHeldFilesBack.)
#[test]
fn a_held_messages_files_say_where_it_went() {
    assert_eq!(
        [
            Returned::Box,
            Returned::Kept,
            Returned::File,
            Returned::Nowhere
        ]
        .map(Returned::place),
        ["box", "draft", "", ""]
    );
    let src = include_str!("backend_chat.rs");
    let at = src.find("fn send_files_in(").unwrap();
    let body = &src[at..at + src[at..].find("\n    }\n").unwrap()];
    let back = body.find(".give_back_to(").expect("given back");
    let told = body
        .find("held_files_back(QString::from(id.as_str()), QString::from(to.place()))")
        .expect("told where");
    assert!(back < told, "told before it's back");
    // Let go first: its pictures' files stay while its held file names them.
    let went = body
        .find("held_files_sent(QString::from(id.as_str()))")
        .expect("told it went");
    let removed = body
        .find("Self::remove_uploaded_pictures(&pictures);")
        .expect("its pictures' files go");
    assert!(went < removed, "its pictures' files stay behind");
}

// A held message's file that leads elsewhere by then (a link put in its
// place) is asked for right before it's read, of the open file that's read
// then, and doesn't come back into the box as one to send again (what
// held::stands and held::opened answer: held_tests.rs).
#[test]
fn a_held_messages_file_is_asked_for_right_before_its_upload() {
    let src = include_str!("backend_chat.rs");
    let at = src.find("fn send_files_in(").unwrap();
    let body = &src[at..at + src[at..].find("\n    }\n").unwrap()];
    let asked = body
        .find("(Part::Local(_), None, Some(id)) => Some(held_file_opened(id, line)?),")
        .expect("asked before its upload");
    let read = body
        .find("api::files::upload_opened_for_chat(&client, &chat_id, p, opened)")
        .expect("the open file isn't what's uploaded");
    assert!(asked < read, "read before it's asked for");
    assert!(
        !body[asked..read].contains(".await"),
        "something is waited for between the check and the upload"
    );
    assert!(
        !body.contains("api::files::upload_for_chat("),
        "a file is read by its path"
    );
    assert!(
        body.contains("(Part::Local(_), Some(f)) => stamp_of(f.metadata()),"),
        "its size and time are the path's"
    );
    let left_out = body
        .find("held_file_stands(id, l)")
        .expect("left out of what comes back");
    assert!(left_out < body.find("draft[\"files\"] = json!(lines);").unwrap());
}

// A file goes by its whole name, a space at its end included: every way out
// of a box or a picker (Send, its pictures failed, an edit, a channel's and
// OneDrive's upload) reads its lines with link_gate::file_lines.
#[test]
fn every_way_a_picked_file_goes_keeps_its_whole_name() {
    let chat = include_str!("backend_chat.rs");
    let files = include_str!("backend_files.rs");
    for (src, head, end) in [
        (chat, "fn send_files_in(", "\n    }\n"),
        (chat, "fn pictures_failed_files_draft(", "\n}\n"),
        (chat, "    pub fn edit_message_with(", "\n    }\n"),
        (files, "    pub fn channel_files_change(", "\n    }\n"),
        (files, "    pub fn upload_to(", "\n    }\n"),
    ] {
        let at = src.find(head).unwrap_or_else(|| panic!("{head}"));
        let body = &src[at..at + src[at..].find(end).unwrap()];
        assert!(body.contains("link_gate::file_lines("), "{head}");
        assert!(!body.contains(".lines()"), "{head}");
    }
}

// What comes back of a held message: its own files' lines are asked, a
// cloud file's, an older file's and one uploaded already aren't paths.
#[test]
fn only_a_path_on_this_device_is_a_local_line() {
    for l in ["/x/report ", "file:///x/a", "/x/cloud:a"] {
        assert!(is_local_line(l), "{l}");
    }
    for l in ["cloud:{}", "reshare:{}", "uploaded:{}"] {
        assert!(!is_local_line(l), "{l}");
    }
}

// A held message with pictures (TASK-1083): they go up before it, and until
// then its held item is its only copy on disk. So it's let go only once the
// message has gone on (the outbox has it, or it's back in its box or draft),
// both when the pictures are up and when they couldn't go, on each way out
// of a chat's box: text, a clip, files.
#[test]
fn a_held_message_with_pictures_is_let_go_only_once_its_safe() {
    let src = include_str!("backend_chat.rs");
    let body = |head: &str| {
        let at = src.find(head).unwrap_or_else(|| panic!("{head}"));
        &src[at..at + src[at..].find("\n    }\n").unwrap()]
    };
    let in_turn = |body: &str, steps: &[&str]| {
        let mut from = 0;
        for s in steps {
            from += body[from..].find(s).unwrap_or_else(|| panic!("{s}")) + s.len();
        }
    };
    in_turn(
        body("fn send_rich_as("),
        &[
            "crate::held::preset_for(&send.chat)",
            ".upload_compose_pictures_or(",
            ".send_rich_as(waiting, media);",
            ".held_let_go(held, session);",
            ".rich_failed(back);",
            ".held_let_go(held_back, session);",
        ],
    );
    let clip = src
        .find("let held = crate::held::preset_for(&chat_id);")
        .unwrap();
    in_turn(
        &src[clip..],
        &[
            ".upload_compose_pictures_or(",
            ".send_clip(",
            ".give_back_to(back);",
            ".held_let_go(held, session);",
            ".give_back_to(back);",
            ".held_let_go(held_back, session);",
        ],
    );
    // (With files, posting them lets it go: only pictures that couldn't go
    // up do it here.)
    let files = body("fn send_chat_files_html_as(");
    in_turn(
        files,
        &[
            "crate::held::preset_for(&chat)",
            ".upload_compose_pictures_or(",
            ".give_back_to(RichBack {",
            ".held_let_go(held, session);",
        ],
    );
    assert_eq!(files.matches(".held_let_go(").count(), 1);
}
