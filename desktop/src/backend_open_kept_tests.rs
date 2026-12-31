// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! What a whole select asks of the chat service (TASK-0935, TASK-1099): the
//! messages' load with everything that reads beside it (the members, the
//! meeting, the tabs, a channel's layout, the suggested replies, the
//! scheduled messages), listed by path and compared with the exact list
//! allowed; and that what changed, seen by a push or by the chat list only,
//! or while OST was closed, shows on the next open.

use super::*;
use serde_json::json;
use std::sync::{Arc, Mutex};
use teams_cli::api::drafts_kept::{When, for_open};
use teams_cli::api::thread_read::{Part, UNTOLD};
use teams_cli::test_support::{ME_OID, MockServer, Reply};

const CHAT_SVC: &str = "https://amer.ng.msg.teams.microsoft.com";
const BEE: &str = "8:orgid:0935b0b0-0000-4000-8000-000000000001";
const CAT: &str = "8:orgid:0935c0c0-0000-4000-8000-000000000002";
const M1: &str = "1797800000101";
const M2: &str = "1797800000102";

fn me() -> String {
    format!("8:orgid:{ME_OID}")
}

fn message(id: &str, from: &str) -> serde_json::Value {
    json!({ "id": id, "messagetype": "RichText/Html", "content": format!("<p>m{id}</p>"),
            "from": format!("https://x/v1/users/ME/contacts/{from}"), "imdisplayname": "Bee",
            "originalarrivaltime": "2026-12-20T10:00:00.000Z", "version": id })
}

/// The chat service as one chat's requests find it: the tests change it
/// between opens.
struct Service {
    members: Vec<String>,
    /// None: the chat has no thread (404).
    properties: Option<serde_json::Value>,
    messages: Vec<serde_json::Value>,
    /// What the messages delta brings.
    since: Vec<serde_json::Value>,
    /// The conversation's own properties.
    mine: serde_json::Value,
    saved: Vec<String>,
}

impl Service {
    fn pin(&mut self, id: Option<&str>) {
        let pins = id.map_or("[]".to_string(), |id| {
            json!([{ "itemId": id, "itemType": "Message" }]).to_string()
        });
        self.properties.as_mut().unwrap()["pinnedItems"] = json!(pins);
    }

    fn topic(&mut self, topic: &str) {
        self.properties.as_mut().unwrap()["topic"] = json!(topic);
    }
}

fn enc(id: &str) -> String {
    id.replace(':', "%3A").replace('@', "%40")
}

/// A chat on `server`.
struct Chat {
    id: String,
    now: Arc<Mutex<Service>>,
}

impl Chat {
    fn on(server: &MockServer, id: &str) -> Self {
        let now = Arc::new(Mutex::new(Service {
            members: vec![me(), BEE.into()],
            properties: Some(json!({ "topic": "Plans" })),
            messages: vec![message(M2, BEE), message(M1, BEE)],
            since: vec![],
            mine: json!({}),
            saved: vec![],
        }));
        let conv = format!("{CHAT_SVC}/v1/users/ME/conversations/{}", enc(id));
        let thread = format!("{CHAT_SVC}/v1/threads/{}", enc(id));
        let sync = format!(
            "{CHAT_SVC}/v1/users/ME/conversations/{id}/messages?startTime=1&syncState=open0935"
        );
        let on = |url: String, f: fn(&Service) -> Reply| {
            let now = now.clone();
            server.on("GET", &url, move |_| f(&now.lock().unwrap()));
        };
        {
            let (now, sync) = (now.clone(), sync.clone());
            server.on("GET", &format!("{conv}/messages"), move |_| {
                let s = now.lock().unwrap();
                Reply::json(
                    200,
                    json!({ "messages": s.messages, "_metadata": { "syncState": sync } }),
                )
            });
        }
        {
            let (now, next) = (now.clone(), sync.clone());
            server.on("GET", &sync, move |_| {
                let s = now.lock().unwrap();
                Reply::json(
                    200,
                    json!({ "messages": s.since, "_metadata": { "syncState": next } }),
                )
            });
        }
        on(format!("{conv}?"), |s| {
            Reply::json(200, json!({ "properties": s.mine }))
        });
        on(format!("{conv}/rcmetadata"), |s| {
            let list: Vec<_> = s
                .saved
                .iter()
                .map(|id| json!({ "rootMessageId": id, "rcMetadata": { "s": 1 } }))
                .collect();
            Reply::json(200, json!({ "rcMetadataList": list }))
        });
        on(format!("{thread}/consumptionhorizons"), |_| {
            Reply::json(200, json!({ "version": "1", "consumptionhorizons": [] }))
        });
        on(format!("{thread}?"), |s| match &s.properties {
            Some(p) => {
                let members: Vec<_> = s.members.iter().map(|m| json!({ "id": m })).collect();
                Reply::json(200, json!({ "members": members, "properties": p }))
            }
            None => Reply::json(404, json!({ "errorCode": 404 })),
        });
        Self { id: id.into(), now }
    }

    fn change(&self, f: impl FnOnce(&mut Service)) {
        f(&mut self.now.lock().unwrap());
    }

    /// Selected, the chat list's row naming the message `last` and the
    /// thread's stamp `stamp`: every reader of a select at once, then what
    /// comes once its messages are on screen (backend_chat.rs' select_chat,
    /// load_scheduled and Conversation.qml ask these).
    async fn select(&self, last: &str, stamp: &str) -> Shown {
        let row = RowNow {
            last: Some(last.into()),
            thread: Some(stamp.into()),
            read_at: list_read_at(),
        };
        self.select_row(row).await
    }

