// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! What the chat list read, a chat's members, its messages and the Calls
//! history keep, rewrite and leave out where the answers are unusual:
//! older slices without an end or that can't be read, meeting chats named
//! and muted by the sync, one-on-ones with a thread's id, kept names that
//! are too old, addresses people don't share.
//!
//! Beside `chat_net_tests.rs`, with its helpers: ids of each test's own,
//! and a turn with `chat_list_turn` for whatever reads the chat list.

use super::net_tests::{
    BUDDIES, CHAT_SVC, GROUPS, KEPT_NAMES_DIR, PERSONAL_ME, PERSONAL_MT, SHORT_PROFILE, SVC_LIST,
    TFL_PROFILES, call_log, chat_list_turn, conv, find, me_mri, mock_aad, mock_short_profiles,
    person, personal_config, thread_url,
};
use super::*;
use crate::identity::AccountIdentity;
use crate::test_support::{ME_OID, MockServer, Reply, signed_in_config};
use serde_json::json;
use std::sync::Mutex;
use std::sync::atomic::Ordering;

/// The chat sync's clean read (`chat_sync`).
const CLEAN_SYNC: &str = "https://teams.microsoft.com/api/csa/amer/api/v3/teams/users/me?";

/// An older slice's address, as a `backwardLink` gives it.
fn older(state: &str) -> String {
    format!("{CHAT_SVC}/v1/users/ME/conversations?view=mychats&syncState={state}")
}

/// A list page: these conversations and the link to the slice before them.
fn page(conversations: serde_json::Value, back: Option<&str>) -> serde_json::Value {
    let mut page = json!({ "conversations": conversations });
    if let Some(back) = back {
        page["_metadata"] = json!({ "backwardLink": back });
    }
    page
}

/// A folder of this test's own for what the list keeps on disk, while it
/// lasts.
struct KeptDir(std::path::PathBuf);

impl KeptDir {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!(
            "ost-chat-0657-{}-{}",
            std::process::id(),
            uuid::Uuid::new_v4().simple()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        KEPT_NAMES_DIR.with(|d| *d.borrow_mut() = Some(dir.clone()));
        Self(dir)
    }
}

