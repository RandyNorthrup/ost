// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Pasted pictures from Send to delivery and after (TASK-0996), and the
//! other files kept for the account's sake until it signs out: the
//! message as send_rich_as makes it, this profile's own outbox and folders
//! (in a home of the test's own) and the chat service's answer. The
//! QObject's own steps run in the integration flow
//! tools/coverage/flows/chat_sent_files.

use super::sent_files_tests::{MESSAGES, aged, delivered, mode, until};
use super::*;
use std::path::PathBuf;
use teams_cli::api::messages::ComposeMedia;
use teams_cli::api::outbox::{Outgoing, SendState};
use teams_cli::private_fs::{self, test_home::TestHome};
use teams_cli::test_support::{MockServer, Reply};

const CHAT: &str = "19:sentpictures@thread.v2";
const PIC: &str = "0-wus-d10-0123456789abcdef0123456789abcdef";

/// A picture pasted into a box: its own file in this profile's pasted
/// folder.
fn pasted() -> PathBuf {
    let f = crate::account_files::new_picture_in(&pasted_dir().unwrap()).unwrap();
    std::fs::write(&f, b"png").unwrap();
    f
}

/// It as the box has it, uploaded.
fn media(f: &std::path::Path) -> ComposeMedia {
    let src = format!("file://{}", f.display());
    ComposeMedia {
        src: src.clone(),
        path: src,
        kind: "pasted".into(),
        title: "image".into(),
        width: 64,
        height: 48,
        id: PIC.into(),
        url: format!("https://us-api.asm.skype.com/v1/objects/{PIC}/views/imgo"),
        file_size: 3,
        ..Default::default()
    }
}

/// The box's message to CHAT with `pictures`, as send_rich_media and
/// send_rich_as make it once they're uploaded.
fn message(pictures: &[ComposeMedia]) -> Outgoing {
    let html: String = pictures
        .iter()
        .map(|m| format!("<img src=\"{}\" width=\"64\" height=\"48\">", m.src))
        .collect();
    let mut chat = ChatRust::showing_for_tests(CHAT);
    let send = chat
        .rich_send(format!("<p>see {html}</p>"), Vec::new())
        .unwrap();
    let (mut o, _) = chat.finish_rich(send, pictures).expect("it goes");
    o.local_files.extend(uploaded_picture_files(pictures));
    o
}

/// Sent, a pasted picture's file goes; refused, it waits for Retry.
#[tokio::test]
async fn a_pasted_pictures_file_goes_once_its_message_is_delivered() {
    let _home = TestHome::new("pasted-sent");
    let server = MockServer::start();
    server.sign_in();
    server.sequence(
        "POST",
        MESSAGES,
        vec![Reply::text(403, "{}"), delivered("1700000000101")],
    );
    let (f, o) = (pasted(), open_outbox());
    let m = message(&[media(&f)]);
    let cmid = m.client_message_id.clone();
    o.submit(m);
    assert!(f.exists(), "Send alone deletes nothing");
    until(&o, CHAT, &cmid, SendState::Error).await;
    assert!(f.exists(), "it waits for Retry");
    o.retry(&cmid, None);
    until(&o, CHAT, &cmid, SendState::Delivered).await;
    assert!(!f.exists(), "left behind by a delivered message");
}

/// Two pictures in the box, one taken out again before Send: undo could
/// still bring it back, so its file isn't the message's to delete. It goes
/// at a later start, once it's 7 days old and nothing names it.
#[tokio::test]
async fn one_taken_out_of_the_box_goes_at_a_later_start() {
    let _home = TestHome::new("pasted-undo");
    let server = MockServer::start();
    server.sign_in();
    server.on("POST", MESSAGES, |_| delivered("1700000000102"));
    let (sent, taken_out, o) = (pasted(), pasted(), open_outbox());
    let m = message(&[media(&sent)]);
    let cmid = m.client_message_id.clone();
    o.submit(m);
    until(&o, CHAT, &cmid, SendState::Delivered).await;
    assert!(!sent.exists() && taken_out.exists());
    aged(&taken_out, 6 * 24);
    clean_up_account_files();
    assert!(taken_out.exists(), "under 7 days old");
    aged(&taken_out, 7 * 24);
    let drafts = state_file(DRAFTS_STEM).unwrap();
    let draft = json!({"c": {"media": [media(&taken_out)]}});
    private_fs::write_private(&drafts, draft.to_string().as_bytes()).unwrap();
    clean_up_account_files();
    assert!(taken_out.exists(), "a draft names it");
    std::fs::remove_file(&drafts).unwrap();
    clean_up_account_files();
    assert!(!taken_out.exists());
}

/// A message with files doesn't go through the outbox: its pictures'
/// files go once it has, but not one a draft or a waiting message still
/// names, a link, or the person's own.
#[tokio::test]
async fn a_files_messages_pictures_go_but_not_one_still_named() {
    let home = TestHome::new("pasted-files");
    MockServer::start().sign_in();
    let (done, drafted, waiting) = (pasted(), pasted(), pasted());
    let (mine, target) = (home.path().join("me.png"), home.path().join("target.png"));
    for f in [&mine, &target] {
        std::fs::write(f, b"theirs").unwrap();
    }
    let link = pasted_dir()
        .unwrap()
        .join(format!("{}.png", uuid::Uuid::new_v4()));
    std::os::unix::fs::symlink(&target, &link).unwrap();
    let draft = json!({"c": {"media": [media(&drafted)]}});
    private_fs::write_private(
        &state_file(DRAFTS_STEM).unwrap(),
        draft.to_string().as_bytes(),
    )
    .unwrap();
    let mut m = message(&[media(&waiting)]);
    m.state = SendState::Error;
    m.queued = false;
    open_outbox().submit(m);
    let all = [&done, &drafted, &waiting, &mine, &link].map(|f| media(f));
    remove_picture_files(&all);
    assert!(!done.exists());
    assert!(drafted.exists(), "a draft names it");
    assert!(waiting.exists(), "a message still to be sent names it");
    assert!(mine.exists() && target.exists(), "the person's own");
    assert!(link.symlink_metadata().is_ok());
}

