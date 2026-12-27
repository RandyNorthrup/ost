// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A clip's files on this device from Send to delivery and after
//! (TASK-0995): the message as send_clip makes it, this profile's own
//! outbox and folders (in a home of the test's own) and the chat service's
//! answer (the engine's test server). The QObject's own steps run in the
//! integration flow tools/coverage/flows/chat_sent_files.

use super::*;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use teams_cli::api::outbox::{Outbox, Outgoing, SendState};
use teams_cli::private_fs::test_home::TestHome;
use teams_cli::test_support::{MockServer, Reply};

const CHAT: &str = "19:sentfiles@thread.v2";
pub(super) const MESSAGES: &str =
    "https://amer.ng.msg.teams.microsoft.com/v1/users/ME/conversations/";

pub(super) fn mode(p: &Path) -> u32 {
    std::fs::metadata(p).unwrap().permissions().mode() & 0o777
}

/// A clip as its box has it once stored, its recording and its picture in
/// this profile's recordings folder.
struct Clip {
    json: serde_json::Value,
    files: [PathBuf; 2],
}

fn clip(ms: u64) -> Clip {
    let dir = recordings_dir().unwrap();
    let files = [format!("clip-{ms}.mp4"), format!("frame-{ms}-0.jpg")].map(|n| {
        let f = crate::account_files::new_recorder_file(&dir, &n).unwrap();
        std::fs::write(&f, b"recorded").unwrap();
        f
    });
    clip_of(files)
}

fn clip_of(files: [PathBuf; 2]) -> Clip {
    let json = json!({
        "id": "0-wus-d10-0123456789abcdef0123456789abcdef",
        "url": "https://us-api.asm.skype.com/v1/objects/0-wus-d10-0123456789abcdef0123456789abcdef/views/video",
        "duration": 1000, "width": 1280, "height": 720,
        "path": format!("file://{}", files[0].display()),
        "thumb": format!("file://{}", files[1].display()),
    });
    Clip { json, files }
}

impl Clip {
    fn here(&self) -> bool {
        self.files.iter().all(|f| f.exists())
    }
    fn gone(&self) -> bool {
        self.files.iter().all(|f| f.symlink_metadata().is_err())
    }
    /// Its message to CHAT, made as send_clip and send_composed make it.
    fn message(&self) -> Outgoing {
        let (html, _, id) = clip_send_html(&self.json, "<p>look</p>", &[]).unwrap();
        let mut compose = options_compose(&json!({}));
        compose.ams_refs = clip_ams_refs(id, &[]);
        compose.local_files = clip_local_files(&self.json);
        compose_outgoing(
            &QString::from("[]"),
            CHAT,
            CHAT.into(),
            html,
            String::new(),
            compose,
        )
    }
}

pub(super) fn delivered(id: &str) -> Reply {
    Reply::json(
        201,
        json!({"OriginalArrivalTime": id.parse::<i64>().unwrap()}),
    )
    .header(
        "location",
        &format!(
            "https://amer.ng.msg.teams.microsoft.com/v1/users/ME/conversations/x/messages/{id}"
        ),
    )
}

fn state(o: &Outbox, chat: &str, cmid: &str) -> Option<SendState> {
    o.for_conversation(chat)
        .into_iter()
        .find(|m| m.client_message_id == cmid)
        .map(|m| m.state)
}

/// Waits for `o`'s changes until its message `cmid` in `chat` is `want`
/// (its files go in the step that says so).
pub(super) async fn until(o: &Outbox, chat: &str, cmid: &str, want: SendState) {
    let mut changes = o.changes();
    while state(o, chat, cmid) != Some(want) {
        changes.changed().await.unwrap();
    }
}