impl Drop for KeptDir {
    fn drop(&mut self) {
        KEPT_NAMES_DIR.with(|d| *d.borrow_mut() = None);
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

// -- The list's older slices ----------------------------------------------

/// Slices that go on linking to older ones are read twenty deep, and what
/// the list then leaves out isn't taken for gone.
#[tokio::test]
async fn a_history_without_an_end_is_read_twenty_slices_deep() {
    let _turn = chat_list_turn().await;
    let server = MockServer::start();
    let client = server.sign_in();
    server.json(
        "GET",
        SVC_LIST,
        200,
        page(
            json!([{"id": "19:first-cap0657@thread.v2", "threadProperties": {"topic": "First"}}]),
            Some(&older("cap0657-0")),
        ),
    );
    server.on("GET", &older("cap0657-"), |req| {
        let n: usize = req
            .query("syncState")
            .and_then(|s| s.rsplit('-').next()?.parse().ok())
            .unwrap();
        Reply::json(
            200,
            page(
                json!([{"id": format!("19:slice-{n}-cap0657@thread.v2"),
                    "threadProperties": {"topic": format!("Slice {n}")}}]),
                Some(&older(&format!("cap0657-{}", n + 1))),
            ),
        )
    });
    let chats = list_chats_data(&client, 30).await.unwrap();
    let asked: Vec<String> = server
        .requests_to(&older("cap0657-"))
        .iter()
        .map(|r| r.query("syncState").unwrap())
        .collect();
    let twenty: Vec<String> = (0..20).map(|n| format!("cap0657-{n}")).collect();
    assert_eq!(asked, twenty);
    assert_eq!(chats.len(), 21);
    assert_eq!(
        find(&chats, "19:slice-19-cap0657@thread.v2").name,
        "Slice 19"
    );
    // The next slice's chat exists though the list doesn't name it: not
    // known, neither now nor from the slices kept for the next read.
    let beyond = "19:slice-20-cap0657@thread.v2";
    assert_eq!(listed(&client, beyond), None);
    list_chats_data(&client, 30).await.unwrap();
    assert_eq!(server.requests_to(&older("cap0657-")).len(), 20);
    assert_eq!(listed(&client, beyond), None);
}

/// A slice that comes back as something else than a list (a proxy's page)
/// costs the list only its own chats: nothing of it is kept, and the next
/// read asks for it again.
#[tokio::test]
async fn an_unreadable_older_slice_is_asked_for_again_by_the_next_read() {
    let _turn = chat_list_turn().await;
    let server = MockServer::start();
    let client = server.sign_in();
    let (new, late) = ("19:new-junk0657@thread.v2", "19:late-junk0657@thread.v2");
    server.json(
        "GET",
        SVC_LIST,
        200,
        page(
            json!([{"id": new, "threadProperties": {"topic": "New"}}]),
            Some(&older("junk0657")),
        ),
    );
    server.sequence(
        "GET",
        &older("junk0657"),
        vec![
            Reply::text(200, "<html>Sign in to the network</html>"),
            Reply::json(
                200,
                page(
                    json!([{"id": late, "threadProperties": {"topic": "Late"}}]),
                    None,
                ),
            ),
        ],
    );
    let chats = list_chats_data(&client, 30).await.unwrap();
    assert_eq!(chats.len(), 1);
    assert_eq!(chats[0].name, "New");
    assert_eq!(listed(&client, late), None, "its slice wasn't read");

    let chats = list_chats_data(&client, 30).await.unwrap();
    assert_eq!(server.requests_to(&older("junk0657")).len(), 2);
    assert_eq!(chats.len(), 2);
    assert_eq!(find(&chats, late).name, "Late");
    // The whole list now: what it doesn't name isn't there.
    assert_eq!(listed(&client, late), Some(Some(false)));
    assert_eq!(listed(&client, "19:gone-junk0657@thread.v2"), Some(None));
}

/// A backward link to anywhere but the chat service over https gets no
/// request (each would carry the Skype token), and the list is still
/// shown.
#[tokio::test]
async fn an_older_slice_elsewhere_is_never_asked_for() {
    let _turn = chat_list_turn().await;
    for elsewhere in [
        "https://chats.example.test/v1/users/ME/conversations?view=mychats&syncState=x",
        "https://amer.ng.msg.teams.microsoft.com.example.test/v1/conversations?syncState=x",
        "http://amer.ng.msg.teams.microsoft.com/v1/users/ME/conversations?syncState=x",
    ] {
        forget_older_in_run();
        let server = MockServer::start();
        let client = server.sign_in();
        server.json(
            "GET",
            "https://",
            200,
            page(json!([{"id": "19:planted0657@thread.v2"}]), None),
        );
        server.json(
            "GET",
            SVC_LIST,
            200,
            page(
                json!([{"id": "19:own0657@thread.v2", "threadProperties": {"topic": "Own"}}]),
                Some(elsewhere),
            ),
        );
        let chats = list_chats_data(&client, 30).await.unwrap();
        assert_eq!(chats.len(), 1, "{elsewhere}");
        assert_eq!(chats[0].name, "Own");
        let sent: Vec<String> = server.requests().into_iter().map(|r| r.url).collect();
        assert_eq!(sent.len(), 1, "{elsewhere}: {sent:?}");
        assert!(sent[0].starts_with(SVC_LIST), "{sent:?}");
    }
}

/// Slices read now are kept for the next start also when the first page
/// had nothing new for them.
#[tokio::test]
async fn slices_the_first_page_only_repeats_are_kept_too() {
    let _turn = chat_list_turn().await;
    let dir = KeptDir::new();
    let server = MockServer::start();
    let client = server.sign_in();
    let session = crate::auth::session();
    let same = json!([{"id": "19:same0657@thread.v2", "version": 3,
        "threadProperties": {"topic": "Same"}}]);
    server.json(
        "GET",
        SVC_LIST,
        200,
        page(same.clone(), Some(&older("same0657"))),
    );
    server.json("GET", &older("same0657"), 200, page(same.clone(), None));
    let chats = list_chats_data(&client, 30).await.unwrap();
    assert_eq!(chats.len(), 1, "listed once");
    if crate::auth::session() != session {
        return; // (Another test's sign-out ended this sign-in.)
    }
    let kept = dir.0.join("chat-older.json");
    assert!(kept.exists(), "nothing kept for the next start");
    let kept: serde_json::Value = serde_json::from_slice(&std::fs::read(kept).unwrap()).unwrap();
    assert_eq!(kept["conversations"], same);

    forget_older_in_run();
    assert_eq!(list_chats_data(&client, 30).await.unwrap().len(), 1);
    assert_eq!(server.requests_to(&older("same0657")).len(), 1);
}

/// An answer without conversations is an empty list, known to be whole;
/// not an error.
#[tokio::test]
async fn an_answer_without_conversations_is_an_empty_list() {
    let _turn = chat_list_turn().await;
    for answer in [json!({}), json!({ "conversations": null })] {
        forget_older_in_run();
        let server = MockServer::start();
        let client = server.sign_in();
        server.json("GET", SVC_LIST, 200, answer);
        assert!(list_chats_data(&client, 30).await.unwrap().is_empty());
        assert_eq!(listed(&client, "19:any0657@thread.v2"), Some(None));
    }
}

/// Slices kept without an account's name are nobody's: an account whose
/// own MRI isn't known doesn't take them.
#[test]
fn slices_kept_for_nobody_arent_taken() {
    let dir = KeptDir::new();
    let keep = |mri: &str| {
        let kept = json!({"mri": mri, "read_at": 1, "pages": 1, "whole": true,
            "conversations": [{"id": "19:nobody0657@thread.v2"}]});
        std::fs::write(dir.0.join("chat-older.json"), kept.to_string()).unwrap();
    };
    keep("");
    assert!(load_kept_older("").is_none());
    keep("8:orgid:Someone");
    assert!(load_kept_older("8:orgid:else").is_none());
    let kept = load_kept_older("8:ORGID:someone").expect("their own");
    assert_eq!(kept.conversations.len(), 1);
}

/// A conversation without an id can't be matched: the first page's isn't
/// added to the kept slices (it would be again at every read).
#[test]
fn a_first_page_chat_without_an_id_isnt_kept() {
    let mut kept = vec![json!({"id": "19:a", "version": 1})];
    assert!(!refresh_older(&mut kept, &[json!({"version": 2})]));
    assert_eq!(kept, [json!({"id": "19:a", "version": 1})]);
}

/// A profile folder that can't be written costs what would be kept there,
/// not the list: names and older slices come from this run.
#[tokio::test]
async fn an_unwritable_profile_folder_doesnt_cost_the_list() {
    let _turn = chat_list_turn().await;
    let dir = KeptDir::new();
    // (A file where the folder should be.)
    let blocked = dir.0.join("blocked");
    std::fs::write(&blocked, b"mine").unwrap();
    KEPT_NAMES_DIR.with(|d| *d.borrow_mut() = Some(blocked.clone()));
    let server = MockServer::start();
    let client = server.sign_in();
    mock_aad(&server, "test-mt");
    let (group, old) = ("19:blocked0657@thread.v2", "19:old-blocked0657@thread.v2");
    let vic = "8:orgid:06570000-0000-0000-0000-0000000000f1";
    server.json(
        "GET",
        SVC_LIST,
        200,
        page(
            json!([{"id": group, "threadProperties": {"threadType": "chat", "rosterVersion": 1}}]),
            Some(&older("blocked0657")),
        ),
    );
    server.json(
        "GET",
        &older("blocked0657"),
        200,
        page(
            json!([{"id": old, "threadProperties": {"topic": "Old"}}]),
            None,
        ),
    );
    server.json(
        "GET",
        &thread_url(group),
        200,
        json!({"members": [{"id": me_mri()}, {"id": vic}]}),
    );
    mock_short_profiles(
        &server,
        SHORT_PROFILE,
        vec![json!({"mri": vic, "displayName": "Vic Vale", "givenName": "Vic", "surname": "Vale"})],
    );
    for _ in 0..2 {
        let chats = list_chats_data(&client, 30).await.unwrap();
        assert_eq!(find(&chats, group).name, "Vic");
        assert_eq!(find(&chats, old).name, "Old");
    }
    assert_eq!(std::fs::read(&blocked).unwrap(), b"mine");
    assert_eq!(server.requests_to(&thread_url(group)).len(), 1);
}

// -- Meeting chats --------------------------------------------------------

/// A meeting chat's kind and members come from the chat sync: a planning
/// group is named as one, a roster past Teams' 50 gets no member line and
/// asks nobody's profile, and a planning group without a title keeps the
/// name it has.
#[tokio::test]
async fn meeting_chats_take_their_kind_and_members_from_the_sync() {
    let _turn = chat_list_turn().await;
    let server = MockServer::start();
    let client = server.sign_in();
    mock_aad(&server, "test-csa");
    let plan = "19:meeting_plan0657@thread.v2";
    let crowd = "19:meeting_crowd0657@thread.v2";
    let untitled = "19:meeting_untitled0657@thread.v2";
    let ida = "8:orgid:06570000-0000-0000-0000-0000000000a1";
    let jon = "8:orgid:06570000-0000-0000-0000-0000000000a2";
    let many: Vec<String> = (0..51)
        .map(|n| format!("8:orgid:06570000-0000-0000-0000-0000000001{n:02}"))
        .collect();
    server.json(
        "GET",
        SVC_LIST,
        200,
        page(
            json!([
                {"id": plan, "threadProperties": {"threadType": "meeting", "topic": "Weekly", "meetingChatPolicy": "x"}},
                {"id": crowd, "threadProperties": {"threadType": "meeting", "topic": "All hands", "meetingChatPolicy": "x"}},
                {"id": untitled,
                 "threadProperties": {"threadType": "meeting", "meetingChatPolicy": "x", "meetingChatType": "Backroom"},
                 "lastMessage": {"content": "<p>hi</p>", "messagetype": "RichText/Html", "imdisplayname": "Ida Sync"}},
            ]),
            None,
        ),
    );
    server.json(
        "GET",
        CLEAN_SYNC,
        200,
        json!({"chats": [
            {"id": plan, "chatType": "meeting", "meetingChatType": "backroom",
             "members": [{"mri": me_mri()}, {"mri": ida.to_uppercase()}, {"mri": jon}]},
            {"id": crowd, "chatType": "meeting",
             "members": many.iter().map(|m| json!({ "mri": m })).collect::<Vec<_>>()},
        ], "metadata": {"syncToken": "token-0657"}}),
    );
    mock_short_profiles(
        &server,
        SHORT_PROFILE,
        vec![
            json!({"mri": me_mri(), "displayName": "Test User"}),
            json!({"mri": ida, "displayName": "Ida Sync"}),
            json!({"mri": jon, "displayName": "Jon Sync"}),
        ],
    );
    let chats = list_chats_data(&client, 30).await.unwrap();

    let c = find(&chats, plan);
    assert_eq!(c.name, "Planning group: Weekly");
    assert_eq!(
        (c.backroom.as_str(), c.topic.as_str()),
        ("meeting", "Weekly")
    );
    assert_eq!(c.member_count, 3);
    assert!(c.member_names.contains(&"Ida Sync".to_string()));
    assert!(c.member_names.contains(&"Jon Sync".to_string()));
    // No thread is read for any of them.
    assert!(
        server
            .requests_to(&format!("{CHAT_SVC}/v1/threads/"))
            .is_empty()
    );

    let c = find(&chats, crowd);
    assert_eq!(c.name, "All hands");
    assert_eq!(c.backroom, "");
    assert_eq!((c.member_names.len(), c.member_count), (0, 0));
    let asked: Vec<String> = server
        .requests_to(SHORT_PROFILE)
        .iter()
        .flat_map(|r| serde_json::from_slice::<Vec<String>>(&r.body).unwrap())
        .collect();
    assert!(asked.contains(&ida.to_string()));
    assert!(!asked.iter().any(|m| many.contains(m)), "{asked:?}");

    let c = find(&chats, untitled);
    assert_eq!(c.name, "Ida Sync", "no title to put after Teams' prefix");
    assert_eq!((c.backroom.as_str(), c.topic.as_str()), ("meeting", ""));
    assert_eq!(backroom_of(untitled), None);
}

/// Which meeting chats are muted, hidden and left to your settings: the
/// chat's own alerts first, then the sync's, then who made it and your
/// RSVP; a declined one is hidden until it is unhidden later.
#[tokio::test]
async fn a_meeting_chats_mute_follows_its_alerts_then_the_sync_then_the_rsvp() {
    let _turn = chat_list_turn().await;
    let server = MockServer::start();
    let client = server.sign_in();
    mock_aad(&server, "test-csa");
    let id = |k: &str| format!("19:meeting_{k}-mute0657@thread.v2");
    let someone = "8:orgid:06570000-0000-0000-0000-0000000000b1";
    let row = |k: &str, properties: serde_json::Value, creator: &str| {
        json!({"id": id(k), "properties": properties,
            "threadProperties": {"threadType": "meeting", "topic": k, "meetingChatPolicy": "x", "creator": creator},
            "lastMessage": {"content": "<p>hi</p>", "messagetype": "RichText/Html",
                "originalarrivaltime": "2026-11-20T10:00:00.000Z"}})
    };
    let me = me_mri().to_uppercase();
    let declined = json!({"rsvpStatus": "Declined"});
    server.json(
        "GET",
        SVC_LIST,
        200,
        page(
            json!([
                row("declined", json!({ "meetingInfo": declined }), someone),
                row(
                    "unhidden",
                    json!({"meetingInfo": declined, "historyHiddenTime": "1700000000000",
                    "lastMeetingUnhideTime": "1800000000000"}),
                    someone
                ),
                row(
                    "on",
                    json!({"alerts": "true", "meetingInfo": {"rsvpStatus": "Tentative"}}),
                    someone
                ),
                row("off", json!({"alerts": "false"}), &me),
                row("mine", json!({}), &me),
                row("theirs", json!({}), someone),
                row("sync-off", json!({}), &me),
                row("sync-maker", json!({}), &me),
            ]),
            None,
        ),
    );
    server.json(
        "GET",
        CLEAN_SYNC,
        200,
        json!({"chats": [
            {"id": id("sync-off"), "chatType": "meeting", "isMuted": true},
            {"id": id("sync-maker"), "chatType": "meeting", "creator": someone},
        ], "metadata": {"syncToken": "token-0657"}}),
    );
    let chats = list_chats_data(&client, 30).await.unwrap();
    // (muted, hidden, its mute left to your settings: made by you)
    let got = |k: &str| {
        let c = find(&chats, &id(k));
        (
            c.muted,
            c.hidden,
            c.settings_mute.as_ref().map(|s| s.made_by_you),
        )
    };
    assert_eq!(got("declined"), (true, true, Some(false)));
    assert_eq!(got("unhidden"), (true, false, Some(false)));
    assert_eq!(got("on"), (false, false, None));
    assert_eq!(got("off"), (true, false, None));
    assert_eq!(got("mine"), (false, false, Some(true)));
    assert_eq!(got("theirs"), (true, false, Some(false)));
    assert_eq!(got("sync-off"), (true, false, None));
    // The sync's maker counts, not the thread's.
    assert_eq!(got("sync-maker"), (true, false, Some(false)));
    let rsvp = |k: &str| {
        let c = find(&chats, &id(k));
        c.settings_mute.as_ref().and_then(|s| s.rsvp.clone())
    };
    assert_eq!(rsvp("declined").as_deref(), Some("Declined"));
    assert_eq!(rsvp("theirs"), None);
    // What a send in the chat answers to: only a mute somebody said.
    let said = |k: &str| {
        crate::api::meeting_wake::state(client.session(), &id(k))
            .unwrap()
            .alerts_set
    };
    assert!(said("on") && said("off") && said("sync-off"));
    assert!(!said("theirs") && !said("sync-maker"));
}

// -- Names and members in the list ------------------------------------------

/// A one-on-one with a thread's id is named after the other person in
/// full (a group by given names), unless it has a topic; its other person
/// says whether it is external or an SMS chat.
#[tokio::test]
async fn a_one_on_one_thread_is_named_after_the_other_person_in_full() {
    let _turn = chat_list_turn().await;
    let server = MockServer::start();
    let client = server.sign_in();
    mock_aad(&server, "test-mt");
    let work = "19:uni01_work0657@thread.v2";
    let free = "19:uni01_free0657@thread.v2";
    let titled = "19:uni01_titled0657@thread.v2";
    let phone = "19:uni01_phone0657@thread.v2";
    let lia = "8:orgid:06570000-0000-0000-0000-0000000000c1";
    let kim = "8:live:.cid.0657c2";
    server.json(
        "GET",
        SVC_LIST,
        200,
        page(
            json!([
                {"id": work, "threadProperties": {"threadType": "chat", "uniquerosterthread": "TRUE", "rosterVersion": 1}},
                {"id": free, "threadProperties": {"threadType": "chat", "productThreadType": "OneToOneChat", "rosterVersion": 1}},
                {"id": titled, "threadProperties": {"threadType": "chat", "isStickyThread": "true", "topic": "Lunch", "rosterVersion": 1}},
                {"id": phone, "threadProperties": {"threadType": "chat", "isStickyThread": "true", "rosterVersion": 1}},
            ]),
            None,
        ),
    );
    for (thread, other) in [
        (work, lia),
        (free, kim),
        (titled, lia),
        (phone, "4:+18055550100"),
    ] {
        server.json(
            "GET",
            &thread_url(thread),
            200,
            json!({"members": [{"id": me_mri()}, {"id": other}]}),
        );
    }
    mock_short_profiles(
        &server,
        SHORT_PROFILE,
        vec![json!({"mri": lia, "displayName": "Lia Long", "givenName": "Lia", "surname": "Long"})],
    );
    server.json(
        "POST",
        TFL_PROFILES,
        200,
        json!({"resolvedUsers": [{"mri": kim, "displayName": "Kim Consumer", "emailsInfo": []}]}),
    );
    // (The titled one was opened: its members are known.)
    thread_member_ids(&client, titled).await.unwrap();
    let chats = list_chats_data(&client, 30).await.unwrap();
    let got = |id: &str| {
        let c = find(&chats, id);
        assert!(!c.is_group, "{id}");
        (c.name.as_str(), c.peer.as_deref(), c.external, c.sms)
    };
    assert_eq!(got(work), ("Lia Long", Some(lia), false, false));
    assert_eq!(got(free), ("Kim Consumer", Some(kim), true, false));
    assert_eq!(got(titled), ("Lunch", Some(lia), false, false));
    // A phone number is nobody to look up: no person, and no thread id
    // for a name.
    assert_eq!(got(phone), ("Unknown", None, false, true));
}

/// Only group threads are read for their members' names: not a
/// one-on-one's (its id names the other person) nor a system
/// conversation's, whatever their type and topic.
#[tokio::test]
async fn only_group_threads_are_read_for_their_names() {
    let _turn = chat_list_turn().await;
    let server = MockServer::start();
    let client = server.sign_in();
    mock_aad(&server, "test-mt");
    let pat = "06570000-0000-0000-0000-0000000000d1";
    let quin = "06570000-0000-0000-0000-0000000000d2";
    let pair = |other: &str| format!("19:{ME_OID}_{other}@unq.gbl.spaces");
    let group = "19:read0657@thread.v2";
    server.json(
        "GET",
        SVC_LIST,
        200,
        page(
            json!([
                {"id": pair(pat), "threadProperties": {"threadType": "chat"}},
                {"id": pair(quin), "threadProperties": {"threadType": "chat", "topic": "Our plans"}},
                {"id": "48:plain0657", "threadProperties": {"threadType": "chat"}},
                {"id": "48:titled0657", "threadProperties": {"threadType": "chat", "topic": "System"}},
                {"id": group, "threadProperties": {"threadType": "chat", "rosterVersion": 1}},
            ]),
            None,
        ),
    );
    server.json(
        "GET",
        &format!("{CHAT_SVC}/v1/threads/"),
        200,
        json!({"members": [{"id": me_mri()}, {"id": format!("8:orgid:{pat}")}]}),
    );
    mock_short_profiles(
        &server,
        SHORT_PROFILE,
        vec![
            json!({"mri": format!("8:orgid:{pat}"), "displayName": "Pat Pair", "givenName": "Pat", "surname": "Pair"}),
            json!({"mri": format!("8:orgid:{quin}"), "displayName": "Quin Pair"}),
        ],
    );
    let chats = list_chats_data(&client, 30).await.unwrap();
    let read: Vec<String> = server
        .requests_to(&format!("{CHAT_SVC}/v1/threads/"))
        .into_iter()
        .map(|r| r.url)
        .collect();
    assert_eq!(read, [thread_url(group)]);
    assert_eq!(find(&chats, &pair(pat)).name, "Pat Pair");
    // A one-on-one with a topic goes by it.
    assert_eq!(find(&chats, &pair(quin)).name, "Our plans");
    assert_eq!(find(&chats, "48:titled0657").name, "System");
    assert_eq!(find(&chats, group).name, "Pat");
}

/// "Just me" and alone are for a chat with nobody in it but you, not for
/// one whose single member is somebody else; a chat known as an external
/// access thread from its own read is one in the list, which doesn't say.
#[tokio::test]
async fn a_chat_is_alone_only_with_you_in_it() {
    let _turn = chat_list_turn().await;
    let server = MockServer::start();
    let client = server.sign_in();
    mock_aad(&server, "test-mt");
    let alone = "19:alone0657@thread.v2";
    let other = "19:other-alone0657@thread.v2";
    let mia = "8:orgid:06570000-0000-0000-0000-0000000000e1";
    let row = |id: &str| json!({"id": id, "threadProperties": {"threadType": "chat", "rosterVersion": 1}});
    server.json(
        "GET",
        SVC_LIST,
        200,
        page(json!([row(alone), row(other)]), None),
    );
    server.json(
        "GET",
        &thread_url(alone),
        200,
        json!({"members": [{"id": me_mri()}], "properties": {"cfet": "true"}}),
    );
    server.json(
        "GET",
        &thread_url(other),
        200,
        json!({"members": [{"id": mia}]}),
    );
    mock_short_profiles(
        &server,
        SHORT_PROFILE,
        vec![json!({"mri": mia, "displayName": "Mia Moon", "givenName": "Mia", "surname": "Moon"})],
    );
    let chats = list_chats_data(&client, 30).await.unwrap();
    let got = |id: &str| {
        let c = find(&chats, id);
        (c.name.as_str(), c.alone, c.member_count, c.cfet)
    };
    assert_eq!(got(alone), ("Just me", true, 1, true));
    assert_eq!(got(other), ("Mia", false, 1, false));
}

/// A profile kept longer than a week isn't trusted for a chat's name: it
/// is read again (alone, the chat's members aren't), and what came back is
/// kept in its place.
#[tokio::test]
async fn a_name_kept_over_a_week_is_read_again() {
    let _turn = chat_list_turn().await;
    let dir = KeptDir::new();
    let server = MockServer::start();
    let client = server.sign_in();
    let session = crate::auth::session();
    mock_aad(&server, "test-mt");
    let chat = "19:week-old0657@thread.v2";
    let oda = "8:orgid:06570000-0000-0000-0000-000000000101";
    let una = "8:orgid:06570000-0000-0000-0000-000000000102";
    let person = |mri: &str, given: &str, surname: &str| ChatPerson {
        given: given.into(),
        surname: surname.into(),
        ..person(mri, &format!("{given} {surname}"))
    };
    let eight_days_ago = unix_now() - 8 * 24 * 3600;
    let kept = KeptNames {
        me: me_mri().to_ascii_lowercase(),
        chats: [(
            chat.to_string(),
            ("5".to_string(), vec![oda.to_string(), una.to_string()]),
        )]
        .into_iter()
        .collect(),
        people: [
            (oda.to_string(), (eight_days_ago, person(oda, "Oda", "Old"))),
            (una.to_string(), (unix_now(), person(una, "Una", "New"))),
        ]
        .into_iter()
        .collect(),
    };
    let path = dir.0.join("chat-names.json");
    std::fs::write(&path, serde_json::to_vec(&kept).unwrap()).unwrap();
    load_kept_names(&path, &me_mri());
    assert_eq!(known_person_name(oda), None);
    assert_eq!(known_person_name(una).as_deref(), Some("Una New"));

    server.json(
        "GET",
        SVC_LIST,
        200,
        page(
            json!([{"id": chat, "threadProperties": {"threadType": "chat", "rosterVersion": 5}}]),
            None,
        ),
    );
    // (With a record that names nobody, which is no one's profile.)
    server.json(
        "POST",
        SHORT_PROFILE,
        200,
        json!({"value": [
            {"displayName": "Nobody's"},
            {"mri": oda, "displayName": "Oda Married", "givenName": "Oda", "surname": "Married"},
        ]}),
    );
    let chats = list_chats_data(&client, 30).await.unwrap();
    let c = find(&chats, chat);
    assert_eq!(c.name, "Oda and Una");
    assert_eq!(c.member_names, ["Oda Married", "Una New"]);
    assert_eq!(known_person_name(""), None);
    assert!(server.requests_to(&thread_url(chat)).is_empty());
    let asked = server.requests_to(SHORT_PROFILE);
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].json(), json!([oda]));
    if crate::auth::session() != session {
        return; // (Another test's sign-out ended this sign-in.)
    }
    let kept: KeptNames = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    let (read, oda) = &kept.people[oda];
    assert_eq!(oda.display, "Oda Married");
    assert!(*read > eight_days_ago + 7 * 24 * 3600, "read now: {read}");
}

