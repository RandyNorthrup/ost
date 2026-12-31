// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A message with files with a channel post's fields, other channels or a
//! time (TASK-1030, TASK-1075), against the engine's local test server:
//! what is asked of Teams for each, and what comes back to the box when it
//! can't go.

use super::super::super::NextPost;
use super::super::*;
use super::*;
use teams_cli::test_support::{MockServer, Reply};

const CHAT_SVC: &str = "https://amer.ng.msg.teams.microsoft.com";
const CSA: &str = "https://teams.microsoft.com/api/csa/amer/api/v1/teams/users/me/crossposts";
const AMS: &str = "https://us-api.asm.skype.com";
const CHANNEL: &str = "19:0123456789abcdef0123456789abcdef@thread.tacv2";
const OTHER: &str = "19:fedcba9876543210fedcba9876543210@thread.tacv2";
const CHAT: &str = "19:0123456789abcdef0123456789abcdef@thread.v2";

fn teams() -> QString {
    QString::default()
}

/// The records of a file from this device, a cloud file and one uploaded
/// for an earlier try.
fn records() -> Vec<Value> {
    ["device.txt", "cloud.docx", "earlier.pdf"]
        .iter()
        .map(|n| json!({ "fileName": n, "state": "active" }))
        .collect()
}

fn fields(extra: Value) -> NextPost {
    let mut v = json!({ "subject": "", "title": "", "theme": "", "image": "", "imageWidth": 0,
        "imageHeight": 0, "replyPermission": "", "crossPost": [] });
    for (k, x) in extra.as_object().unwrap() {
        v[k.as_str()] = x.clone();
    }
    NextPost::from_json(&v.to_string()).unwrap()
}

fn with(post: Option<Value>, schedule_ms: Option<i64>) -> FilesWith {
    FilesWith {
        post: post.map(fields),
        schedule_ms,
        ..Default::default()
    }
}

fn message(to: &str, with: &FilesWith) -> FilesMessage {
    FilesMessage::new(
        &teams(),
        to,
        "see <this>",
        None,
        None,
        with,
        teams_cli::auth::session(),
    )
}

fn later() -> i64 {
    teams_cli::clock::now_ms() + 3_600_000
}