/// A message held since OST closed (TASK-1083) still shows pictures that
/// other messages were sent with, through the outbox or with files: their
/// files stay until the held one is let go. (Two pictures: the outbox's own
/// file still names the one it sent.)
#[tokio::test]
async fn a_picture_a_held_message_names_stays() {
    let _home = TestHome::new("pasted-held");
    let server = MockServer::start();
    server.sign_in();
    server.on("POST", MESSAGES, |_| delivered("1700000000104"));
    let (sent, with_files, o) = (pasted(), pasted(), open_outbox());
    let held = state_file(HELD_STEM).unwrap();
    let pictures = [media(&sent), media(&with_files)];
    let item = json!([{"id": "1", "chat": CHAT, "message": {"media": pictures}}]);
    private_fs::write_private(&held, item.to_string().as_bytes()).unwrap();
    let send = async || {
        let m = message(&[media(&sent)]);
        let cmid = m.client_message_id.clone();
        o.submit(m);
        until(&o, CHAT, &cmid, SendState::Delivered).await;
        remove_picture_files(&[media(&with_files)]);
    };
    send().await;
    assert!(sent.exists(), "sent: a held message names it");
    assert!(
        with_files.exists(),
        "sent with files: a held message names it"
    );
    std::fs::remove_file(&held).unwrap();
    send().await;
    assert!(!sent.exists() && !with_files.exists(), "nothing names them");
}

/// An announcement's drawn banner is uploaded like a pasted picture: its
/// file stays until the post has gone, then goes.
#[tokio::test]
async fn a_banners_file_goes_once_its_post_is_delivered() {
    let _home = TestHome::new("banner");
    let server = MockServer::start();
    let client = server.sign_in();
    server.json(
        "POST",
        "https://us-api.asm.skype.com/v1/objects",
        201,
        json!({ "id": PIC }),
    );
    server.json(
        "PUT",
        "https://us-api.asm.skype.com/v1/objects",
        201,
        json!({}),
    );
    server.on("POST", MESSAGES, |_| delivered("1700000000103"));
    let f = pasted();
    // (A post: to a channel.)
    let channel = "19:sentbanner@thread.tacv2";
    let mut m = message(&[]);
    m.conversation_id = channel.into();
    m.in_channel = true;
    let fields = json!({ "subject": "Plan", "title": "All hands", "theme": "3",
        "image": f.to_string_lossy(), "imageWidth": 1200, "imageHeight": 300,
        "replyPermission": "", "crossPost": [] });
    apply_post(
        &mut m,
        NextPost::from_json(&fields.to_string()).unwrap(),
        &QString::default(),
    );
    assert!(needs_banner_upload(&m));
    upload_banner(&client, &mut m).await.unwrap();
    assert!(f.exists(), "uploaded, not sent yet");
    let (o, cmid) = (open_outbox(), m.client_message_id.clone());
    o.submit(m);
    until(&o, channel, &cmid, SendState::Delivered).await;
    assert!(!f.exists(), "left behind by a delivered post");
}

/// Everything else kept for the account: owner-only where it's this
/// profile's, and gone at its sign-out, never another profile's nor what a
/// link in it points to.
#[test]
fn sign_out_takes_the_accounts_other_files() {
    let home = TestHome::new("others");
    let make = || {
        let dir = private_fs::account_dir("attachments").unwrap();
        let first = api::files::save_unique_private(&dir, "Agenda.pdf", b"%PDF").unwrap();
        let second = api::files::save_unique_private(&dir, "Agenda.pdf", b"%PDF").unwrap();
        for f in [&first, &second] {
            api::drive::record_copy(&dir, f.file_name().unwrap().to_str().unwrap());
        }
        let shot = new_feedback_dir().unwrap();
        let shot = crate::account_files::new_recorder_file(&shot, "Screenshot 1.png").unwrap();
        let face =
            crate::account_files::new_recorder_file(&capture_dir().unwrap(), "face-front.jpg")
                .unwrap();
        let (voicemail, _) = teams_cli::private_files::create_new_in(
            &private_fs::account_runtime_dir().unwrap(),
            "voicemail.mp3",
        )
        .unwrap();
        [first, second, shot, face, voicemail, pasted()]
    };
    let first = make();
    home.profile(Some("work"));
    let work = make();
    for f in first.iter().chain(&work) {
        assert_eq!(mode(f), 0o600, "{}", f.display());
        assert_eq!(mode(f.parent().unwrap()), 0o700, "{}", f.display());
    }
    let theirs = home.path().join("theirs");
    std::fs::create_dir(&theirs).unwrap();
    std::fs::write(theirs.join("photo.jpg"), b"theirs").unwrap();
    std::os::unix::fs::symlink(&theirs, capture_dir().unwrap().join("album")).unwrap();
    // (Both unchanged since OST wrote them: nothing to move to Downloads.)
    let r = crate::account_files::remove_at_sign_out(None);
    assert_eq!((r.moved, r.kept_in), (0, None));
    for f in &work {
        assert!(!f.exists(), "{}", f.display());
    }
    for f in &first {
        assert!(f.exists(), "another profile's: {}", f.display());
    }
    assert!(theirs.join("photo.jpg").exists());
}