/// A chat whose members the service refuses to give twice in a row
/// (asking for a short wait each time) is left for a later list read, not
/// asked for a third time.
#[tokio::test]
async fn a_chat_throttled_twice_is_left_for_a_later_read() {
    let _turn = chat_list_turn().await;
    let server = MockServer::start();
    let client = server.sign_in();
    let id = "19:twice0657@thread.v2";
    server.json(
        "GET",
        SVC_LIST,
        200,
        page(
            json!([{"id": id, "threadProperties": {"threadType": "chat", "rosterVersion": 1}}]),
            None,
        ),
    );
    server.on("GET", &thread_url(id), |_| {
        Reply::json(429, json!({})).header("retry-after", "0.01")
    });
    let chats = list_chats_data(&client, 30).await.unwrap();
    let left = chat_names_left();
    // (Cleared, not left to other tests' list reads.)
    TITLES_LEFT.store(false, Ordering::SeqCst);
    *TITLES_LEFT_GATE.lock().unwrap() = None;
    assert_eq!(server.requests_to(&thread_url(id)).len(), 2);
    assert!(left);
    assert_eq!(find(&chats, id).name, "Unknown");
}

// -- A chat's members -------------------------------------------------------

/// A work account's roster: Teams free people's addresses as they share
/// them (one shared openly needs no second look-up, a private one is
/// marked, one the service doesn't give stays empty), who is external,
/// members nobody can name listed without one, and bots left out.
#[tokio::test]
async fn members_show_an_address_only_as_they_share_it() {
    let server = MockServer::start();
    let client = server.sign_in();
    mock_aad(&server, "test-mt");
    let thread = "19:shared0657@thread.v2";
    let open = "8:live:.cid.0657f1";
    let shy = "8:live:.cid.0657f2";
    let silent = "8:live:.cid.0657f3";
    let stranger = "8:live:.cid.0657f4";
    let fed = "8:orgid:06570000-0000-0000-0000-000000000201";
    let lost_oid = "06570000-0000-0000-0000-000000000202";
    let lost = format!("8:orgid:{lost_oid}");
    let bot = "28:06570000-0000-0000-0000-000000000203";
    server.json(
        "GET",
        &thread_url(thread),
        200,
        json!({"members": [{"id": me_mri()}, {"id": open}, {"id": shy}, {"id": silent},
            {"id": stranger}, {"id": fed}, {"id": lost}, {"id": bot}]}),
    );
    mock_short_profiles(
        &server,
        SHORT_PROFILE,
        vec![
            json!({"mri": me_mri(), "displayName": "Test User", "email": "me@example.test"}),
            json!({"mri": fed, "displayName": "Fay Federated", "email": "fay@example.test", "isFederated": true}),
        ],
    );
    server.on("POST", TFL_PROFILES, move |req| {
        let body = req.json();
        let users = match body.get("invitersToThreads") {
            // As who started the chat: one still without an address, the
            // other not known at all.
            Some(who) if who.get(silent).is_some() => {
                json!([{"mri": silent, "displayName": "Sil Silent", "emailsInfo": []}])
            }
            Some(_) => json!([]),
            None => json!([
                {"mri": open, "displayName": "Ola Open", "emailsInfo": [{"address": "ola@example.test", "visibility": "Public"}]},
                {"mri": shy, "displayName": "Shay Shy", "emailsInfo": [{"address": "shay@example.test", "visibility": "Private"}]},
                {"mri": silent, "displayName": "Sil Silent", "emailsInfo": []},
                {"mri": stranger, "displayName": "Stu Stranger", "emailsInfo": []},
            ]),
        };
        Reply::json(200, json!({ "resolvedUsers": users }))
    });
    // (A proxy's page instead of Graph's answer.)
    server.on("POST", "https://graph.microsoft.com/v1.0/$batch", |_| {
        Reply::text(200, "<html>Sign in to the network</html>")
    });
    let got = chat_members(&client, thread).await.unwrap();
    let rows: Vec<(&str, &str, &str, bool, bool)> = got
        .iter()
        .map(|m| {
            (
                m.mri.as_str(),
                m.name.as_str(),
                m.mail.as_str(),
                m.mail_private,
                m.external,
            )
        })
        .collect();
    let me = me_mri();
    assert_eq!(
        rows,
        [
            (me.as_str(), "Test User", "me@example.test", false, false),
            (open, "Ola Open", "ola@example.test", false, true),
            (shy, "Shay Shy", "shay@example.test", true, true),
            (silent, "Sil Silent", "", false, true),
            (stranger, "Stu Stranger", "", false, true),
            (fed, "Fay Federated", "fay@example.test", false, true),
            (lost.as_str(), "", "", false, false),
        ]
    );
    // Asked for as the chat's inviter: only who gave no address.
    let inviters: Vec<serde_json::Value> = server
        .requests_to(TFL_PROFILES)
        .iter()
        .filter_map(|r| r.json().get("invitersToThreads").cloned())
        .collect();
    assert_eq!(
        inviters,
        [json!({ (silent): thread }), json!({ (stranger): thread })]
    );
    // Graph is asked about the work member without a profile, not the bot.
    let graph = server.requests_to("https://graph.microsoft.com/");
    assert_eq!(graph.len(), 1);
    let asked = graph[0].json()["requests"].clone();
    assert_eq!(asked.as_array().map(Vec::len), Some(1));
    assert!(asked[0]["url"].as_str().unwrap().contains(lost_oid));
}