    async fn select_row(&self, row: RowNow) -> Shown {
        let chat = self.id.as_str();
        let client = TeamsClient::new().await.unwrap();
        read_at_open().lock().unwrap().remove(chat);
        want_replies(chat);
        expect(chat, true);
        let (messages, members, meeting, tabs) = tokio::join!(
            async {
                let loaded = load_messages(chat.into(), false, false, row).await;
                (loaded, sent_since(0))
            },
            members_with_presence(chat),
            api::chat_meeting(&client, chat),
            api::tab_add::thread_properties(&client, chat),
        );
        let (messages, before_shown) = messages;
        kept_pages().lock().unwrap().remove(chat);
        let left = loaded(chat);
        thread_read::opened(chat);
        let mark = crate::scheduled_cancels::tick();
        let asked = When {
            mark,
            ms: teams_cli::clock::now_ms(),
        };
        let (after, (drafts, read)) = tokio::join!(
            async {
                if left {
                    after_load(chat).await
                } else {
                    After::default()
                }
            },
            for_open(asked, api::drafts::page(&client)),
        );
        Shown {
            messages: messages.map(|(json, ..)| json),
            now: server_timelines()
                .lock()
                .unwrap()
                .get(chat)
                .map(|t| serde_json::to_string(t).unwrap())
                .unwrap_or_default(),
            members: members.ok(),
            topic: tabs
                .ok()
                .and_then(|p| p["topic"].as_str().map(str::to_string)),
            meeting: meeting.ok().flatten().map(|m| m.subject),
            pins: pinned_order().lock().unwrap().1.clone(),
            drafts: drafts.unwrap_or_default(),
            read_now: read.mark == mark,
            before_shown,
            after,
        }
    }

    /// OST closed and started again: nothing but the disk's.
    fn restart(&self) {
        let chat = self.id.as_str();
        server_timelines().lock().unwrap().remove(chat);
        open_extras().lock().unwrap().remove(chat);
        older_pages().lock().unwrap().remove(chat);
        newest_seen().lock().unwrap().remove(chat);
        cleared_history().lock().unwrap().remove(chat);
        forget_run_loads(chat);
        api::smart_replies::forget_for_tests(&me(), chat);
        // (As the start's list read says where you have read it to.)
        api::messages::remember_read_position(chat, 1);
    }

    /// Once the open's copy is on disk with its thread.
    async fn on_disk(&self, stamp: &str) {
        for _ in 0..200 {
            let kept = crate::timeline_cache::load_open(&self.id, &me()).and_then(|(_, o)| o);
            if kept.is_some_and(|o| o["thread"] == stamp && !o["sync"].is_null()) {
                return;
            }
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
        panic!("{} never reached the disk", self.id);
    }
}

/// What an open shows.
struct Shown {
    messages: anyhow::Result<String>,
    /// The kept timeline once all is read.
    now: String,
    members: Option<String>,
    topic: Option<String>,
    meeting: Option<String>,
    pins: Vec<String>,
    drafts: serde_json::Value,
    /// The drafts list was read for this open.
    read_now: bool,
    /// What had been asked by the time the messages could be shown.
    before_shown: Vec<String>,
    after: After,
}

impl Shown {
    fn has_member(&self, mri: &str) -> bool {
        // (Members without a name are left out: their profiles give one.)
        self.members.as_deref().unwrap_or_default().contains(mri)
    }
}

thread_local! {
    static SERVER: std::cell::RefCell<Option<Arc<MockServer>>> = const { std::cell::RefCell::new(None) };
}

/// The chat service's requests from the `from`th on, by what they ask.
fn sent_since(from: usize) -> Vec<String> {
    let server = SERVER.with(|s| s.borrow().clone()).unwrap();
    let mut out: Vec<String> = server
        .requests()
        .iter()
        .filter(|r| r.url.starts_with(CHAT_SVC))
        .skip(from)
        .map(|r| {
            let path = r.url.split('?').next().unwrap_or_default();
            let what = if path.ends_with("/v1/users/ME/drafts") {
                "drafts"
            } else if path.ends_with("/consumptionhorizons") {
                "read horizons"
            } else if path.ends_with("/rcmetadata") {
                "marks"
            } else if path.ends_with("/messages") {
                if r.url.contains("syncState=") {
                    "delta"
                } else {
                    "page"
                }
            } else if path.contains("/v1/threads/") && r.method == "GET" {
                "thread"
            } else if path.contains("/conversations/") && r.method == "GET" {
                "conversation"
            } else {
                return format!("{} {}", r.method, r.url);
            };
            what.to_string()
        })
        .collect();
    out.sort();
    out
}

/// One test's turn, server and folder.
struct Stage {
    _turn: tokio::sync::MutexGuard<'static, ()>,
    server: Arc<MockServer>,
    dir: std::path::PathBuf,
}

impl Stage {
    async fn new() -> Self {
        let turn = KEPT_OPEN_TURN.lock().await;
        let server = Arc::new(MockServer::start());
        server.sign_in();
        server.mint_tokens();
        SERVER.with(|s| *s.borrow_mut() = Some(server.clone()));
        let dir =
            std::env::temp_dir().join(format!("ost-open-kept-{}", uuid::Uuid::new_v4().simple()));
        std::fs::create_dir_all(&dir).unwrap();
        *crate::timeline_cache::TEST_DIR.lock().unwrap() = Some(dir.clone());
        // Everyone's name, so the members show.
        server.on(
            "POST",
            "https://teams.microsoft.com/api/mt/amer/",
            |r: &teams_cli::test_support::Request| {
                let ids: Vec<String> = serde_json::from_slice(&r.body).unwrap_or_default();
                let people: Vec<_> = ids
                    .iter()
                    .map(|m| json!({ "mri": m, "displayName": format!("Name of {m}") }))
                    .collect();
                Reply::json(200, json!({ "value": people }))
            },
        );
        server.json(
            "GET",
            &format!("{CHAT_SVC}/v1/users/ME/drafts"),
            200,
            json!({ "drafts": [] }),
        );
        note_list_read(losses_now());
        Self {
            _turn: turn,
            server,
            dir,
        }
    }

    fn count(&self) -> usize {
        self.server
            .requests()
            .iter()
            .filter(|r| r.url.starts_with(CHAT_SVC))
            .count()
    }

