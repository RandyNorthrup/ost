// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! What the status line says of a picture that didn't upload: one
//! sentence, never the raw error or an address, and gone once the message
//! is sent (TASK-1023).

use super::{
    PictureTold, picture_lost_text, picture_not_sent_text, picture_told_ends, unreadable_picture,
};
use teams_cli::api;

const CHAT: &str = "19:0123456789abcdef0123456789abcdef@thread.v2";
const CHANNEL: &str = "19:0123456789abcdef0123456789abcdef@thread.tacv2";

/// One sentence for a person: a single line with one full stop, at its
/// end, and nothing of the request, the file or the error's own chain.
fn is_one_clear_sentence(said: &str) {
    assert!(said.ends_with('.') && !said.contains('\n'), "{said}");
    assert!(!said.contains(". "), "more than one sentence: {said}");
    for raw in [
        "http://",
        "https://",
        "asm.skype.com",
        "/v1/",
        "/home/",
        "Media ",
        "error sending",
        "client error",
        "os error",
        "expected value",
        "secret",
    ] {
        assert!(!said.contains(raw), "{raw} in: {said}");
    }
}

fn http(status: u16) -> anyhow::Error {
    anyhow::Error::new(api::client::HttpError {
        status,
        url: "https://eu-api.asm.skype.com/v1/objects/".into(),
        body: "{\"secret\":\"body\"}".into(),
        retry_after: None,
    })
    .context("Media create failed")
}

/// A refused upload says that the service refused it.
#[test]
fn a_refused_upload_is_one_clear_sentence() {
    for status in [400, 401, 403, 413, 429, 503] {
        is_one_clear_sentence(&picture_not_sent_text("upload", &http(status)));
    }
    assert_eq!(
        picture_not_sent_text("upload", &http(403)),
        "Couldn't send the picture: You don't have access to this."
    );
}

/// No network: the task's own case, with the real client's error.
#[tokio::test]
async fn an_upload_without_a_connection_is_one_clear_sentence() {
    // A local port nobody listens on (bound, then let go).
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let e = reqwest::Client::new()
        .post(format!("http://127.0.0.1:{port}/v1/objects/"))
        .send()
        .await
        .unwrap_err();
    let said = picture_not_sent_text(
        "upload",
        &anyhow::Error::new(e).context("Media create failed"),
    );
    is_one_clear_sentence(&said);
    assert_eq!(
        said,
        "Couldn't send the picture: Couldn't connect to the service."
    );
}

/// An error with no words for a person: only that it didn't go.
#[test]
fn an_error_of_our_own_isnt_shown() {
    let json = serde_json::from_str::<serde_json::Value>("<html>").unwrap_err();
    for e in [
        anyhow::anyhow!("No media store address for this account"),
        anyhow::anyhow!("refused host eu-api.asm.skype.com/v1/objects"),
        anyhow::anyhow!("error sending request for url (https://eu-api.asm.skype.com/v1/objects/)"),
        anyhow::Error::new(json).context("Media create reply"),
    ] {
        let said = picture_not_sent_text("upload", &e);
        is_one_clear_sentence(&said);
        assert_eq!(said, "Couldn't send the picture.");
    }
}

/// A picture whose file is gone or can't be read, found before the upload
/// or during it: Send's words, never the file error's.
#[test]
fn a_picture_file_that_cant_be_read_says_sends_words() {
    let io = std::io::Error::from_raw_os_error(2);
    let e = anyhow::Error::new(io).context("Reading the picture");
    assert_eq!(picture_not_sent_text("read", &e), picture_lost_text());
    // (Another file's trouble isn't the picture's: the sign-in's.)
    assert_eq!(
        picture_not_sent_text("sign-in", &e),
        "Couldn't send the picture."
    );
    let gone = std::env::temp_dir().join(format!("ost-pic-status-{}.png", std::process::id()));
    let picture = |path: String| api::messages::ComposeMedia {
        src: path.clone(),
        path,
        kind: "pasted".into(),
        ..Default::default()
    };
    for path in [&gone, &std::env::temp_dir()] {
        assert_eq!(
            unreadable_picture(&[picture(path.display().to_string())]),
            Some(picture_lost_text()),
            "{}",
            path.display()
        );
    }
}