/// A personal account's roster comes from its own middle tier, the
/// private addresses marked there: the work client's look-up of who
/// started the chat isn't made, and nobody is labelled external.
#[tokio::test]
async fn a_personal_accounts_members_come_from_its_own_middle_tier() {
    let server = MockServer::start();
    let client = server.sign_in_with(personal_config());
    let thread = "19:personal-members0657@thread.v2";
    let shy = "8:live:.cid.0657a1";
    let open = "8:live:.cid.0657a2";
    let wes = "8:orgid:06570000-0000-0000-0000-000000000301";
    server.json(
        "GET",
        &format!(
            "https://teams.live.com/api/chatsvc/consumer/v1/threads/{}?view=msnp24Equivalent",
            crate::api::path_segment(thread)
        ),
        200,
        json!({"members": [{"id": PERSONAL_ME}, {"id": shy}, {"id": open}, {"id": wes}]}),
    );
    mock_short_profiles(
        &server,
        &format!("{PERSONAL_MT}/beta/users/fetchShortProfile"),
        vec![
            json!({"mri": shy, "displayName": "Shay Pal", "type": "TFLUser",
                "emailsInfo": [{"address": "shay@example.test", "visibility": "Private"}]}),
            json!({"mri": open, "displayName": "Ola Pal", "type": "TFLUser",
                "emailsInfo": [{"address": "ola@example.test"}]}),
        ],
    );
    mock_short_profiles(
        &server,
        &format!("{PERSONAL_MT}/beta/users/fetchFederated"),
        vec![
            json!({"mri": wes, "displayName": "Wes Work", "email": "wes@example.test", "type": "Federated"}),
        ],
    );
    let got = chat_members(&client, thread).await.unwrap();
    let rows: Vec<(&str, &str, &str, bool)> = got
        .iter()
        .map(|m| {
            (
                m.mri.as_str(),
                m.name.as_str(),
                m.mail.as_str(),
                m.mail_private,
            )
        })
        .collect();
    assert_eq!(
        rows,
        [
            (PERSONAL_ME, "", "", false),
            (shy, "Shay Pal", "shay@example.test", true),
            (open, "Ola Pal", "ola@example.test", false),
            (wes, "Wes Work", "wes@example.test", false),
        ]
    );
    assert!(got[0].me);
    assert!(got.iter().all(|m| !m.external));
    assert!(
        server
            .requests()
            .iter()
            .all(|r| !r.url.contains("fetchTflProfiles"))
    );
}