/// The recorder's files are owner-only before anything is written to them,
/// and what FFmpeg renders over one keeps that; a link at the name is
/// refused.
#[test]
fn a_recorders_file_is_owner_only_from_the_start() {
    let home = TestHome::new("recorder");
    let dir = recordings_dir().unwrap();
    assert!(dir.starts_with(home.path()));
    assert_eq!(mode(&dir), 0o700);
    for n in [
        "recording-1766400000000.mp4",
        "frame-1766400000000-0.jpg",
        "clip-1766400000000.mp4",
    ] {
        let f = crate::account_files::new_recorder_file(&dir, n).unwrap();
        assert_eq!(mode(&f), 0o600, "{n}");
    }
    let out = dir.join("clip-1766400000000.mp4");
    crate::clip_edit::render(
        "testsrc=size=64x64:rate=30:duration=0.3,format=yuv420p[v];\
         sine=frequency=440:sample_rate=48000:duration=0.3,\
         aformat=sample_fmts=fltp:sample_rates=48000:channel_layouts=stereo[a]",
        out.to_str().unwrap(),
        64,
        64,
    )
    .unwrap();
    assert!(std::fs::metadata(&out).unwrap().len() > 0);
    assert_eq!(mode(&out), 0o600, "rendered");
    // One of an earlier version's, open to others: closed.
    std::fs::set_permissions(&out, std::fs::Permissions::from_mode(0o644)).unwrap();
    crate::account_files::new_recorder_file(&dir, "clip-1766400000000.mp4").unwrap();
    assert_eq!(mode(&out), 0o600, "used again");
    let theirs = home.path().join("theirs.mp4");
    std::fs::write(&theirs, b"theirs").unwrap();
    std::os::unix::fs::symlink(&theirs, dir.join("clip-2.mp4")).unwrap();
    assert!(crate::account_files::new_recorder_file(&dir, "clip-2.mp4").is_err());
}

/// Sent: the files are there while it's on its way, gone once the service
/// has it.
#[tokio::test]
async fn a_clips_files_go_once_its_message_is_delivered() {
    let _home = TestHome::new("sent");
    let server = MockServer::start();
    server.sign_in();
    let c = clip(1_766_400_000_001);
    let files = c.files.clone();
    let (seen, posted) = std::sync::mpsc::channel();
    server.on("POST", MESSAGES, move |_| {
        seen.send(files.iter().all(|f| f.exists())).unwrap();
        delivered("1700000000001")
    });
    let (o, m) = (open_outbox(), c.message());
    let cmid = m.client_message_id.clone();
    o.submit(m);
    assert!(c.here(), "Send alone deletes nothing");
    until(&o, CHAT, &cmid, SendState::Delivered).await;
    assert!(posted.try_recv().unwrap(), "there while it was posted");
    assert!(c.gone(), "left behind by a delivered message");
}

/// Refused, the message waits in the outbox with its files; sent by Retry,
/// they go. Deleted instead, they go too.
#[tokio::test]
async fn a_failed_messages_files_wait_for_its_retry() {
    let _home = TestHome::new("retry");
    let server = MockServer::start();
    server.sign_in();
    server.sequence(
        "POST",
        MESSAGES,
        vec![
            Reply::text(403, "{}"),
            Reply::text(403, "{}"),
            delivered("1700000000002"),
        ],
    );
    let o = open_outbox();
    let (retried, deleted) = (clip(1_766_400_000_002), clip(1_766_400_000_003));
    let (mut ids, both) = (Vec::new(), [&retried, &deleted]);
    for c in both {
        let m = c.message();
        ids.push(m.client_message_id.clone());
        o.submit(m);
        until(&o, CHAT, ids.last().unwrap(), SendState::Error).await;
        assert!(c.here(), "a failed message lost its files");
    }
    // (A start in between keeps them too, however old: the outbox names
    // them.)
    for f in both.iter().flat_map(|c| &c.files) {
        aged(f, OLD);
    }
    clean_up_account_files();
    assert!(retried.here() && deleted.here());
    o.retry(&ids[0], None);
    assert!(retried.here(), "gone at Retry, before it went");
    until(&o, CHAT, &ids[0], SendState::Delivered).await;
    assert!(retried.gone() && deleted.here());
    o.delete(&ids[1]);
    assert!(deleted.gone());
}