/// The sentence goes once its chat's message has, a reply's by its
/// channel; never for another chat's message, nor when the status line
/// says something else by then.
#[test]
fn the_sentence_ends_with_its_own_chats_message_only() {
    let text = picture_not_sent_text("upload", &http(503));
    let told = |chat: &str| PictureTold {
        chat: chat.into(),
        text: text.clone(),
    };
    assert!(picture_told_ends(&told(CHAT), CHAT, &text));
    let reply = format!("{CHANNEL};messageid=1797900000009");
    assert!(picture_told_ends(&told(CHANNEL), &reply, &text));
    assert!(!picture_told_ends(&told(CHAT), CHANNEL, &text));
    assert!(!picture_told_ends(&told(CHAT), CHAT, "Uploading a.txt"));
    assert!(!picture_told_ends(&told(CHAT), CHAT, ""));
}

/// The body of `name` in backend_chat.rs.
fn body_of(name: &str) -> &'static str {
    let src = include_str!("backend_chat.rs");
    let at = ["(", "<"]
        .iter()
        .find_map(|after| src.find(&format!("    pub(super) fn {name}{after}")))
        .unwrap_or_else(|| panic!("no fn {name}"));
    let b = &src[at..];
    &b[..b.find("\n    }\n").unwrap()]
}

/// Every message handed to the outbox, or taken by Teams' scheduled
/// drafts, ends the sentence first; one that isn't taken leaves it.
#[test]
fn every_message_that_goes_ends_the_sentence() {
    let over = "picture_told_over(&o.conversation_id);";
    let src = include_str!("backend_chat.rs");
    let mut at = 0;
    let mut sent = 0;
    for (i, _) in src.match_indices("outbox().submit(o);") {
        // (From its own function's start: another function's line before
        // it, such as the schedule's, counts for nothing.)
        let own = [
            "\n    pub fn ",
            "\n    pub(super) fn ",
            "\n    fn ",
            "\nfn ",
        ]
        .iter()
        .filter_map(|h| src[..i].rfind(h))
        .max()
        .unwrap();
        assert!(
            src[at.max(own)..i].contains(over),
            "a message goes and the picture's sentence stays: …{}",
            &src[i.saturating_sub(300)..i]
        );
        at = i;
        sent += 1;
    }
    assert_eq!(sent, 3);
    let schedule = body_of("schedule_outgoing");
    let ok = &schedule[schedule.find("Ok(_) => {").unwrap()..];
    let (ok, err) = ok.split_at(ok.find("Err(e) => {").unwrap());
    assert!(ok.contains(over), "{ok}");
    assert!(!err.contains(over), "{err}");
}

/// Each way the upload step stops says one of the sentences above, noted
/// to end with the chat's next message; an upload that fails after the
/// sign-in changed says nothing to the next account.
#[test]
fn the_upload_step_shows_and_notes_only_these_sentences() {
    let up = body_of("upload_compose_pictures_or");
    assert!(!up.contains("short_error("), "{up}");
    assert_eq!(up.matches("core_status(").count(), 3, "{up}");
    assert_eq!(up.matches(".picture_told(&chat_id, ").count(), 3, "{up}");
    let failed = &up[up.find("Err(e) => {").unwrap()..];
    let check = failed
        .find("if session == teams_cli::auth::session() {")
        .expect("the sign-in is checked before the sentence is shown");
    assert!(check < failed.find("picture_not_sent_text(stage, &e)").unwrap());
    assert!(check < failed.find("core_status(").unwrap());
    // (With a Loop component, its own sentence, ended the same way.)
    let rich = body_of("rich_failed");
    assert!(rich.contains(".picture_told(&back.chat, why);"), "{rich}");
}