/// A group chat's picture is told when its thread is first read and when
/// it changes, not at every read.
#[tokio::test]
async fn a_chats_picture_is_told_when_it_changes() {
    static TOLD: Mutex<Vec<String>> = Mutex::new(Vec::new());
    on_thread_picture_changed(|thread| TOLD.lock().unwrap().push(thread.to_string()));
    let server = MockServer::start();
    let client = server.sign_in();
    let thread = "19:picture0657@thread.v2";
    let with = |picture: &str| {
        Reply::json(
            200,
            json!({"members": [], "properties": {"picture": picture}}),
        )
    };
    server.sequence(
        "GET",
        &thread_url(thread),
        vec![
            with("URL@https://example.test/a"),
            with("URL@https://example.test/a"),
            with("URL@https://example.test/b"),
            with(""),
        ],
    );
    let mut seen = Vec::new();
    for _ in 0..4 {
        thread_member_ids(&client, thread).await.unwrap();
        let told = TOLD.lock().unwrap();
        let told = told.iter().filter(|t| *t == thread).count();
        seen.push((told, thread_picture(thread)));
    }
    let at = |p: &str| Some(format!("https://example.test/{p}"));
    assert_eq!(seen, [(1, at("a")), (1, at("a")), (2, at("b")), (3, None)]);
}