/// Older than anything a start leaves for its age alone (hours).
const OLD: u64 = 8 * 24;

pub(super) fn aged(f: &Path, hours: u64) {
    std::fs::File::options()
        .write(true)
        .open(f)
        .unwrap()
        .set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(hours * 3600))
        .unwrap();
}

/// A file a draft still names, or another message not sent yet, outlives
/// the message that was sent with it; once neither does, the next start
/// takes it.
#[tokio::test]
async fn a_file_a_draft_or_an_unsent_message_names_stays() {
    let _home = TestHome::new("named");
    let server = MockServer::start();
    server.sign_in();
    server.on("POST", MESSAGES, |_| delivered("1700000000004"));
    let o = open_outbox();
    let (drafted, shared) = (clip(1_766_400_000_004), clip(1_766_400_000_005));
    let drafts = state_file(DRAFTS_STEM).unwrap();
    let draft = json!({"c": {"media": [
        {"path": drafted.json["path"]}, {"path": drafted.json["thumb"]}]}});
    teams_cli::private_fs::write_private(&drafts, draft.to_string().as_bytes()).unwrap();
    let mut waiting = shared.message();
    waiting.state = SendState::Error;
    waiting.queued = false;
    o.submit(waiting.clone());
    for c in [&drafted, &shared] {
        let m = c.message();
        let cmid = m.client_message_id.clone();
        o.submit(m);
        until(&o, CHAT, &cmid, SendState::Delivered).await;
    }
    assert!(drafted.here(), "a draft still names it");
    assert!(shared.here(), "an unsent message still names it");
    for f in &drafted.files {
        aged(f, OLD);
    }
    clean_up_account_files();
    assert!(drafted.here(), "the start's clean-up reads the drafts too");
    std::fs::write(&drafts, b"{}").unwrap();
    o.arrived(
        &o.for_conversation(CHAT)
            .into_iter()
            .filter(|m| m.state == SendState::Delivered)
            .map(|m| m.client_message_id)
            .collect::<Vec<_>>(),
    );
    clean_up_account_files();
    assert!(drafted.gone(), "named by nothing any more");
    o.delete(&waiting.client_message_id);
    assert!(shared.gone());
}

/// OST stopped between the message's delivery and the deleting: the next
/// start's outbox does it. One stopped before delivery keeps its files.
#[tokio::test]
async fn a_stop_in_between_is_made_good_at_the_next_start() {
    let _home = TestHome::new("crash");
    MockServer::start().sign_in();
    let (sent, waiting) = (clip(1_766_400_000_006), clip(1_766_400_000_007));
    let (mut s, mut w) = (sent.message(), waiting.message());
    s.state = SendState::Delivered;
    s.queued = false;
    w.state = SendState::Retrying;
    let kept = serde_json::to_vec(&[s, w]).unwrap();
    teams_cli::private_fs::write_private(&state_file(OUTBOX_STEM).unwrap(), &kept).unwrap();
    let _o = open_outbox();
    assert!(sent.gone(), "delivered before the stop");
    assert!(waiting.here(), "still to be sent");
}

/// Two profiles at once: a message sent in one takes its own files only,
/// never the other's of the same name nor one it is made to name; and a
/// start and a sign-out of one leave the other's.
#[tokio::test]
async fn another_running_profiles_files_stay() {
    let home = TestHome::new("two");
    let server = MockServer::start();
    server.sign_in();
    server.on("POST", MESSAGES, |_| delivered("1700000000008"));
    let first = clip(1_766_400_000_008);
    let first_unsent = first.message();
    let first_box = open_outbox();
    home.profile(Some("work"));
    let work = clip(1_766_400_000_008);
    assert_ne!(first.files[0], work.files[0]);
    let o = open_outbox();
    for c in [&work, &first] {
        let m = c.message();
        let cmid = m.client_message_id.clone();
        o.submit(m);
        until(&o, CHAT, &cmid, SendState::Delivered).await;
    }
    assert!(work.gone());
    assert!(first.here(), "another profile's files");
    for f in &first.files {
        aged(f, OLD);
    }
    clean_up_account_files();
    crate::account_files::remove_at_sign_out(None);
    assert!(first.here(), "another profile's sign-out");
    // The first profile's own message still goes with them.
    home.profile(None);
    let cmid = first_unsent.client_message_id.clone();
    first_box.submit(first_unsent);
    until(&first_box, CHAT, &cmid, SendState::Delivered).await;
    assert!(first.gone());
}