/// A banner picture's file in a folder of this test's own.
fn banner(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("ost-files-post-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("banner.png");
    std::fs::write(&file, b"\x89PNG banner").unwrap();
    file
}

fn server() -> (MockServer, TeamsClient) {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    server.json(
        "POST",
        CHAT_SVC,
        201,
        json!({ "OriginalArrivalTime": 1, "id": "1797900001030" }),
    );
    server.json("POST", CSA, 201, json!({ "parentMessageId": "2000" }));
    server.json("POST", AMS, 201, json!({ "id": "0-wus-d1-ban" }));
    server.on("PUT", AMS, |_| Reply::status(201));
    (server, client)
}

/// The requests that post or schedule: (URL, body).
fn asked(server: &MockServer) -> Vec<(String, Value)> {
    server
        .requests()
        .iter()
        .filter(|r| r.url.starts_with(CHAT_SVC) || r.url.starts_with(CSA))
        .map(|r| (r.url.clone(), r.json()))
        .collect()
}

/// With nothing but files (a post's untouched composer too) the message is
/// what it always was, byte for byte.
#[tokio::test]
async fn files_alone_go_as_before() {
    let (server, client) = server();
    let body = |r: &teams_cli::test_support::Request| {
        let id = r.json()["clientmessageid"].as_str().unwrap().to_string();
        r.text().replace(&id, "ID")
    };
    api::files::send_with_files(&client, CHANNEL, "see <this>", records())
        .await
        .unwrap();
    api::files::send_with_files_marked(&client, CHANNEL, "see <this>", records(), "high")
        .await
        .unwrap();
    api::files::send_html_with_files_as(&client, CHANNEL, "<b>x</b>", records(), "", "[1]")
        .await
        .unwrap();
    for w in [
        with(None, None),
        with(Some(json!({ "subject": "  " })), None),
        with(Some(json!({ "threads": true })), None),
    ] {
        let mut m = message(CHANNEL, &w);
        assert!(!m.is_scheduled());
        let mut posted = false;
        m.send(&client, records(), &mut posted).await.unwrap();
        assert!(posted);
    }
    message(CHANNEL, &FilesWith::timed("high".into(), None))
        .send(&client, records(), &mut false)
        .await
        .unwrap();
    let mut rich = message(CHANNEL, &FilesWith::default());
    rich.rich = Some(("<b>x</b>".into(), "[1]".into()));
    rich.send(&client, records(), &mut false).await.unwrap();
    let sent: Vec<_> = server.requests_to(CHAT_SVC).iter().map(body).collect();
    assert_eq!(sent.len(), 8);
    for i in [3, 4, 5] {
        assert_eq!(sent[i], sent[0]);
    }
    assert_eq!(sent[6], sent[1]);
    assert_eq!(sent[7], sent[2]);
}

/// Every field a post's composer can set, now and at a time: one request,
/// with the field, the files' records and the text; other channels only
/// now, through the cross-post call alone.
#[tokio::test]
async fn a_posts_files_go_with_each_of_its_fields() {
    let file = banner("fields");
    let cases = [
        ("subject", json!({ "subject": "Plans" })),
        ("colour", json!({ "title": "All hands", "theme": "5" })),
        (
            "picture",
            json!({ "title": "All hands", "theme": "5", "image": file.to_string_lossy(),
                "imageWidth": 1200, "imageHeight": 300 }),
        ),
        ("replies", json!({ "replyPermission": "AuthorAndOwners" })),
        (
            "channels",
            json!({ "subject": "Plans", "crossPost": [OTHER] }),
        ),
        ("threads", json!({ "threads": true, "subject": "Plans" })),
    ];
    for (name, post) in cases {
        for at in [None, Some(later())] {
            let (server, client) = server();
            let mut m = message(CHANNEL, &with(Some(post.clone()), at));
            let sent = m.send(&client, records(), &mut false).await;
            let got = asked(&server);
            if name == "channels" && at.is_some() {
                // (Teams doesn't offer it; the box refuses it first.)
                assert!(sent.is_err());
                assert!(got.is_empty(), "{got:?}");
                continue;
            }
            sent.unwrap();
            assert_eq!(got.len(), 1, "{name}");
            let (url, body) = &got[0];
            let b = match at {
                Some(at) => {
                    assert_eq!(*url, format!("{CHAT_SVC}/v1/users/ME/drafts"));
                    assert_eq!(body["draftType"], "ScheduledDraft");
                    assert_eq!(body["draftDetails"]["sendAt"], at.to_string());
                    assert_eq!(body["innerThreadId"], CHANNEL);
                    &body["message"]
                }
                None if name == "channels" => {
                    assert_eq!(url, CSA);
                    assert_eq!(body["parentChannelId"], CHANNEL);
                    assert_eq!(body["channelIds"], json!([OTHER]));
                    assert!(body["message"].get("crossPostChannels").is_none());
                    &body["message"]
                }
                None => {
                    assert!(url.ends_with("/messages"), "{url}");
                    body
                }
            };
            let p = &b["properties"];
            assert_eq!(
                p["files"],
                serde_json::to_string(&records()).unwrap(),
                "{name}: the files"
            );
            assert_eq!(b["content"], "<p>see &lt;this&gt;</p>");
            let subject = post["subject"].as_str().unwrap_or_default();
            assert_eq!(p["subject"], subject, "{name}");
            let banner = post.get("theme").is_some();
            assert_eq!(p["title"], if banner { "All hands" } else { "" }, "{name}");
            let cards = p["cards"].as_str().unwrap();
            match name {
                "colour" => assert!(cards.contains(r#""colorTheme":"5""#), "{cards}"),
                "picture" => {
                    assert!(cards.contains("0-wus-d1-ban"), "{cards}");
                    assert_eq!(b["amsreferences"], json!(["0-wus-d1-ban"]));
                    let all = server.requests();
                    let up = all.iter().position(|r| r.method == "PUT").unwrap();
                    let went = all.iter().position(|r| r.url == *url).unwrap();
                    assert!(up < went, "the picture is up first");
                }
                _ => assert_eq!(cards, "[]", "{name}"),
            }
            assert_eq!(
                b.get("postType").and_then(|t| t.as_str()),
                match name {
                    "threads" => None,
                    "colour" | "picture" => Some("Announcement"),
                    _ => Some("Standard"),
                },
                "{name}"
            );
            assert_eq!(
                p.get("replyPermission").is_some(),
                name == "replies",
                "{name}"
            );
        }
    }
    let _ = std::fs::remove_dir_all(file.parent().unwrap());
}

/// Files with a time in a chat and in a post's thread: scheduled there,
/// with the box's HTML, mentions, quote, delivery option and pictures.
#[tokio::test]
async fn a_chats_and_a_threads_files_are_scheduled() {
    for to in [
        CHAT.to_string(),
        format!("{CHANNEL};messageid=1797900000001"),
    ] {
        let (server, client) = server();
        let at = later();
        let w = FilesWith {
            importance: "urgent".into(),
            schedule_ms: Some(at),
            pictures: (
                vec!["0-wus-d1-pic".into()],
                vec![("LEHV".into(), "0-wus-d1-pic".into())],
            ),
            ..Default::default()
        };
        let quote = api::messages::Quote {
            message_id: "1797900000001".into(),
            preview: "the question".into(),
            ..Default::default()
        };
        let mut m = FilesMessage::new(
            &teams(),
            &to,
            "",
            Some(("<p>QUOTE hi</p>".into(), "[1]".into())),
            Some(quote),
            &w,
            teams_cli::auth::session(),
        );
        assert!(m.is_scheduled());
        m.send(&client, records(), &mut false).await.unwrap();
        let got = asked(&server);
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].0, format!("{CHAT_SVC}/v1/users/ME/drafts"));
        assert_eq!(got[0].1["innerThreadId"], to);
        let b = &got[0].1["message"];
        assert_eq!(b["content"], "<p>QUOTE hi</p>", "its quote's card once");
        assert_eq!(b["amsreferences"], json!(["0-wus-d1-pic"]));
        let p = &b["properties"];
        assert_eq!(p["files"], serde_json::to_string(&records()).unwrap());
        assert_eq!(p["mentions"], "[1]");
        assert_eq!(p["importance"], "urgent");
        assert!(p["qtdMsgs"].to_string().contains("1797900000001"));
        assert!(p["blurHash"].to_string().contains("LEHV"));
    }
}

/// Files without a word, scheduled: the message is in the list as the
/// service gives it back, with its files, to edit or delete.
#[tokio::test]
async fn files_alone_are_in_the_scheduled_list() {
    for to in [CHAT, CHANNEL] {
        let (server, client) = server();
        let at = later();
        let mut m = FilesMessage::new(
            &teams(),
            to,
            "",
            None,
            None,
            &with(None, Some(at)),
            teams_cli::auth::session(),
        );
        m.send(&client, records(), &mut false).await.unwrap();
        let sent = asked(&server).remove(0).1;
        let mut draft = sent["message"].clone();
        for k in ["draftType", "innerThreadId", "draftDetails"] {
            draft[k] = sent[k].clone();
        }
        draft["id"] = "1794321304556".into();
        draft["from"] = "https://x/contacts/8:orgid:me".into();
        let list =
            api::scheduled::scheduled_from(&json!({ "drafts": [draft] }), "8:orgid:me", "Me");
        assert_eq!(list.len(), 1, "{to}");
        assert_eq!(
            (list[0].conversation.as_str(), list[0].send_at_ms),
            (to, at)
        );
        let names: Vec<_> = list[0].message.files.iter().map(|f| &f.name).collect();
        assert_eq!(names, ["device.txt", "cloud.docx", "earlier.pdf"]);
    }
}

/// A failure at each step asks for nothing after it, and the words say
/// whether the message may have gone.
#[tokio::test]
async fn a_failure_at_each_step_says_whether_it_may_have_gone() {
    let file = banner("fails");
    let picture = json!({ "title": "All hands", "theme": "5", "image": file.to_string_lossy(),
        "imageWidth": 1200, "imageHeight": 300 });
    let plans = json!({ "subject": "Plans" });
    let cross = json!({ "subject": "Plans", "crossPost": [OTHER] });
    // (The post's fields, its time, what fails and how, may it have gone.)
    let cases = [
        (picture.clone(), None, AMS, 500, false),
        (picture, Some(later()), AMS, 500, false),
        (plans.clone(), None, CHAT_SVC, 429, false),
        (plans.clone(), None, CHAT_SVC, 503, true),
        (plans.clone(), Some(later()), CHAT_SVC, 429, false),
        (plans, Some(later()), CHAT_SVC, 503, true),
        (cross.clone(), None, CSA, 429, false),
        (cross, None, CSA, 503, true),
    ];
    for (post, at, what, status, maybe) in cases {
        let (server, client) = server();
        server.on("POST", what, move |_| {
            let reply = Reply::json(status, json!({}));
            // (A longer wait than OST waits out: that ends a scheduled one
            // at once too, which else goes again, TASK-1002.)
            if status == 429 {
                return reply.header("retry-after", "301");
            }
            reply
        });
        let mut m = message(CHANNEL, &with(Some(post), at));
        let mut posted = false;
        let e = m.send(&client, records(), &mut posted).await.unwrap_err();
        let where_ = format!("{what} {status} {at:?}");
        assert_eq!(files_may_have_gone(&e, posted), maybe, "{where_}: {e:#}");
        assert_eq!(posted, what != AMS, "{where_}");
        assert_eq!(asked(&server).len(), usize::from(posted), "{where_}");
        let said = files_not_sent_text(Returned::Box, false, true, &[], maybe, Some(&e));
        let said = m.not_sent_words(Returned::Box, said);
        assert!(said.contains("back in its box"), "{said}");
        assert_eq!(said.contains("Couldn't confirm"), maybe, "{said}");
        assert_eq!(said.contains("scheduled."), maybe && at.is_some(), "{said}");
        assert_eq!(said.contains("banner"), what == AMS, "{said}");
    }
    let _ = std::fs::remove_dir_all(file.parent().unwrap());
}

/// Its time passed while its files went up: not sent at once, and Teams'
/// words for it.
#[tokio::test]
async fn a_time_that_passes_while_the_files_upload_sends_nothing() {
    let (server, client) = server();
    let at = teams_cli::clock::now_ms() - 1;
    let mut m = message(CHAT, &with(None, Some(at)));
    let mut posted = false;
    let e = m.send(&client, records(), &mut posted).await.unwrap_err();
    assert!(!posted);
    assert!(asked(&server).is_empty());
    let said = m.not_sent_words(
        Returned::Box,
        files_not_sent_text(Returned::Box, false, true, &[], false, Some(&e)),
    );
    assert_eq!(
        said,
        "Couldn't send the message with files: This message was scheduled for a time in the past. It's back in its box."
    );
}

/// Another account signed in while its files went up: nothing goes, with a
/// post's fields, a time or neither, and its files aren't named to it.
#[tokio::test]
async fn nothing_goes_under_another_account() {
    for w in [
        with(None, None),
        with(Some(json!({ "subject": "Plans" })), None),
        with(None, Some(later())),
    ] {
        let (server, client) = server();
        let mut m = message(CHANNEL, &w);
        let names = vec!["a.txt".to_string()];
        assert_eq!(m.names_to_say(Returned::Nowhere, names.clone()), names);
        m.session = m.session.wrapping_add(1);
        let mut posted = false;
        assert!(m.send(&client, records(), &mut posted).await.is_err());
        assert!(!posted);
        assert!(asked(&server).is_empty());
        assert!(m.names_to_say(Returned::Nowhere, names).is_empty());
    }
}

/// A file that's no longer on this device is named after whatever else is
/// said, a banner that didn't upload too; never to another account.
#[test]
fn gone_files_are_named_after_every_reason() {
    let gone = vec!["/home/a/plan.txt".to_string(), "/home/a/b.pdf".to_string()];
    let said = |m: &FilesMessage, to| {
        let said = files_not_sent_text(to, false, true, &[], false, None);
        m.with_gone_files(to, m.not_sent_words(to, said), &gone)
    };
    let mut m = message(CHANNEL, &with(Some(json!({ "subject": "Plans" })), None));
    assert_eq!(
        said(&m, Returned::Box),
        "Couldn't send the message with files. It's back in its box. No longer on this device: plan.txt, b.pdf"
    );
    m.banner_failed = true;
    assert_eq!(
        said(&m, Returned::Box),
        "Couldn't upload the banner picture. The post is back in its box. No longer on this device: plan.txt, b.pdf"
    );
    assert_eq!(
        m.with_gone_files(Returned::Box, "Told.".into(), &[]),
        "Told."
    );
    assert!(said(&m, Returned::Nowhere).contains("plan.txt"));
    m.session = m.session.wrapping_add(1);
    assert_eq!(
        said(&m, Returned::Nowhere),
        "Couldn't send the message with files."
    );
}

/// What goes back to the box, or its chat's kept draft: a post's fields
/// (a Threads channel's subject), the time, and files uploaded once.
#[test]
fn a_files_message_comes_back_whole() {
    let post = json!({ "subject": "Plans", "title": "All hands", "theme": "5", "image": "/tmp/b.png",
        "imageWidth": 1200, "imageHeight": 300, "replyPermission": "AuthorAndOwners", "crossPost": [OTHER] });
    let threads = json!({ "threads": true, "subject": "Plans" });
    let at = later();
    for (post, back) in [(post.clone(), post), (threads.clone(), threads)] {
        let w = FilesWith {
            post: NextPost::from_json(&post.to_string()),
            schedule_ms: Some(at),
            ..Default::default()
        };
        let mut d = files_back_draft("hi", None, "high");
        w.onto(&mut d);
        assert_eq!(d["post"], back);
        assert_eq!(d["scheduleAt"], at);
        assert!(returns_text(&d));
        let kept = returned_draft(d, Draft::default());
        assert_eq!(kept.post, Some(back));
        assert_eq!(kept.schedule_ms, at);
        assert_eq!(
            (kept.text.as_str(), kept.importance.as_str()),
            ("hi", "high")
        );
    }
    // Pictures that couldn't upload: the same, its files with it.
    let text = FilesText {
        html: "<p>hi</p>".into(),
        media: Vec::new(),
        quote: None,
    };
    let mut d = pictures_failed_files_draft("/tmp/a.txt", &text, "");
    with(Some(json!({ "subject": "Plans" })), Some(at)).onto(&mut d);
    assert_eq!(d["files"], json!(["/tmp/a.txt"]));
    assert_eq!(d["post"]["subject"], "Plans");
    assert_eq!(d["scheduleAt"], at);
    // Neither set: as before.
    let mut d = files_back_draft("hi", None, "");
    FilesWith::default().onto(&mut d);
    assert_eq!(d, files_back_draft("hi", None, ""));
}

/// What the box set goes with the files message Send makes, and with no
/// other; an untouched composer stays for a Loop component's own message.
#[test]
fn a_files_message_takes_what_its_box_set() {
    let mut chat = ChatRust::showing_for_tests(CHANNEL);
    let at = later();
    chat.next_post = Some(fields(json!({ "subject": "Plans" })));
    chat.next_schedule_ms = Some(at);
    chat.next_importance = "high".into();
    let (_, w) = chat.take_files_with();
    assert_eq!(w.post.as_ref().map(|p| p.subject.as_str()), Some("Plans"));
    assert_eq!((w.schedule_ms, w.importance.as_str()), (Some(at), "high"));
    // (A second Send right after it.)
    let (_, w) = chat.take_files_with();
    assert!(w.post.is_none() && w.schedule_ms.is_none() && w.importance.is_empty());
    chat.next_post = Some(fields(json!({ "threads": true })));
    let _ = chat.take_files_with();
    assert!(chat.next_post.as_ref().is_some_and(|p| p.threads));
}

/// Every way a message with files goes takes the time its box set, with its
/// post's fields where a box has them, and carries its pictures' references:
/// a time left behind would send it at once and schedule the next message.
/// One whose pictures can't upload comes back with both.
#[test]
fn every_way_with_files_takes_its_time() {
    let src = include_str!("backend_chat.rs");
    let body = |name: &str| {
        let at = src
            .find(&format!("    pub(super) fn {name}("))
            .or_else(|| src.find(&format!("    pub fn {name}(")))
            .unwrap();
        let b = &src[at..];
        b[..b.find("\n    }\n").unwrap()].to_string()
    };
    for name in ["send_files", "send_files_html"] {
        let b = body(name);
        assert!(b.contains("(quote, with) = "), "{name}");
        assert!(b.contains(".take_files_with()"), "{name}");
    }
    for name in [
        "send_chat_window_files",
        "send_chat_window_files_html",
        "send_thread_files_html",
    ] {
        let b = body(name);
        assert!(b.contains(".next_schedule_ms.take();"), "{name}");
        assert!(
            b.contains("FilesWith::timed(importance, schedule_ms)"),
            "{name}"
        );
    }
    for name in ["send_chat_files_html_as", "send_thread_files_html_as"] {
        let b = body(name);
        assert!(b.contains("with.onto(&mut draft);"), "{name}");
        let taken = b.find("with.pictures = ").unwrap();
        assert!(b[taken..].contains("            with,\n"), "{name}");
    }
}

/// A chat's own window sends its message at the time its box set, and no
/// later message takes it.
#[test]
fn a_chat_windows_message_takes_its_schedule() {
    let mut chat = ChatRust::showing_for_tests(CHANNEL);
    let at = later();
    chat.next_schedule_ms = Some(at);
    let send = chat.window_send(CHAT.into(), "<p>hi</p>".into(), Vec::new(), None);
    assert!(chat.next_schedule_ms.is_none());
    let (o, schedule) = chat.finish_rich(send, &[]).unwrap();
    assert_eq!(schedule, Some(at));
    assert_eq!(o.conversation_id, CHAT);
}

/// A chat's own window lists the messages scheduled in its chat, a
/// channel's windows the channel's, and neither another's.
#[test]
fn a_chat_windows_scheduled_messages_are_listed() {
    let windows = [format!("win:{CHAT}"), format!("{CHANNEL};messageid=1")];
    let shown = chat_logic::window_channels(&windows, |c| {
        window_lists(c, |c| c.ends_with("@thread.tacv2"))
    });
    for (conversation, listed) in [
        (CHAT, true),
        (CHANNEL, true),
        (OTHER, false),
        ("19:other@thread.v2", false),
    ] {
        assert_eq!(
            chat_logic::displayed(conversation, None, &shown),
            listed,
            "{conversation}"
        );
    }
}