    fn drafts(&self, list: serde_json::Value) {
        self.server.json(
            "GET",
            &format!("{CHAT_SVC}/v1/users/ME/drafts"),
            200,
            json!({ "drafts": list }),
        );
    }
}

impl Drop for Stage {
    fn drop(&mut self) {
        // (Not left to the thread's end: the server's own drop clears other
        // things of this thread, which may be gone by then.)
        SERVER.with(|s| s.borrow_mut().take());
        *crate::timeline_cache::TEST_DIR.lock().unwrap() = None;
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// What a kept chat's open asks besides the read horizons: its thread, once,
/// when it shows something nothing says of when it changes.
fn again(id: &str) -> Vec<&'static str> {
    let mut shows = vec![Part::Tabs, Part::Picture];
    if id.starts_with("19:meeting_") {
        shows.push(Part::Meeting);
    }
    // (A 1:1 chat has no thread.)
    let untold = shows.iter().any(|p| UNTOLD.contains(p)) && !id.ends_with("@unq.gbl.spaces");
    if untold { vec!["thread"] } else { vec![] }
}

/// All a kept group chat's open asks, and `more`.
fn kept_open(more: &[&'static str]) -> Vec<&'static str> {
    sorted([&["read horizons"], &again("19:")[..], more].concat())
}

fn sorted(mut v: Vec<&str>) -> Vec<&str> {
    v.sort_unstable();
    v
}

/// TASK-1099 #1 and #2, TASK-0935 #1: a chat opened in full, again in the
/// run, and first after a start, with all that reads beside it. Kept: only
/// the read horizons, and beside them what nothing tells of ([`again`]).
/// First after a start: what changed since and the read horizons before its
/// messages show, the conversation and the marks after.
#[tokio::test]
async fn a_whole_select_asks_exactly_this() {
    let stage = Stage::new().await;
    let group = "19:open-group-net0935@thread.v2";
    let meeting = "19:meeting_open0935@thread.v2";
    let crowd = "19:open-crowd-net0935@thread.v2";
    let one = format!("19:{ME_OID}_c0c0c0c0-0935-0935-0935-c0c0c0c0c0c0@unq.gbl.spaces");
    let full = ["conversation", "marks", "page", "read horizons", "thread"];
    for (id, stamp) in [(group, "5/7"), (meeting, "5/7"), (crowd, "5/7"), (&one, "")] {
        let chat = Chat::on(&stage.server, id);
        // (What Teams doesn't read for more than 20 people: the horizons,
        // once OST knows the members.)
        let mut horizons = vec!["read horizons"];
        chat.change(|s| {
            if id == meeting {
                let m = json!({ "subject": "Weekly", "meetingJoinUrl": "https://teams.microsoft.com/l/meetup-join/x" });
                s.properties.as_mut().unwrap()["meeting"] = json!(m.to_string());
            }
            if id == crowd {
                s.members.extend((0..25).map(|i| format!("8:orgid:m{i}")));
            }
            if id == one {
                s.properties = None;
            }
        });
        if id == crowd {
            horizons.clear();
        }
        let kept = sorted([&horizons[..], &again(id)].concat());
        chat.restart();
        let from = stage.count();
        let shown = chat.select(M2, stamp).await;
        let mut want = full.to_vec();
        if id == group {
            want.push("drafts"); // (the run's first open)
        }
        assert_eq!(sent_since(from), sorted(want), "{id}: in full");
        assert!(shown.messages.as_ref().unwrap().contains(M2));

        for _ in 0..2 {
            let from = stage.count();
            let shown = chat.select(M2, stamp).await;
            assert_eq!(sent_since(from), kept, "{id}: kept");
            assert!(shown.messages.as_ref().unwrap().contains(M2));
            if id == one {
                continue;
            }
            assert!(shown.has_member(BEE), "{:?}", shown.members);
            assert_eq!(shown.topic.as_deref(), Some("Plans"));
            assert_eq!(
                shown.meeting.as_deref(),
                (id == meeting).then_some("Weekly")
            );
        }

        chat.on_disk(stamp).await;
        chat.restart();
        let from = stage.count();
        let before = sent_since(0);
        let shown = chat.select(M2, stamp).await;
        // (The 1:1: no stamp proves it has no thread still, so asked once.)
        let mut first = vec!["delta"];
        first.extend(&horizons);
        if id == one {
            first.push("thread");
        }
        let mut early = shown.before_shown.clone();
        for b in &before {
            early.remove(early.iter().position(|e| e == b).unwrap());
        }
        // (Asked beside the messages, which don't wait for it.)
        early.retain(|e| !again(id).contains(&e.as_str()));
        assert_eq!(early, sorted(first.clone()), "{id}: before it shows");
        first.extend(["conversation", "marks"]);
        first.extend(again(id));
        assert_eq!(sent_since(from), sorted(first), "{id}: after a start");
        if id != one {
            assert!(shown.has_member(BEE));
            assert_eq!(shown.topic.as_deref(), Some("Plans"));
        }

        // Again in that run: kept.
        let from = stage.count();
        chat.select(M2, stamp).await;
        assert_eq!(sent_since(from), kept, "{id}: kept, after a start");
    }
}

/// A rename, a member added and removed, a pin set and taken away: each
/// shows on the next open, (a) made while the chat is open and (b) while
/// another is (a push names it), (c) made while OST was closed, or with no
/// push (the row's stamp moved). The thread is read once for it.
#[tokio::test]
async fn a_changed_thread_shows_on_the_next_open() {
    type Change = (&'static str, fn(&mut Service), fn(&Shown) -> bool);
    let changes: [Change; 5] = [
        (
            "renamed",
            |s| s.topic("New"),
            |o| o.topic.as_deref() == Some("New"),
        ),
        (
            "a member added",
            |s| s.members.push(CAT.into()),
            |o| o.has_member(CAT),
        ),
        (
            "a member removed",
            |s| s.members.retain(|m| m != BEE),
            |o| !o.has_member(BEE) && o.has_member(CAT),
        ),
        (
            "a pin",
            |s| s.pin(Some(M1)),
            |o| o.pins == [M1] && o.messages.as_ref().unwrap().contains("\"pinned\":true"),
        ),
        ("no pin", |s| s.pin(None), |o| o.pins.is_empty()),
    ];
    let stage = Stage::new().await;
    for how in ["open", "another open", "closed", "no push"] {
        let id = format!("19:changed-{}-net0935@thread.v2", how.replace(' ', ""));
        let chat = Chat::on(&stage.server, &id);
        let other = Chat::on(
            &stage.server,
            &format!("19:other-{id}").replace("19:other-19:", "19:other-"),
        );
        chat.restart();
        other.restart();
        let mut version = 5;
        chat.select(M2, &format!("{version}/1")).await;
        for (what, change, shows) in &changes {
            if how == "another open" {
                other.select(M2, "1/1").await;
            }
            if how == "closed" {
                chat.on_disk(&format!("{version}/1")).await;
            }
            chat.change(change);
            let was = format!("{version}/1");
            match how {
                // The open chat's push: its roster and its page again
                // (backend_chat.rs' apply of a pushed thread update).
                "open" => {
                    api::forget_members(&id);
                    note_chats_pushed(std::slice::from_ref(&id));
                    let row = RowNow {
                        last: Some(M2.into()),
                        thread: Some(was.clone()),
                        read_at: list_read_at(),
                    };
                    load_messages(id.clone(), false, false, row).await.unwrap();
                    other.select(M2, "1/1").await;
                }
                "another open" => note_chats_pushed(std::slice::from_ref(&id)),
                "closed" => {
                    version += 1;
                    chat.restart();
                }
                _ => version += 1,
            }
            // (By a push alone the row still gives the old stamp.)
            let stamp = format!("{version}/1");
            let from = stage.count();
            let shown = chat.select(M2, &stamp).await;
            assert!(shows(&shown), "{what}, {how}: {:?}", shown.members);
            let threads = sent_since(from).iter().filter(|s| *s == "thread").count();
            assert_eq!(threads, 1, "{what}, {how}");
            // And stays, with nothing more read.
            let from = stage.count();
            let shown = chat.select(M2, &stamp).await;
            assert!(shows(&shown), "{what}, {how}: again");
            assert_eq!(sent_since(from), kept_open(&[]), "{what}, {how}: again");
        }
    }
}

/// A tab added, a meeting moved and a group picture set, with nothing that
/// says so (no push, the row's stamp as before): each shows on the next open,
/// by one read of the thread, which the messages don't wait for.
#[tokio::test]
async fn what_nothing_tells_of_shows_on_the_next_open() {
    let stage = Stage::new().await;
    let id = "19:meeting_untold0935@thread.v2";
    let chat = Chat::on(&stage.server, id);
    let meeting = |subject: &str| {
        json!({ "subject": subject, "meetingJoinUrl": "https://teams.microsoft.com/l/meetup-join/x" })
            .to_string()
    };
    chat.change(|s| s.properties.as_mut().unwrap()["meeting"] = json!(meeting("Weekly")));
    chat.restart();
    let shown = chat.select(M2, "5/7").await;
    assert_eq!(shown.meeting.as_deref(), Some("Weekly"));
    assert_eq!(api::thread_picture(id), None);
    for (how, subject) in [("again", "Moved"), ("after a start", "Moved twice")] {
        if how == "after a start" {
            chat.on_disk("5/7").await;
            chat.restart();
        }
        let picture = format!("https://x/{}", subject.len());
        chat.change(|s| {
            let p = s.properties.as_mut().unwrap();
            // (Shown::topic is what the tabs' reader got.)
            p["topic"] = json!(subject);
            p["meeting"] = json!(meeting(subject));
            p["picture"] = json!(format!("URL@{picture}"));
        });
        let from = stage.count();
        let shown = chat.select(M2, "5/7").await;
        assert_eq!(shown.topic.as_deref(), Some(subject), "the tabs, {how}");
        assert_eq!(shown.meeting.as_deref(), Some(subject), "{how}");
        assert_eq!(api::thread_picture(id), Some(picture), "{how}");
        let reads = sent_since(from).iter().filter(|s| *s == "thread").count();
        assert_eq!(reads, 1, "{how}");
    }

    let answered = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let done = answered.clone();
    let thread = format!("{CHAT_SVC}/v1/threads/{}?", enc(id));
    stage.server.on("GET", &thread, move |_| {
        std::thread::sleep(std::time::Duration::from_millis(500));
        done.store(true, Ordering::SeqCst);
        Reply::json(200, json!({ "members": [], "properties": {} }))
    });
    let row = RowNow {
        last: Some(M2.into()),
        thread: Some("5/7".into()),
        read_at: list_read_at(),
    };
    let client = TeamsClient::new().await.unwrap();
    read_at_open().lock().unwrap().remove(id);
    expect(id, true);
    let (shown_first, tabs) = tokio::join!(
        async {
            let loaded = load_messages(id.into(), false, false, row).await;
            loaded.is_ok() && !answered.load(Ordering::SeqCst)
        },
        api::tab_add::thread_properties(&client, id),
    );
    thread_read::opened(id);
    assert!(shown_first && answered.load(Ordering::SeqCst));
    assert_eq!(tabs.unwrap(), json!({}));
}

/// A history removed and a message saved while OST was closed: the first
/// open shows the kept copy, then takes the removed messages away and marks
/// the saved one, on screen and in what is kept.
#[tokio::test]
async fn a_history_removed_while_closed_goes_once_the_copy_is_on_screen() {
    let stage = Stage::new().await;
    let id = "19:removed-net0935@thread.v2";
    let chat = Chat::on(&stage.server, id);
    chat.restart();
    chat.select(M2, "5/7").await;
    chat.on_disk("5/7").await;
    chat.restart();
    chat.change(|s| {
        s.mine = json!({ "clearHistoryTime": M1 });
        s.saved = vec![M2.into()];
    });
    let shown = chat.select(M2, "5/7").await;
    assert!(shown.after.changed);
    assert!(!shown.now.contains(&format!("m{M1}")), "{}", shown.now);
    assert!(shown.now.contains("\"saved\":true"), "{}", shown.now);
    // In this run and for the next.
    let from = stage.count();
    let again = chat.select(M2, "5/7").await;
    assert_eq!(sent_since(from), kept_open(&[]));
    assert_eq!(
        again.after,
        After {
            changed: false,
            replies: true
        }
    );
    let messages = again.messages.as_ref().unwrap();
    assert!(!messages.contains(&format!("m{M1}")) && messages.contains("\"saved\":true"));
    for _ in 0..200 {
        let kept = crate::timeline_cache::load(id, &me()).unwrap();
        if kept.len() == 1 {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    let (kept, open) = crate::timeline_cache::load_open(id, &me()).unwrap();
    assert_eq!(kept.len(), 1, "the removed message is still on disk");
    assert_eq!(open.unwrap()["cleared"], M1.parse::<u64>().unwrap());

    // Removed while it runs: the push names the chat, read in full.
    chat.change(|s| s.mine = json!({ "clearHistoryTime": M2 }));
    note_chats_pushed(&[id.to_string()]);
    let shown = chat.select(M2, "5/7").await;
    assert_eq!(shown.messages.as_ref().unwrap(), "[]");
}

/// The late reads that fail are asked again on the next open, and until
/// then the kept marks stand; a write of ours meanwhile isn't undone by them.
#[tokio::test]
async fn late_reads_that_fail_or_are_overtaken_are_asked_again() {
    let stage = Stage::new().await;
    let id = "19:late-fails-net0935@thread.v2";
    let conv = format!("{CHAT_SVC}/v1/users/ME/conversations/{}", enc(id));
    let chat = Chat::on(&stage.server, id);
    chat.restart();
    chat.change(|s| s.saved = vec![M1.into()]);
    chat.select(M2, "5/7").await;
    chat.on_disk("5/7").await;
    chat.restart();
    let failing = Arc::new(std::sync::atomic::AtomicBool::new(true));
    let (now, fails) = (chat.now.clone(), failing.clone());
    stage
        .server
        .on("GET", &format!("{conv}/rcmetadata"), move |_| {
            if fails.load(Ordering::SeqCst) {
                return Reply::json(500, json!({}));
            }
            let saved = now.lock().unwrap().saved.clone();
            let list: Vec<_> = saved
                .iter()
                .map(|id| json!({ "rootMessageId": id, "rcMetadata": { "s": 1 } }))
                .collect();
            Reply::json(200, json!({ "rcMetadataList": list }))
        });
    let shown = chat.select(M2, "5/7").await;
    assert!(shown.now.contains("\"saved\":true"), "the kept mark stands");
    failing.store(false, Ordering::SeqCst);
    chat.change(|s| s.saved.clear());
    let from = stage.count();
    let shown = chat.select(M2, "5/7").await;
    assert_eq!(sent_since(from), kept_open(&["conversation", "marks"]));
    assert!(!shown.now.contains("\"saved\":true"), "{}", shown.now);
    let from = stage.count();
    chat.select(M2, "5/7").await;
    assert_eq!(sent_since(from), kept_open(&[]));

    // Saved here while the late read is on its way with what was before.
    chat.on_disk("5/7").await;
    chat.restart();
    opened_from_disk(id, true);
    server_timelines()
        .lock()
        .unwrap()
        .insert(id.into(), crate::timeline_cache::load(id, &me()).unwrap());
    stage.server.on("GET", &format!("{conv}/rcmetadata"), |_| {
        std::thread::sleep(std::time::Duration::from_millis(150));
        Reply::json(200, json!({ "rcMetadataList": [] }))
    });
    stage.server.json("PUT", &conv, 200, json!({}));
    let client = TeamsClient::new().await.unwrap();
    let save = async {
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        api::msgactions::set_following(&client, id, M1, true)
            .await
            .unwrap();
    };
    let (after, ()) = tokio::join!(after_load(id), save);
    assert!(!after.changed);
    assert!(opens().late.contains_key(id), "asked again next time");
}

/// Before the chat list is read, and once pushes were lost, nothing shows
/// that the kept thread and history stand: they're read, before the first
/// picture. In a run a thread read since the last loss still stands.
#[tokio::test]
async fn nothing_kept_is_trusted_before_the_list_is_read() {
    let stage = Stage::new().await;
    let chat = Chat::on(&stage.server, "19:early-net0935@thread.v2");
    chat.restart();
    chat.select(M2, "5/7").await;
    chat.on_disk("5/7").await;
    chat.restart();
    // (Trouter's first connect reports a loss after every start's read.)
    note_pushes_lost();
    let from = stage.count();
    let before = sent_since(0);
    let shown = chat.select(M2, "5/7").await;
    // (Before the messages show: a removed history doesn't show first.)
    for what in ["conversation", "marks", "thread"] {
        let asked = |l: &[String]| l.iter().filter(|s| *s == what).count();
        assert_eq!(asked(&shown.before_shown), asked(&before) + 1, "{what}");
    }
    let all = [
        "conversation",
        "delta",
        "drafts",
        "marks",
        "read horizons",
        "thread",
    ];
    // (The drafts too: their push may be among the lost.)
    teams_cli::api::missing::forget_all();
    let sent = sent_since(from);
    assert!(sent.iter().all(|s| all.contains(&s.as_str())), "{sent:?}");
    assert!(
        ["thread", "conversation", "marks"]
            .iter()
            .all(|w| sent.iter().any(|s| s == w))
    );
    assert!(!shown.after.changed);
    let from = stage.count();
    chat.select(M2, "5/7").await;
    assert_eq!(sent_since(from), kept_open(&["drafts"]));
    // No row yet at all (the first seconds of a run).
    chat.on_disk("5/7").await;
    chat.restart();
    let from = stage.count();
    chat.select_row(RowNow::default()).await;
    let sent = sent_since(from);
    assert_eq!(
        sent,
        ["conversation", "delta", "marks", "read horizons", "thread"]
    );
    note_list_read(losses_now());
}

/// Two quick opens of A, B, A: the last A shows A's, and nothing is read
/// for it that the first read already.
#[tokio::test]
async fn quick_opens_back_and_forth_read_each_chat_once() {
    let stage = Stage::new().await;
    let a = Chat::on(&stage.server, "19:quick-a-net0935@thread.v2");
    let b = Chat::on(&stage.server, "19:quick-b-net0935@thread.v2");
    b.change(|s| s.topic("B's"));
    a.restart();
    b.restart();
    let from = stage.count();
    let first = a.select(M2, "5/7").await;
    let (_, second) = (b.select(M2, "5/7").await, a.select(M2, "5/7").await);
    for shown in [first, second] {
        assert_eq!(shown.topic.as_deref(), Some("Plans"));
        assert!(shown.has_member(BEE));
    }
    let sent = sent_since(from);
    assert_eq!(
        sent.iter().filter(|s| *s == "thread").count(),
        2 + again(&a.id).len(),
        "{sent:?}"
    );
    assert_eq!(
        sent.iter().filter(|s| *s == "drafts").count(),
        1,
        "{sent:?}"
    );
    // A B left while it loads: what waits for it goes on once A is chosen.
    expect(&b.id, true);
    read_at_open().lock().unwrap().remove(&b.id);
    expect(&b.id, true);
    let shown = tokio::join!(members_with_presence(&b.id), a.select(M2, "5/7")).0;
    assert!(shown.unwrap().contains(BEE));
}

/// With no network the kept chat shows all it had; the page-less open fails
/// as before (the pane offers Retry).
#[tokio::test]
async fn a_kept_chat_shows_with_no_network() {
    let stage = Stage::new().await;
    let chat = Chat::on(&stage.server, "19:offline-net0935@thread.v2");
    chat.change(|s| s.pin(Some(M1)));
    chat.restart();
    chat.select(M2, "5/7").await;
    stage.server.go_offline();
    let shown = chat.select(M2, "5/7").await;
    assert!(shown.messages.as_ref().unwrap().contains(M2));
    assert_eq!(shown.topic.as_deref(), Some("Plans"));
    assert_eq!(shown.pins, [M1]);
    assert_eq!(shown.drafts["drafts"], json!([]));
    assert!(!shown.read_now);
    // A chat never read has nothing to show.
    let new = Chat::on(&stage.server, "19:offline-new-net0935@thread.v2");
    let shown = new.select(M2, "5/7").await;
    assert!(shown.messages.is_err());
}

/// Someone you no longer share a chat with: the service refuses its thread,
/// and nothing kept of it shows once a push or the list has said so.
#[tokio::test]
async fn a_chat_you_were_removed_from_shows_no_kept_members() {
    let stage = Stage::new().await;
    let id = "19:removed-from-net0935@thread.v2";
    let chat = Chat::on(&stage.server, id);
    chat.restart();
    assert!(chat.select(M2, "5/7").await.has_member(BEE));
    stage.server.json(
        "GET",
        &format!("{CHAT_SVC}/v1/threads/{}?", enc(id)),
        403,
        json!({ "message": "You don't have access to this" }),
    );
    note_chats_pushed(&[id.to_string()]);
    let shown = chat.select(M2, "5/7").await;
    assert_eq!((shown.members, shown.topic), (None, None));
}

/// The scheduled messages an open shows: read once in a run, then again
/// when one was made elsewhere (its push), and after a start.
#[tokio::test]
async fn a_scheduled_message_made_elsewhere_shows_on_the_next_open() {
    let stage = Stage::new().await;
    let chat = Chat::on(&stage.server, "19:scheduled-net0935@thread.v2");
    chat.restart();
    let shown = chat.select(M2, "5/7").await;
    assert!(shown.read_now);
    let later = teams_cli::clock::now_ms() + 86_400_000;
    let row = json!([{ "id": "1700000000001", "content": "<p>later</p>", "draftType": "ScheduledDraft",
                       "innerThreadId": chat.id, "draftDetails": { "sendAt": later.to_string() } }]);
    stage.drafts(row.clone());
    assert_eq!(chat.select(M2, "5/7").await.drafts["drafts"], json!([]));
    teams_cli::api::missing::changed(teams_cli::api::missing::What::Drafts);
    let shown = chat.select(M2, "5/7").await;
    assert!(shown.read_now);
    assert_eq!(shown.drafts["drafts"], row);
    // The next start reads them for its first open.
    let client = TeamsClient::new().await.unwrap();
    teams_cli::api::drafts_kept::forget_for_tests(&client);
    assert!(chat.select(M2, "5/7").await.read_now);
}

/// A kept list counts as read when it was read: the row of a message whose
/// cancel was answered since stays out, though the list still has it, and
/// goes only by one read after that; an edit's message isn't judged gone by
/// it twice.
#[tokio::test]
async fn a_kept_list_is_no_news_of_a_later_cancel() {
    use crate::scheduled_cancels::{
        Pending, add, cancelled_now, decorate, forget_cancelled, settle, tick,
    };
    let stage = Stage::new().await;
    let client = TeamsClient::new().await.unwrap();
    let id = "1700000009935";
    let later = teams_cli::clock::now_ms() + 86_400_000;
    stage.drafts(json!([]));
    let ask = || When {
        mark: tick(),
        ms: teams_cli::clock::now_ms(),
    };
    let open = |asked: When| for_open(asked, api::drafts::page(&client));
    let (_, first) = open(ask()).await;
    assert!(first_look(first));
    add(Pending {
        id: id.into(),
        conversation: "19:x@thread.v2".into(),
        send_at_ms: later,
        account: me(),
        row: json!({}),
        edit: None,
    });
    settle(id, Some(cancelled_now()));
    let hidden = || {
        let mut rows = vec![json!({ "id": id })];
        decorate(&mut rows, false, |_| true);
        rows.is_empty()
    };
    // Taken again after the cancel: from before it, whatever it lacks.
    let (page, read) = open(ask()).await;
    let page = page.unwrap();
    assert_eq!(read, first);
    assert!(!first_look(read));
    forget_cancelled(&page, read.mark, read.ms);
    assert!(hidden(), "an old list put the cancelled message back");
    // A list read since then says it's gone.
    teams_cli::api::missing::changed(teams_cli::api::missing::What::Drafts);
    let (page, read) = open(ask()).await;
    assert!(first_look(read));
    forget_cancelled(&page.unwrap(), read.mark, read.ms);
    assert!(!hidden());
}

/// Suggested replies: from the open's own read of the conversation, then as
/// kept or pushed, with no read of their own; one read when nothing had them
/// and their row could show, none when it couldn't.
#[tokio::test]
async fn suggested_replies_take_no_read_of_their_own() {
    let set = |text: &str, time: &str| {
        json!({ "suggestedActivities": [{ "id": "s", "timestamp": time, "replyToId": M2,
            "suggestedActions": { "actions": [{ "type": "imBack", "title": text, "value": text,
                "channelData": { "type": "reply", "utcTime": time, "targetMessageId": M2 } }] } }] })
        .to_string()
    };
    let stage = Stage::new().await;
    let id = "19:replies-net0935@thread.v2";
    let chat = Chat::on(&stage.server, id);
    let shown = || {
        api::smart_replies::kept(&me(), id)
            .flatten()
            .map(|s| s.replies[0].title.clone())
    };
    chat.change(|s| {
        s.mine = json!({ "quickReplyAugmentation": set("Yes", "2026-12-20T10:00:01Z") })
    });
    chat.restart();
    let from = stage.count();
    assert!(chat.select(M2, "5/7").await.after.replies);
    assert_eq!(shown().as_deref(), Some("Yes"));
    let sent = sent_since(from);
    assert_eq!(
        sent.iter().filter(|s| *s == "conversation").count(),
        1,
        "{sent:?}"
    );
    // Kept, then pushed.
    let from = stage.count();
    assert!(chat.select(M2, "5/7").await.after.replies);
    api::smart_replies::note_pushed(&me(), id, &set("No", "2026-12-20T10:00:02Z"));
    assert!(chat.select(M2, "5/7").await.after.replies);
    assert_eq!(shown().as_deref(), Some("No"));
    let twice = [kept_open(&[]), kept_open(&[])].concat();
    assert_eq!(sent_since(from), sorted(twice));
    // Nothing had them (its read failed, say): one read.
    api::smart_replies::forget_for_tests(&me(), id);
    let from = stage.count();
    chat.select(M2, "5/7").await;
    assert_eq!(shown().as_deref(), Some("Yes"));
    assert_eq!(sent_since(from), kept_open(&["conversation"]));
    // The newest are your own: no row, no read.
    api::smart_replies::forget_for_tests(&me(), id);
    server_timelines()
        .lock()
        .unwrap()
        .get_mut(id)
        .unwrap()
        .iter_mut()
        .for_each(|m| m.mine = true);
    let from = stage.count();
    chat.select(M2, "5/7").await;
    assert_eq!(sent_since(from), kept_open(&[]));
}

/// A chat left while it loads (for a channel, say), or a load that tries
/// again what failed: its open is over, so a later read of its thread (its
/// tabs, to change one) is the service's. Its newer load goes on with it.
#[tokio::test]
async fn an_open_no_load_follows_is_over() {
    let stage = Stage::new().await;
    let id = "19:left-net0935@thread.v2";
    let chat = Chat::on(&stage.server, id);
    chat.restart();
    chat.select(M2, "5/7").await;
    chat.change(|s| s.topic("New"));
    let client = TeamsClient::new().await.unwrap();
    let topic = || async {
        let thread = thread_read::thread_view(&client, id).await.unwrap();
        thread["properties"]["topic"].as_str().map(str::to_string)
    };
    for running in [Some("19:channel-net0935@thread.tacv2"), None] {
        read_at_open().lock().unwrap().remove(id);
        let row = RowNow {
            last: Some(M2.into()),
            thread: Some("5/7".into()),
            read_at: list_read_at(),
        };
        drop(begin(id, &row));
        assert_eq!(topic().await.as_deref(), Some("Plans"));
        over(id, Some(id));
        assert_eq!(topic().await.as_deref(), Some("Plans"));
        over(id, running);
        assert_eq!(topic().await.as_deref(), Some("New"));
    }
}

/// Left and opened again while its load is on its way (the chat service
/// holds calls, say): no second load starts (TASK-1029), and whoever asks
/// for its thread anew takes it as the open does, at once, until that load
/// ends. So do they when it hasn't begun yet; its own look is still its own.
#[tokio::test]
async fn a_chat_opened_again_while_it_loads_is_still_the_same_open() {
    let stage = Stage::new().await;
    let id = "19:again-net0935@thread.v2";
    let chat = Chat::on(&stage.server, id);
    chat.restart();
    chat.select(M2, "5/7").await;
    let client = TeamsClient::new().await.unwrap();
    let row = RowNow {
        last: Some(M2.into()),
        thread: Some("5/7".into()),
        read_at: list_read_at(),
    };
    let read = |what: &'static str| {
        let (client, reader) = (&client, thread_read::reader(id, what));
        async move {
            let read = reader.read(api::tab_add::thread_properties(client, id));
            let wait = std::time::Duration::from_secs(20);
            let tabs = tokio::time::timeout(wait, read).await;
            tabs.expect("waits for a load that has begun").unwrap()["topic"].clone()
        }
    };
    for begun in [true, false] {
        read_at_open().lock().unwrap().remove(id);
        expect(id, true);
        let mut load = begun.then(|| begin(id, &row));
        // Another chat: this one's open is over. Then this one again.
        thread_read::expect_opening("19:between-net0935@thread.v2");
        resume(id, &row);
        let from = stage.count();
        assert_eq!(read("tabs").await, "Plans");
        load.get_or_insert_with(|| begin(id, &row));
        drop(load);
        assert_eq!(read("members").await, "Plans");
        // (What nothing tells of is read for the open gone on with, and once
        // more if its load only began after that.)
        let reads = again(id).len() * if begun { 1 } else { 2 };
        assert_eq!(sent_since(from), vec!["thread"; reads], "begun: {begun}");
        over(id, None);
        read("a tab to change").await;
        let reads = reads + 1;
        assert_eq!(sent_since(from), vec!["thread"; reads], "begun: {begun}");
    }
}

/// However a load's answer is taken, its open ends: with load_scheduled's
/// turn, or by [`over`].
#[test]
fn every_answer_of_a_load_ends_its_open() {
    let src = include_str!("backend_chat.rs");
    let f = &src[src.find("fn start_messages_load_as(").expect("the load")..];
    let f = &f[f.find("let _ = qt.queue(").expect("its answer")..];
    let f = &f[..f.find("match result {").expect("what it shows")];
    let ways: Vec<_> = f.split("return;").collect();
    assert_eq!(ways.len(), 3, "taken over, left, shown");
    for way in ways {
        assert!(way.contains("open_kept::over(&wanted, "), "{way}");
    }
    // (Or with the one read anew after an earlier visit's, TASK-1029, which
    // then has what comes after a load.)
    assert!(f.contains("let scheduled = !done.stale"), "{f}");
}

/// The open is told of before anyone asks for its thread (the views' tabs
/// come with the chat's id, before its load may have begun), and each of its
/// readers is asked for as its own: one that ran before the load, or after
/// its end, read the thread once more.
#[test]
fn an_opens_readers_are_asked_for_with_it() {
    let chat = include_str!("backend_chat.rs");
    let host = include_str!("backend_app_host.rs");
    let body = |src: &'static str, name: &str| {
        let f = &src[src.find(name).unwrap_or_else(|| panic!("{name}"))..];
        &f[..f.find("\n    }\n").expect("its end")]
    };
    let before = |f: &str, first: &str, then: &str| {
        let at = |s: &str| f.find(s).unwrap_or_else(|| panic!("{s}"));
        assert!(at(first) < at(then), "{first} comes before {then}");
    };
    let select = body(chat, "pub fn select_chat(");
    before(select, ".open_messages_load(", ".set_current_chat_id(");
    before(select, ".open_messages_load(", ".load_chat_members(");
    // (Or it goes on, with a load of the last visit.)
    let again = body(chat, "fn open_messages_load(");
    assert!(again.contains("open_kept::resume(&chat_id, "), "{again}");
    let load = body(chat, "fn start_messages_load_as(");
    before(
        load,
        "open_kept::expect(&chat_id, !page_only)",
        "runtime().spawn(",
    );
    for reads in [
        body(chat, "fn load_chat_members("),
        body(chat, "fn load_chat_meeting("),
        body(host, "fn tabs_load_into("),
    ] {
        before(reads, "thread_read::reader(&chat", "runtime().spawn(");
        before(reads, "runtime().spawn(", "reader.read(read).await");
    }
    let scheduled = body(chat, "pub(super) fn load_scheduled(");
    assert!(scheduled.contains("open_kept::over(&opened, running"));
    assert!(!scheduled.contains("thread_read::opened("));
}

/// What was noted of the account's opens goes with its views.
#[tokio::test]
async fn nothing_noted_of_an_open_outlives_the_views() {
    let _turn = KEPT_OPEN_TURN.lock().await;
    let id = "19:noted-net0935@thread.v2";
    read_at_open().lock().unwrap().insert(id.into(), None);
    opened_from_disk(id, true);
    want_replies(id);
    assert!(loaded(id));
    forget();
    assert!(!loaded(id));
}

/// The other account's chat of the same id: nothing kept of the first's
/// shows in it.
#[tokio::test]
async fn another_accounts_chat_of_the_same_id_is_its_own() {
    let stage = Stage::new().await;
    let id = "19:two-accounts-net0935@thread.v2";
    let chat = Chat::on(&stage.server, id);
    chat.restart();
    chat.select(M2, "5/7").await;
    chat.on_disk("5/7").await;
    let mut other = teams_cli::test_support::signed_in_config();
    other.set_identity(teams_cli::identity::AccountIdentity::work(
        "22222222-3333-4444-5555-666666666666",
        Some(teams_cli::test_support::TENANT.into()),
        None,
        None,
    ));
    let client = stage.server.sign_in_with(other);
    assert!(kept_on_disk(&client, id).is_none());
    chat.change(|s| s.topic("Theirs"));
    let from = stage.count();
    begin(
        id,
        &RowNow {
            last: None,
            thread: Some("5/7".into()),
            read_at: list_read_at(),
        },
    );
    read_at_open().lock().unwrap().remove(id);
    drop(begin(
        id,
        &RowNow {
            last: None,
            thread: Some("5/7".into()),
            read_at: list_read_at(),
        },
    ));
    let tabs = api::tab_add::thread_properties(&client, id).await.unwrap();
    assert_eq!(tabs["topic"], "Theirs");
    assert_eq!(sent_since(from), ["thread"]);
    thread_read::opened(id);
}

/// A file from before the thread was kept with it still opens.
#[test]
fn a_kept_open_without_its_thread_still_reads() {
    let old = json!({ "cleared": null, "modality": null, "rc": [[], {}, {}, {}], "pinned": ["7"],
                      "older": null, "rc_pushes": 0, "sync": "s", "thread": "5/7", "at": 1 });
    let k: KeptOpen = serde_json::from_value(old).unwrap();
    assert!(k.view.is_none() && k.pinned == ["7"]);
}