/// Sign-out takes the profile's recordings, sent or not, and the queue
/// that named them.
#[tokio::test]
async fn sign_out_takes_every_recording() {
    let home = TestHome::new("signout");
    MockServer::start().sign_in();
    let c = clip(1_766_400_000_009);
    let mut m = c.message();
    m.state = SendState::Error;
    m.queued = false;
    let o = open_outbox();
    o.submit(m);
    // (Saved by the person into Downloads: theirs.)
    let saved = home.path().join("Recording.mp4");
    std::fs::copy(&c.files[0], &saved).unwrap();
    crate::account_files::remove_at_sign_out(None);
    assert!(c.gone());
    assert!(!recordings_dir_path().exists());
    o.clear();
    assert!(o.for_conversation(CHAT).is_empty());
    assert_eq!(std::fs::read(saved).unwrap(), b"recorded");
}

fn recordings_dir_path() -> PathBuf {
    teams_cli::private_fs::account_root()
        .unwrap()
        .join("recordings")
}

/// The start's clean-up: a recording nothing names goes after 7 days; a
/// younger one, never sent (TASK-0973), a file OST didn't name and a link
/// (with what it points to) stay.
#[test]
fn a_start_takes_only_old_recordings_nothing_names() {
    let home = TestHome::new("sweep");
    let (old, young) = (clip(1_766_400_000_010), clip(1_766_400_000_011));
    let dir = recordings_dir().unwrap();
    let (theirs, target) = (dir.join("holiday.mp4"), home.path().join("clip-9.mp4"));
    let link = dir.join("clip-9.mp4");
    for f in [&theirs, &target] {
        std::fs::write(f, b"theirs").unwrap();
        aged(f, OLD);
    }
    std::os::unix::fs::symlink(&target, &link).unwrap();
    // (The link itself as old, or its age alone would keep it.)
    let touched = std::process::Command::new("touch")
        .args(["-h", "-d", "8 days ago"])
        .arg(&link)
        .status()
        .unwrap();
    assert!(touched.success());
    for f in &old.files {
        aged(f, 7 * 24);
    }
    for f in &young.files {
        aged(f, 6 * 24);
    }
    clean_up_account_files();
    assert!(old.gone(), "a week old, named by nothing");
    assert!(young.here(), "an unsent recording, six days old");
    assert!(theirs.exists(), "not a name OST gives");
    assert!(link.symlink_metadata().is_ok() && target.exists());
}

/// A sent message's file that is a symbolic link, or lies outside the
/// profile's folder: neither it nor what it points to is deleted.
#[tokio::test]
async fn a_link_is_never_followed_when_a_message_is_sent() {
    let home = TestHome::new("link");
    let server = MockServer::start();
    server.sign_in();
    server.on("POST", MESSAGES, |_| delivered("1700000000012"));
    let (target, mine) = (home.path().join("target.mp4"), home.path().join("me.jpg"));
    for f in [&target, &mine] {
        std::fs::write(f, b"theirs").unwrap();
    }
    let link = recordings_dir().unwrap().join("clip-12.mp4");
    std::os::unix::fs::symlink(&target, &link).unwrap();
    let c = clip_of([link.clone(), mine.clone()]);
    let (o, m) = (open_outbox(), c.message());
    let cmid = m.client_message_id.clone();
    o.submit(m);
    until(&o, CHAT, &cmid, SendState::Delivered).await;
    assert_eq!(std::fs::read(&target).unwrap(), b"theirs");
    assert_eq!(std::fs::read(&mine).unwrap(), b"theirs");
    assert!(link.symlink_metadata().is_ok());
}