// -- Messages, calls and new chats --------------------------------------------

/// What isn't a message to show doesn't fill the limit, and isn't in the
/// answer: a call that only started ringing, a deleted message. A local
/// recording is in Teams' words, without its markup.
#[tokio::test]
async fn events_and_deleted_messages_dont_fill_the_limit() {
    let server = MockServer::start();
    let client = server.sign_in();
    let chat = "19:reading0657@thread.v2";
    let url = format!(
        "{CHAT_SVC}/v1/users/ME/conversations/{}/messages",
        crate::api::path_segment(chat)
    );
    let from = "https://x/contacts/8:orgid:a";
    let back = |state: &str| json!({"backwardLink": format!("{url}?syncState={state}")});
    let newest = json!({"messages": [
        {"id": "4", "messagetype": "Event/Call", "content": "<partlist></partlist>", "imdisplayname": "Ann", "from": from},
        {"id": "3", "messagetype": "Text", "content": "", "imdisplayname": "Ann", "from": from,
         "properties": {"deletetime": "1790000000000"}},
        {"id": "2", "messagetype": "RichText/Media_CallLocalRecording", "imdisplayname": "Ann", "from": from,
         "content": r#"<URIObject><RecordingStatus status="Success"/><Title>Standup</Title><a href="https://x">Play</a><RecordingContent duration="00:05:00" contentTypes="Recording"/></URIObject>"#},
    ], "_metadata": back("older0657")});
    let older = json!({"messages": [
        {"id": "1", "messagetype": "Text", "content": "said before", "imdisplayname": "Ann", "from": from},
    ], "_metadata": back("oldest0657")});
    server.on("GET", &url, move |req| {
        Reply::json(
            200,
            match req.query("syncState").as_deref() {
                None => newest.clone(),
                Some("older0657") => older.clone(),
                Some(other) => panic!("asked past the limit: {other}"),
            },
        )
    });
    let got = read_messages_data(&client, chat, 2).await.unwrap();
    let said: Vec<&str> = got.iter().map(|m| m.content.as_str()).collect();
    assert_eq!(said, ["said before", "Recording · Standup · 5m"]);
    assert!(got[1].html.is_empty() && got[1].flow.is_empty());
    assert_eq!(server.requests_to(&url).len(), 2);
}

/// An empty page ends the call history, also when it comes with a token
/// for more (which would be asked for without end).
#[tokio::test]
async fn an_empty_page_ends_the_call_history() {
    let server = MockServer::start();
    server.mint_tokens();
    let client = server.sign_in();
    let url = "https://teams.microsoft.com/api/csa/amer/api/v1/calling/users/me/callhistory";
    let more = json!({"backwardSyncContinuationToken": "more"});
    server.sequence(
        "GET",
        url,
        vec![
            Reply::json(
                200,
                json!({"messages": [call_log("21", "c21")], "_metadata": more}),
            ),
            Reply::json(200, json!({"messages": [], "_metadata": more})),
            Reply::json(200, json!({"messages": [call_log("20", "c20")]})),
        ],
    );
    let calls = call_history_service(&client, 50).await.unwrap();
    let ids: Vec<&str> = calls.iter().map(|c| c.call_id.as_str()).collect();
    assert_eq!(ids, ["c21"]);
    assert_eq!(server.requests_to(url).len(), 2);
}

/// A message from an account whose name isn't known says nothing about
/// it, so clients look the sender up; not an empty or made-up name.
#[tokio::test]
async fn a_message_leaves_out_a_name_that_isnt_known() {
    let server = MockServer::start();
    let mut config = signed_in_config();
    config.set_identity(AccountIdentity::work(ME_OID, None, None, None));
    let client = server.sign_in_with(config);
    let chat = "19:nameless0657@thread.v2";
    let url = format!(
        "{CHAT_SVC}/v1/users/ME/conversations/{}/messages",
        crate::api::path_segment(chat)
    );
    server.json("POST", &url, 201, json!({}));
    send_message_with_client(&client, chat, "plain")
        .await
        .unwrap();
    send_html_with_client(&client, chat, "<p><b>bold</b></p>")
        .await
        .unwrap();
    let sent: Vec<serde_json::Value> = server.requests_to(&url).iter().map(|r| r.json()).collect();
    assert_eq!(sent.len(), 2);
    assert_eq!(sent[0]["content"], "<p>plain</p>");
    assert!(sent[1]["content"].as_str().unwrap().contains("bold"));
    for body in &sent {
        assert_eq!(body.get("imdisplayname"), None, "{body}");
    }
}

/// Teams free's new chat holds people only, each once; two of them make a
/// one-on-one (a sticky thread), three a group, asked for or not.
#[test]
fn a_personal_chat_is_made_of_people() {
    let pal = "8:live:.cid.0657b1".to_string();
    let bot = "28:0657".to_string();
    let body = personal_chat_body(
        PERSONAL_ME,
        &[bot.clone(), pal.clone(), pal.to_uppercase()],
        " ",
        false,
    )
    .unwrap();
    assert_eq!(
        body,
        json!({
            "members": [{"id": PERSONAL_ME, "role": "User"}, {"id": pal, "role": "User"}],
            "properties": {"threadType": "chat", "isStickyThread": "true"},
        })
    );
    let e = personal_chat_body(PERSONAL_ME, &[bot], "", false).unwrap_err();
    assert_eq!(e.to_string(), "A chat needs someone else in it");
    let third = "8:live:.cid.0657b2".to_string();
    let body = personal_chat_body(PERSONAL_ME, &[pal, third], "", false).unwrap();
    assert_eq!(body["properties"], json!({"threadType": "chat"}));
    assert_eq!(body["members"][2]["role"], "Admin");
}

/// A group with one other person is no friendship: they aren't added to
/// your contacts, as someone you start a one-on-one with is. Nor is anyone
/// when the answer names no chat thread.
#[tokio::test]
async fn a_group_with_one_other_person_adds_no_contact() {
    let server = MockServer::start();
    let client = server.sign_in_with(personal_config());
    mock_aad(&server, "test-groups");
    let pal = "8:live:.cid.0657b3".to_string();
    server.json("POST", BUDDIES, 200, json!({}));
    let made = |id: &str| json!({"value": {"threadId": id}});
    server.sequence(
        "POST",
        GROUPS,
        vec![
            Reply::json(201, made("19:pair-group0657@thread.v2")),
            Reply::json(201, made("48:notes")),
        ],
    );
    assert_eq!(
        start_personal_chat(&client, std::slice::from_ref(&pal), "", true)
            .await
            .unwrap(),
        "19:pair-group0657@thread.v2"
    );
    let e = start_personal_chat(&client, &[pal], "", false)
        .await
        .unwrap_err();
    assert!(e.to_string().contains("didn't say which chat"), "{e}");
    assert_eq!(server.requests_to(GROUPS).len(), 2);
    assert!(server.requests_to(BUDDIES).is_empty());
}

// -- Rules ------------------------------------------------------------------

/// Someone added without a word on who added them is still an addition,
/// a Loop component with text shows its text, and only a line in Teams'
/// words may be empty.
#[test]
fn a_rows_preview_says_what_there_is() {
    let add = "ThreadActivity/AddMember";
    let by_nobody = "<addmember><target>8:orgid:b</target></addmember>";
    assert_eq!(
        list_preview(by_nobody, add, None),
        ("User added".into(), true)
    );
    assert_eq!(
        list_preview("<addmember></addmember>", add, None),
        ("User added".into(), true)
    );
    assert_eq!(
        list_preview("<p>Agenda</p>", "RichText/Media_Embed", None),
        ("Agenda".into(), false)
    );
    assert_eq!(row_preview("", "Text", None), (None, false));
    assert_eq!(
        row_preview("", "RichText/Media_Collaborate", None),
        (Some(String::new()), true)
    );
}

/// A conversation nobody can be named for goes by its id, and a last
/// message names its sender only when it's known not to be you.
#[test]
fn a_sender_is_named_only_when_it_isnt_you() {
    let id = "19:unnamed0657@thread.v2";
    let c = conv(json!({"id": id, "lastMessage": {"content": "hi", "messagetype": "Text"}}));
    assert_eq!(conversation_name(&c), id);

    let sent =
        json!({"lastMessage": {"from": "https://x/contacts/8:orgid:ANN", "imdisplayname": "Ann"}});
    assert_eq!(
        sender_name_unless(&sent, "8:orgid:me").as_deref(),
        Some("Ann")
    );
    assert_eq!(sender_name_unless(&sent, "8:orgid:ann"), None);
    // (Who you are isn't known: it may be your own name.)
    assert_eq!(sender_name_unless(&sent, ""), None);
}

/// A one-on-one's id names its other person only when both halves are
/// object ids: what stands beside yours in another id isn't somebody.
#[test]
fn only_object_ids_name_a_one_on_ones_other_person() {
    let other = "06570000-0000-0000-0000-000000000401";
    let id = |a: &str, b: &str| format!("19:{a}_{b}@unq.gbl.spaces");
    assert_eq!(
        other_member_oid(&id(ME_OID, other), ME_OID).as_deref(),
        Some(other)
    );
    assert_eq!(
        other_member_oid(&id(other, ME_OID), ME_OID).as_deref(),
        Some(other)
    );
    for odd in ["short", "zz570000-0000-0000-0000-000000000401", ""] {
        assert_eq!(other_member_oid(&id(odd, ME_OID), ME_OID), None, "{odd}");
        assert_eq!(other_member_oid(&id(ME_OID, odd), ME_OID), None, "{odd}");
    }
}

/// Graph's batch answers are matched by the ids asked with: one that
/// names no request changes nobody's name.
#[test]
fn a_batch_answer_to_no_request_names_nobody() {
    let asked = [
        ("8:orgid:a".to_string(), "a".to_string()),
        ("8:orgid:b".to_string(), "b".to_string()),
    ];
    let answer = |id: serde_json::Value, name: &str| json!({"id": id, "status": 200, "body": {"displayName": name}});
    let reply = json!({"responses": [
        answer(json!("1"), "Bea"),
        answer(json!("2"), "Past the end"),
        answer(json!("one"), "No number"),
        answer(json!(0), "Not text"),
    ]});
    assert_eq!(
        batch_people(&asked, Some(&reply), graph_name),
        [
            ("8:orgid:a".to_string(), Err(true)),
            ("8:orgid:b".to_string(), Ok("Bea".to_string())),
        ]
    );
}

/// Only a group chat's members are kept for its name: not a meeting's (the
/// sync has them), a one-on-one's or a system conversation's.
#[test]
fn members_are_kept_for_group_chats_names_only() {
    let members = ["8:orgid:x".to_string()];
    for id in [
        "48:notes0657@thread.v2",
        "19:noted0657@unq.gbl.spaces",
        "19:meeting_noted0657@thread.v2",
    ] {
        note_title_members(id, &members);
        assert!(known_title_members(id).is_empty(), "{id}");
    }
    let group = "19:noted0657@thread.v2";
    note_title_members(group, &members);
    assert_eq!(known_title_members(group), members);
    // (A read that found none doesn't take them away.)
    note_title_members(group, &[]);
    assert_eq!(known_title_members(group), members);
}

/// A retention horizon that is no time (JavaScript's Infinity and NaN,
/// which parse as numbers) is none.
#[test]
fn an_endless_retention_horizon_is_none() {
    for v in ["Infinity", "inf", "NaN"] {
        assert_eq!(retention_horizon(&json!(v)), 0, "{v}");
    }
}

/// A title says what a chat is called, and only then the id or the sync: a
/// titled one-on-one goes by its title and nobody is looked up for it, and
/// a meeting is a planning group by its kind only once it has a title for
/// Teams' prefix. An id with "meeting" in it is a group's, whatever it ends
/// in, and a meeting the sync lists without members shows none.
#[tokio::test]
async fn a_title_goes_before_the_other_person_and_the_syncs_kind() {
    let _turn = chat_list_turn().await;
    let server = MockServer::start();
    let client = server.sign_in();
    mock_aad(&server, "test-csa");
    let (lou, max) = (
        "06570000-0000-0000-0000-0000000000d1",
        "06570000-0000-0000-0000-0000000000d2",
    );
    let titled = format!("19:{ME_OID}_{lou}@unq.gbl.spaces");
    let plain = format!("19:{ME_OID}_{max}@unq.gbl.spaces");
    let short = "19:meeting_short0657@unq.gbl.spaces";
    let plan = "19:meeting_empty0657@thread.v2";
    let untitled = "19:meeting_noname0657@thread.v2";
    let said = |oid: &str, name: &str| {
        json!({"content": "<p>hi</p>", "messagetype": "RichText/Html", "imdisplayname": name,
            "from": format!("https://x/v1/users/ME/contacts/8:orgid:{oid}")})
    };
    server.json(
        "GET",
        SVC_LIST,
        200,
        page(
            json!([
                {"id": titled, "threadProperties": {"topic": "Lunch"}, "lastMessage": said(lou, "Lou Long")},
                {"id": plain, "lastMessage": said(max, "Max Long")},
                {"id": short, "threadProperties": {"topic": "Stand-up"}},
                {"id": plan, "threadProperties": {"threadType": "meeting", "topic": "Weekly"}},
                {"id": untitled, "threadProperties": {"threadType": "meeting"},
                 "lastMessage": said(lou, "Lou Long")},
            ]),
            None,
        ),
    );
    server.json(
        "GET",
        CLEAN_SYNC,
        200,
        json!({"chats": [
            {"id": plan, "chatType": "meeting", "meetingChatType": "backroom", "members": []},
            {"id": untitled, "chatType": "meeting", "meetingChatType": "backroom", "members": []},
        ], "metadata": {"syncToken": "token-title0657"}}),
    );
    mock_short_profiles(
        &server,
        SHORT_PROFILE,
        vec![
            json!({"mri": format!("8:orgid:{lou}"), "displayName": "Lou Long"}),
            json!({"mri": format!("8:orgid:{max}"), "displayName": "Max Long"}),
        ],
    );
    let chats = list_chats_data(&client, 30).await.unwrap();
    let got = |id: &str| {
        let c = find(&chats, id);
        (c.name.as_str(), c.is_group, c.backroom.as_str())
    };
    assert_eq!(got(&titled), ("Lunch", false, ""));
    assert_eq!(got(&plain), ("Max Long", false, ""));
    assert_eq!(got(short), ("Stand-up", true, ""));
    assert_eq!(got(plan), ("Planning group: Weekly", true, "meeting"));
    assert_eq!(got(untitled), ("Lou Long", true, ""), "no title yet");
    let c = find(&chats, plan);
    assert_eq!((c.member_names.len(), c.member_count), (0, 0));
    let asked: Vec<String> = server
        .requests_to(SHORT_PROFILE)
        .iter()
        .flat_map(|r| serde_json::from_slice::<Vec<String>>(&r.body).unwrap())
        .collect();
    assert!(asked.contains(&format!("8:orgid:{max}")), "{asked:?}");
    assert!(!asked.contains(&format!("8:orgid:{lou}")), "{asked:?}");
}

/// The command line program's list has what there is to read: not a message
/// you deleted, nor an event, which has no text of its own.
#[tokio::test]
async fn a_message_with_nothing_to_read_isnt_listed() {
    let server = MockServer::start();
    let client = server.sign_in();
    let chat = "19:nothing0657@thread.v2";
    let url = format!(
        "{CHAT_SVC}/v1/users/ME/conversations/{}/messages",
        crate::api::path_segment(chat)
    );
    let me = format!("https://x/v1/users/ME/contacts/{}", me_mri());
    server.json(
        "GET",
        &url,
        200,
        json!({"messages": [
            {"id": "3", "messagetype": "ThreadActivity/TopicUpdate", "imdisplayname": "", "from": me,
             "content": "<topicupdate><eventtime>1790000000000</eventtime><initiator>8:orgid:a</initiator><value>New name</value></topicupdate>"},
            {"id": "2", "messagetype": "Text", "content": "", "imdisplayname": "Test User", "from": me,
             "properties": {"deletetime": "1790000000000"}},
            {"id": "1", "messagetype": "Text", "content": "still here", "imdisplayname": "Test User", "from": me},
        ]}),
    );
    let got = read_messages_data(&client, chat, 10).await.unwrap();
    let said: Vec<&str> = got.iter().map(|m| m.content.as_str()).collect();
    assert_eq!(said, ["still here"]);

    // Deleted counts whatever text came with it, and blank text is none.
    let view = |deleted: bool, text: &str| crate::api::messages::MessageView {
        deleted,
        text: text.into(),
        ..Default::default()
    };
    let listed = |v| tui_message(v, None).map(|m| m.content);
    assert_eq!(listed(view(false, " hi ")).as_deref(), Some("hi"));
    assert_eq!(listed(view(true, "hi")), None, "deleted");
    assert_eq!(listed(view(false, " \n")), None, "blank");
}
