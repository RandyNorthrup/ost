// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Scheduled messages' requests against the local test server.

use super::*;
use crate::test_support::{MockServer, Reply};
use serde_json::json;

const DRAFTS: &str = "https://amer.ng.msg.teams.microsoft.com/v1/users/ME/drafts";

fn outgoing() -> Outgoing {
    Outgoing {
        conversation_id: "19:chat@thread.v2".into(),
        client_message_id: "1604876585425334945".into(),
        content: "<p>OST TEST scheduled</p>".into(),
        display_name: "Test User".into(),
        sender_mri: "8:orgid:me".into(),
        compose_time: "2026-11-10T14:35:03.399Z".into(),
        arrival_ms: 1_794_321_303_399,
        created_ms: 0,
        state: super::super::outbox::SendState::Sending,
        pipeline_status: None,
        failures: 0,
        queued: false,
        server_id: None,
        quote: None,
        importance: String::new(),
        mentions: String::new(),
        subject: String::new(),
        title: String::new(),
        banner_theme: None,
        banner_image: None,
        shared_in_main: false,
        threads_layout: false,
        ams_references: Vec::new(),
        blur_hash: Vec::new(),
        url_preview: None,
        url_preview_on_send: false,
        app_card: None,
        bot_message_back: false,
        loop_component: None,
        reply_permission: String::new(),
        cross_post_channels: Vec::new(),
        in_channel: false,
        files: Vec::new(),
        local_files: Vec::new(),
    }
}

#[tokio::test]
async fn schedule_posts_the_draft_and_reads_its_id() {
    let server = MockServer::start();
    let client = server.sign_in();
    // The id from the Location header.
    server.on("POST", DRAFTS, |_| {
        Reply::json(201, json!({})).header("location", &format!("{DRAFTS}/1794321304556/"))
    });
    let id = schedule(&client, fresh(&server), &outgoing(), 1_794_326_400_000)
        .await
        .unwrap();
    assert_eq!(id, "1794321304556");
    let sent = &server.requests_to(DRAFTS)[0];
    assert_eq!(sent.json(), schedule_body(&outgoing(), 1_794_326_400_000));
    assert_eq!(sent.header("authentication"), Some("skypetoken=test-skype"));

    // Else from the body: the message's id, or a numeric id.
    server.json("POST", DRAFTS, 201, json!({"message": {"id": "111"}}));
    assert_eq!(
        schedule(&client, fresh(&server), &outgoing(), 1)
            .await
            .unwrap(),
        "111"
    );
    server.json("POST", DRAFTS, 201, json!({"id": 222}));
    assert_eq!(
        schedule(&client, fresh(&server), &outgoing(), 1)
            .await
            .unwrap(),
        "222"
    );
    server.on("POST", DRAFTS, |_| Reply::status(201));
    assert_eq!(
        schedule(&client, fresh(&server), &outgoing(), 1)
            .await
            .unwrap(),
        ""
    );
    server.on("POST", DRAFTS, |_| Reply::status(400));
    assert!(
        schedule(&client, fresh(&server), &outgoing(), 1)
            .await
            .is_err()
    );
}

/// TASK-1079: a post for other channels too is refused before any
/// request, scheduled or edited (a scheduled draft can't cross-post, so it
/// would reach this channel alone); a post for this channel goes.
#[tokio::test]
async fn a_post_for_other_channels_is_never_scheduled() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.on("POST", DRAFTS, |_| Reply::json(201, json!({"id": "333"})));
    server.on("PUT", &format!("{DRAFTS}/1794321304556"), |_| {
        Reply::status(200)
    });
    let mut o = outgoing();
    o.conversation_id = "19:general@thread.tacv2".into();
    o.subject = "Plans".into();
    o.cross_post_channels = vec!["19:other@thread.tacv2".into()];
    let err = schedule(&client, fresh(&server), &o, 1_794_326_400_000)
        .await
        .unwrap_err();
    assert!(err.to_string().contains("other channels"), "{err}");
    assert!(
        edit(
            &client,
            "1794321304556",
            &o,
            1_794_326_400_000,
            &Kept::default()
        )
        .await
        .is_err()
    );
    assert!(server.requests_to(DRAFTS).is_empty());
    assert!(
        server
            .requests_to(&format!("{DRAFTS}/1794321304556"))
            .is_empty()
    );
    // This channel alone: scheduled as before.
    o.cross_post_channels.clear();
    assert_eq!(
        schedule(&client, fresh(&server), &o, 1_794_326_400_000)
            .await
            .unwrap(),
        "333"
    );
    assert_eq!(server.requests_to(DRAFTS).len(), 1);
}

#[tokio::test]
async fn edit_and_cancel_address_the_draft() {
    let server = MockServer::start();
    let client = server.sign_in();
    let url = format!("{DRAFTS}/1794321304556");
    server.on("PUT", &url, |_| Reply::status(200));
    server.on("DELETE", &url, |_| Reply::status(200));
    edit(
        &client,
        "1794321304556",
        &outgoing(),
        1_794_326_400_000,
        &Kept::default(),
    )
    .await
    .unwrap();
    cancel(&client, "1794321304556").await.unwrap();
    let sent = server.requests_to(&url);
    assert_eq!(sent[0].method, "PUT");
    let b = sent[0].json();
    assert_eq!(b["draftType"], "ScheduledDraft");
    assert_eq!(b["message"]["id"], "1794321304556");
    assert_eq!(b["message"]["properties"]["draftId"], "1794321304556");
    assert!(b["message"]["properties"]["edittime"].as_i64().unwrap() > 1_794_000_000_000);
    // (No files kept: the body's own, none.)
    assert_eq!(b["message"]["properties"]["files"], "[]");
    assert_eq!(sent[1].method, "DELETE");
    assert_eq!(
        sent[1].header("authentication"),
        Some("skypetoken=test-skype")
    );

    // Not a draft id: nothing sent.
    assert!(
        edit(&client, "1/x", &outgoing(), 1, &Kept::default())
            .await
            .is_err()
    );
    assert!(cancel(&client, "").await.is_err());
    assert_eq!(server.requests().len(), 2);
    server.on("DELETE", &url, |_| Reply::status(404));
    assert!(cancel(&client, "1794321304556").await.is_err());
}

#[tokio::test]
async fn list_reads_the_drafts() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.json(
        "GET",
        DRAFTS,
        200,
        json!({"drafts": [
            // Its details as a JSON string in its properties, an ISO time.
            {"id": "2", "messagetype": "RichText/Html", "content": "<p>Second</p>",
             "from": "https://x/contacts/8:orgid:me", "imdisplayname": "Test User",
             "composetime": "2026-11-10T14:50:52.301Z", "originalarrivaltime": "2026-11-10T14:50:52.301Z",
             "properties": {"draftType": "ScheduledDraft", "innerThreadId": "19:b@thread.v2",
                            "draftDetails": "{\"sendAt\":\"2026-11-11T00:00:00Z\"}"}},
            {"id": "1", "messagetype": "RichText/Html", "content": "<p>First</p>",
             "from": "https://x/contacts/8:orgid:me", "composetime": "2026-11-10T14:50:52.301Z",
             "originalarrivaltime": "2026-11-10T14:50:52.301Z",
             "draftType": "ScheduledDraft", "innerThreadId": "19:a@thread.v2", "draftDetails": {"sendAt": 1000}},
            // Not scheduled; no conversation; no time.
            {"id": "3", "content": "x", "draftType": "ReplyDraft", "innerThreadId": "19:a@thread.v2", "draftDetails": {"sendAt": 1}},
            {"id": "4", "content": "x", "draftDetails": {"sendAt": 1}},
            {"id": "5", "content": "x", "innerThreadId": "19:a@thread.v2", "draftDetails": {}},
        ]}),
    );
    let got = list(&client, "8:orgid:me", "Test User").await.unwrap();
    assert_eq!(
        got.iter().map(|s| s.id.as_str()).collect::<Vec<_>>(),
        ["1", "2"]
    );
    assert_eq!(got[0].send_at_ms, 1000);
    assert_eq!(got[1].conversation, "19:b@thread.v2");
    assert_eq!(
        got[1].send_at_ms,
        crate::clock::millis(crate::clock::parse_instant("2026-11-11T00:00:00Z").unwrap())
    );
    assert_eq!(
        server.requests_to(DRAFTS)[0].query("pageSize").as_deref(),
        Some("200")
    );

    // No drafts stream yet (404) reads as none; other errors fail.
    server.on("GET", DRAFTS, |_| Reply::status(404));
    assert!(list(&client, "8:orgid:me", "").await.unwrap().is_empty());
    // (Kept as missing, TASK-0916, until something says it may exist.)
    crate::api::missing::changed(crate::api::missing::What::Drafts);
    server.on("GET", DRAFTS, |_| Reply::status(500));
    assert!(list(&client, "8:orgid:me", "").await.is_err());
    server.on("GET", DRAFTS, |_| Reply::text(200, "?"));
    assert!(list(&client, "8:orgid:me", "").await.is_err());
}

#[test]
fn kept_parts_edge_cases() {
    // An unclosed video, a non-AMS video, cards as an object.
    let draft = json!({
        "content": "<video src=\"x\">plain</video><video itemtype=\"http://schema.skype.com/AMSVideo\">",
        "properties": {"cards": [{"appId": "FluidEmbedCard", "cardClientId": "", "content": {"componentUrl": "u"}}]},
    });
    let (clips, refs, lp) = kept_parts(&draft, true, true);
    assert!(clips.is_empty());
    assert!(refs.is_empty());
    assert!(lp.is_none(), "a Loop card without its id isn't kept");
    assert_eq!(object(Some(&json!("not json"))), serde_json::Value::Null);
    assert_eq!(send_at(&json!({"sendAt": "12"})), Some(12));
    assert_eq!(send_at(&json!({"sendAt": true})), None);
}

/// A scheduled message Teams made with a file (TASK-1165): its edit's PUT
/// carries the draft's files over byte for byte, in the form it holds them.
#[tokio::test]
async fn an_edit_keeps_the_drafts_files_as_they_are() {
    let server = MockServer::start();
    let client = server.sign_in();
    let url = format!("{DRAFTS}/1794321304557");
    server.on("PUT", &url, |_| Reply::status(200));
    let as_string = r#"[{"@type":"http://schema.skype.com/File","version":2,"id":"7a1c","baseUrl":"https://contoso-my.sharepoint.com/personal/a/","type":"txt","title":"plan.txt","state":"active","objectUrl":"https://contoso-my.sharepoint.com/personal/a/Documents/Microsoft%20Teams%20Chat%20Files/plan.txt","providerData":"","itemid":"7a1c","fileName":"plan.txt","fileType":"txt","fileInfo":{"itemId":null,"fileUrl":"https://contoso-my.sharepoint.com/personal/a/Documents/Microsoft%20Teams%20Chat%20Files/plan.txt","siteUrl":"https://contoso-my.sharepoint.com/personal/a/","serverRelativeUrl":"","shareUrl":"","shareId":""},"fileChicletState":{"serviceName":"p2p","state":"active"}}]"#;
    let draft = json!({"id": "1794321304557", "content": "<p>with a file</p>",
        "properties": {"files": as_string, "draftId": "1794321304557"}});
    let mut o = outgoing();
    let kept = onto_draft(&mut o, &draft, true, true);
    edit(&client, "1794321304557", &o, 1_794_326_400_000, &kept)
        .await
        .unwrap();
    let b = server.requests_to(&url)[0].json();
    assert_eq!(
        b["message"]["properties"]["files"],
        json!(as_string),
        "the same string, byte for byte"
    );
    assert_eq!(b["message"]["content"], outgoing().content, "the new text");
}

/// An edit goes only onto its draft still waiting (TASK-1165): the
/// drafts list is read first; sent or cancelled (a tombstone, or missing
/// once its time has passed) or not found, no PUT at all.
#[tokio::test]
async fn an_edit_is_put_only_onto_its_waiting_draft() {
    let now = crate::clock::now_ms();
    let (past, future) = (now - 60_000, now + 3_600_000);
    let waiting = json!({"id": "1794321304559", "content": "<p>at two</p>",
        "properties": {"files": "[{\"title\":\"plan.txt\"}]", "subject": "Plans"}});
    let tomb = json!({"id": "1794321304559", "content": "", "properties": {"deletetime": 1}});
    let other = json!({"id": "1794321304560", "content": "<p>other</p>"});
    for (name, page, at, made) in [
        ("waiting", json!({"drafts": [waiting]}), future, Ok(())),
        ("tombstone", json!({"drafts": [tomb]}), future, Err(true)),
        (
            "missing, its time passed",
            json!({"drafts": [other.clone()]}),
            past,
            Err(true),
        ),
        ("missing", json!({"drafts": [other]}), future, Err(false)),
    ] {
        let server = MockServer::start();
        let client = server.sign_in();
        let url = format!("{DRAFTS}/1794321304559");
        let p = page.clone();
        server.on("GET", DRAFTS, move |_| Reply::json(200, p.clone()));
        server.on("PUT", &url, |_| Reply::status(200));
        let mut o = outgoing();
        let r = edit_draft(
            &client,
            fresh(&server),
            "1794321304559",
            &mut o,
            future,
            at,
            true,
            true,
        )
        .await;
        let puts = server.requests_to(&url);
        match made {
            Ok(()) => {
                r.unwrap();
                assert_eq!(puts.len(), 1, "{name}");
                let b = puts[0].json();
                assert_eq!(
                    b["message"]["properties"]["files"],
                    "[{\"title\":\"plan.txt\"}]"
                );
                assert_eq!(b["message"]["properties"]["subject"], "Plans");
            }
            Err(gone) => {
                let e = r.unwrap_err();
                assert_eq!(
                    e.downcast_ref::<NotWaiting>(),
                    Some(&NotWaiting { gone }),
                    "{name}"
                );
                assert!(puts.is_empty(), "{name}: no PUT");
            }
        }
        assert_eq!(
            server
                .requests_to(DRAFTS)
                .iter()
                .filter(|r| r.method == "GET")
                .count(),
            1,
            "{name}: the list read once"
        );
    }
}

// A cancel is Teams' DELETE: no body and no content type, where OST's sent
// `null` as JSON (TASK-1178).
#[tokio::test]
async fn a_cancel_goes_without_a_body_as_teams_sends_it() {
    let server = MockServer::start();
    let client = server.sign_in();
    let url = format!("{DRAFTS}/1798242986651");
    server.on("DELETE", &url, |_| Reply::status(200));
    cancel(&client, "1798242986651").await.unwrap();
    let sent = server.requests_to(&url);
    assert_eq!(sent.len(), 1);
    assert!(sent[0].body.is_empty(), "{:?}", sent[0].text());
    assert_eq!(sent[0].header("content-type"), None);
}

fn later() -> i64 {
    crate::clock::now_ms() + 3_600_000
}

/// The client each try of a cancel, a schedule or an edit takes (TASK-1178):
/// the test's sign-in, as it is then.
fn fresh(server: &MockServer) -> impl Fn() -> std::future::Ready<Result<TeamsClient>> + '_ {
    move || std::future::ready(Ok(server.sign_in()))
}

/// The hold ends here, not in another test given this server's port.
async fn open_gate(url: &str) {
    use crate::api::client::chat_gate;
    tokio::time::sleep(chat_gate::remaining(url)).await;
    chat_gate::note(url, 200, None);
}

// A cancel someone chose waits out the chat service's hold, as Teams'
// transport does, where a plain call is refused at once without reaching
// the service; a 429 is asked again; it reaches the service once it may
// (TASK-1178).
#[tokio::test]
async fn a_cancel_under_a_hold_waits_it_out_and_goes() {
    use crate::api::client::chat_gate;
    let server = MockServer::start();
    let client = server.sign_in();
    let url = format!("{DRAFTS}/1798242986651");
    server.sequence(
        "DELETE",
        &url,
        vec![
            Reply::json(429, json!({})).header("retry-after", "1"),
            Reply::status(200),
        ],
    );
    // A hold another call met (3 s: longer than a call waits out).
    chat_gate::note(&url, 429, Some(std::time::Duration::from_secs(3)));
    let e = cancel(&client, "1798242986651").await.unwrap_err();
    assert!(format!("{e:#}").contains("throttled"), "{e:#}");
    assert!(server.requests_to(&url).is_empty());
    let started = std::time::Instant::now();
    let got = cancel_waiting(&client, fresh(&server), "1798242986651", later(), || true)
        .await
        .unwrap();
    assert_eq!(got, Cancelled::Done);
    // The hold, then the 429's wait (1 s), then the DELETE that took.
    assert!(started.elapsed() >= std::time::Duration::from_secs(3));
    let sent = server.requests_to(&url);
    assert_eq!(sent.len(), 2);
    assert!(sent.iter().all(|r| r.method == "DELETE"));
    // Its time not come: the list isn't read.
    assert!(server.requests_to(&format!("{DRAFTS}?")).is_empty());
    open_gate(&url).await;
}

// A wait ended (a quit, a sign-out, another account) sends nothing, and says
// so (TASK-1178).
#[tokio::test]
async fn a_cancel_whose_wait_is_ended_sends_nothing() {
    use crate::api::client::{chat_gate, user_action};
    let server = MockServer::start();
    let client = server.sign_in();
    let url = format!("{DRAFTS}/1798242986651");
    server.on("DELETE", &url, |_| Reply::status(200));
    chat_gate::note(&url, 429, Some(std::time::Duration::from_secs(3)));
    let asked = std::time::Instant::now();
    let still = move || asked.elapsed() < std::time::Duration::from_millis(600);
    let e = cancel_waiting(&client, fresh(&server), "1798242986651", later(), still)
        .await
        .unwrap_err();
    assert!(user_action::stopped(&e), "{e:#}");
    assert!(asked.elapsed() < std::time::Duration::from_secs(2));
    assert!(server.requests().is_empty());
    open_gate(&url).await;
}

// The message's time came while its cancel waited: the drafts list is read
// first and judged as an edit judges it (TASK-1165's edit_onto). Only a list
// that proves it gone (a whole list without it, its draft emptied) means it
// was sent: nothing is deleted. Still listed, or not known (the service had
// no list: a kept 404; a full page of other drafts; files without a text,
// which a sent draft may keep), the DELETE goes: a
// cancel never sent is the harm (TASK-1178).
#[tokio::test]
async fn a_cancel_whose_time_came_goes_unless_the_list_proves_it_sent() {
    let id = "1798242986651";
    let draft = |id: &str, content: &str| {
        json!({"id": id, "messagetype": "RichText/Html", "content": content,
             "from": "https://x/contacts/8:orgid:me", "composetime": "2026-11-10T14:50:52.301Z",
             "originalarrivaltime": "2026-11-10T14:50:52.301Z",
             "draftType": "ScheduledDraft", "innerThreadId": "19:a@thread.v2", "draftDetails": {"sendAt": 1000}})
    };
    let mut files_alone = draft(id, "");
    files_alone["properties"] = json!({"files": [{"fileName": "a.txt"}]});
    let full: Vec<_> = (0..200)
        .map(|n| draft(&format!("17970000{n:05}"), "<p>a box draft</p>"))
        .collect();
    for (name, list, sent_first) in [
        (
            "a whole list without it",
            Some(json!({"drafts": [draft("17", "<p>x</p>")]})),
            true,
        ),
        (
            "its draft emptied",
            Some(json!({"drafts": [draft(id, "")]})),
            true,
        ),
        (
            "still listed",
            Some(json!({"drafts": [draft(id, "<p>x</p>")]})),
            false,
        ),
        (
            "files alone, maybe sent",
            Some(json!({"drafts": [files_alone]})),
            false,
        ),
        ("no list (404)", None, false),
        (
            "a full page of others",
            Some(json!({"drafts": full})),
            false,
        ),
    ] {
        let server = MockServer::start();
        let client = server.sign_in();
        let url = format!("{DRAFTS}/{id}");
        server.on("DELETE", &url, |_| Reply::status(200));
        match list {
            Some(l) => server.json("GET", DRAFTS, 200, l),
            None => server.json("GET", DRAFTS, 404, json!({})),
        };
        let past = crate::clock::now_ms() - 1;
        let got = cancel_waiting(&client, fresh(&server), id, past, || true)
            .await
            .unwrap();
        let deletes = server.requests_to(&url).len();
        if sent_first {
            assert_eq!(got, Cancelled::SentFirst, "{name}");
            assert_eq!(deletes, 0, "{name}: nothing deleted");
        } else {
            assert_eq!(got, Cancelled::Done, "{name}");
            assert_eq!(deletes, 1, "{name}: the DELETE went");
        }
    }
}

// The DELETE's own 404 or 410 says the draft is gone: cancelled (elsewhere)
// before its time, sent after it; never "couldn't cancel", whose message
// would still go (TASK-1178). Another refusal is one.
#[tokio::test]
async fn a_cancels_404_is_gone_not_a_failure() {
    let id = "1798242986652";
    for (status, at, got) in [
        (404, later(), Ok(Cancelled::Done)),
        (410, later(), Ok(Cancelled::Done)),
        (404, crate::clock::now_ms() - 1, Ok(Cancelled::SentFirst)),
        (403, later(), Err(())),
    ] {
        let server = MockServer::start();
        let client = server.sign_in();
        let url = format!("{DRAFTS}/{id}");
        server.on("DELETE", &url, move |_| Reply::json(status, json!({})));
        // (Its time passed: the list read can't prove it gone.)
        server.json("GET", DRAFTS, 404, json!({}));
        let r = cancel_waiting(&client, fresh(&server), id, at, || true).await;
        assert_eq!(r.map_err(|_| ()), got, "{status}");
        assert_eq!(server.requests_to(&url).len(), 1, "{status}");
    }
}

// Each try of a cancel goes with the sign-in as it is then, taken after the
// wait: tokens that lapsed in a long hold are renewed, and the account is
// checked from the same read as the token (TASK-1178).
#[tokio::test]
async fn each_try_of_a_cancel_takes_the_sign_in_as_it_is_then() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let server = MockServer::start();
    let client = server.sign_in();
    let url = format!("{DRAFTS}/1798242986653");
    server.sequence(
        "DELETE",
        &url,
        vec![
            Reply::json(429, json!({})).header("retry-after", "1"),
            Reply::status(200),
        ],
    );
    let taken = AtomicUsize::new(0);
    let renew = || {
        taken.fetch_add(1, Ordering::Relaxed);
        std::future::ready(Ok(server.sign_in()))
    };
    let got = cancel_waiting(&client, renew, "1798242986653", later(), || true)
        .await
        .unwrap();
    assert_eq!(got, Cancelled::Done);
    assert_eq!(server.requests_to(&url).len(), 2);
    assert_eq!(taken.load(Ordering::Relaxed), 2, "a client per try");
    open_gate(&url).await;
}

// Another account signs in while a cancel waits out a hold: the try right
// after the wait finds the sign-in isn't the cancel's account (its renew
// says so, from the same read as the token) and nothing goes, not even
// once with the other account's token (TASK-1178).
#[tokio::test]
async fn a_cancel_sends_nothing_once_another_account_signed_in() {
    use crate::api::client::{chat_gate, user_action};
    let server = MockServer::start();
    let client = server.sign_in();
    let url = format!("{DRAFTS}/1798242986654");
    server.on("DELETE", &url, |_| Reply::status(200));
    chat_gate::note(&url, 429, Some(std::time::Duration::from_secs(3)));
    let other = || {
        std::future::ready(Err::<TeamsClient, _>(anyhow::Error::from(
            user_action::Stopped,
        )))
    };
    let e = cancel_waiting(&client, other, "1798242986654", later(), || true)
        .await
        .unwrap_err();
    assert!(user_action::stopped(&e), "{e:#}");
    assert!(server.requests_to(&url).is_empty(), "no DELETE at all");
    open_gate(&url).await;
}

// Teams' chat transport's backoff between retries: 1 s doubling, at most
// 300 s; four retries (TASK-1178).
#[test]
fn a_persons_action_retries_as_teams_transport_does() {
    use crate::api::client::user_action::{RETRIES, backoff};
    use std::time::Duration;
    assert_eq!(RETRIES, 4);
    assert_eq!(backoff(1), Duration::from_secs(1));
    assert_eq!(backoff(4), Duration::from_secs(8));
    assert_eq!(backoff(9), Duration::from_secs(256));
    assert_eq!(backoff(10), Duration::from_secs(300));
    assert_eq!(backoff(40), Duration::from_secs(300));
}

/// A 429 as [`TeamsClient`]'s calls give it.
fn refused(asked: Option<std::time::Duration>) -> anyhow::Error {
    crate::api::client::HttpError {
        status: 429,
        url: DRAFTS.into(),
        body: String::new(),
        retry_after: asked,
    }
    .into()
}

/// TASK-1002: a message scheduled while the chat service throttles waits
/// out its Retry-After and goes again, the same message (its id with it);
/// it's scheduled once. Before, the first 429 gave it back to its box.
#[tokio::test]
async fn scheduling_waits_out_a_429_and_schedules_once() {
    let server = MockServer::start();
    let client = server.sign_in();
    let made = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let (asked, kept) = (std::sync::atomic::AtomicU32::new(0), made.clone());
    server.on("POST", DRAFTS, move |r| {
        if asked.fetch_add(1, std::sync::atomic::Ordering::SeqCst) == 0 {
            return Reply::json(429, json!({})).header("retry-after", "1");
        }
        kept.lock().unwrap().push(r.json());
        Reply::json(201, json!({})).header("location", &format!("{DRAFTS}/1794321304556"))
    });
    let started = std::time::Instant::now();
    let at = later();
    let id = schedule(&client, fresh(&server), &outgoing(), at)
        .await
        .unwrap();
    assert_eq!(id, "1794321304556");
    assert!(started.elapsed() >= std::time::Duration::from_secs(1));
    assert_eq!(*made.lock().unwrap(), [schedule_body(&outgoing(), at)]);
    let sent = server.requests_to(DRAFTS);
    assert_eq!(sent.len(), 2);
    assert_eq!(sent[0].json(), sent[1].json(), "the same message again");
}

/// A hold another call met is waited out too, where a plain call is
/// refused without reaching the service (TASK-1002).
#[tokio::test]
async fn scheduling_under_a_hold_waits_it_out() {
    use crate::api::client::chat_gate;
    let server = MockServer::start();
    let client = server.sign_in();
    server.json("POST", DRAFTS, 201, json!({"id": 7}));
    chat_gate::note(DRAFTS, 429, Some(std::time::Duration::from_secs(3)));
    let started = std::time::Instant::now();
    let id = schedule(&client, fresh(&server), &outgoing(), later())
        .await
        .unwrap();
    assert_eq!(id, "7");
    assert!(started.elapsed() >= std::time::Duration::from_secs(3));
    assert_eq!(server.requests_to(DRAFTS).len(), 1);
}

/// It fails for good where a send does: at once when asked to wait longer
/// than the outbox waits, and after the outbox's number of tries
/// (TASK-1002; `transport_retry`).
#[tokio::test(start_paused = true)]
async fn scheduling_gives_up_where_a_send_does() {
    use std::time::Duration;
    let server = MockServer::start();
    let client = server.sign_in();
    for (asked, tries, waited) in [
        (Some(Duration::from_secs(301)), 1, 0),
        (Some(Duration::from_secs(300)), 5, 4 * 300),
        (None, 5, 1 + 2 + 4 + 8),
    ] {
        let calls = std::cell::Cell::new(0);
        let started = tokio::time::Instant::now();
        let e = past_throttle(&client, fresh(&server), later(), |_| {
            calls.set(calls.get() + 1);
            std::future::ready(Err::<(), _>(refused(asked)))
        })
        .await
        .unwrap_err();
        assert!(format!("{e:#}").contains("HTTP 429"), "{e:#}");
        assert_eq!(calls.get(), tries, "{asked:?}");
        // (Each step of the wait rounds up to a whole millisecond.)
        let took = started.elapsed().as_secs();
        assert!((waited..waited + 6).contains(&took), "{asked:?}: {took} s");
        // The rule of the outbox itself, not one like it.
        let mut counts = Counts::default();
        let ms = asked.map(|d| d.as_millis() as u64);
        assert!(
            transport_retry(tries - 1, Some(429), &mut counts, ms).is_none(),
            "a send gives up there too"
        );
    }
}

/// Only a 429 is asked again: after a lost answer or a 5xx the draft may
/// be there, and a second one is a second message (TASK-1002).
#[tokio::test]
async fn scheduling_never_asks_again_after_an_error_that_may_have_scheduled_it() {
    for status in [500, 502, 503] {
        let server = MockServer::start();
        let client = server.sign_in();
        server.on("POST", DRAFTS, move |_| Reply::status(status));
        let r = schedule(&client, fresh(&server), &outgoing(), later()).await;
        assert!(r.is_err(), "{status}");
        assert_eq!(server.requests_to(DRAFTS).len(), 1, "{status}");
    }
}

/// The wait ends with nothing sent once its time has come or its account
/// is signed out; the same account's sign-in renewed doesn't end it
/// (TASK-1002).
#[tokio::test]
async fn a_wait_to_schedule_ends_with_its_time_or_its_sign_in() {
    use crate::api::client::chat_gate;
    use std::time::Duration;
    for (what, at, sent) in [
        ("its time came", Some(600), 0),
        ("signed out", None, 0),
        ("renewed", None, 1),
    ] {
        let server = MockServer::start();
        let client = server.sign_in();
        server.json("POST", DRAFTS, 201, json!({"id": 7}));
        chat_gate::note(DRAFTS, 429, Some(Duration::from_secs(3)));
        let at = at.map_or_else(later, |ms| crate::clock::now_ms() + ms);
        let o = outgoing();
        let meanwhile = async {
            tokio::time::sleep(Duration::from_millis(300)).await;
            match what {
                "signed out" => server.sign_out(),
                "renewed" => server.renew_sign_in(),
                _ => {}
            }
        };
        let (r, ()) = tokio::join!(schedule(&client, fresh(&server), &o, at), meanwhile);
        assert_eq!(server.requests_to(DRAFTS).len(), sent, "{what}");
        match r {
            Ok(id) => assert_eq!((id.as_str(), sent), ("7", 1), "{what}"),
            Err(e) => assert!(sent == 0 && user_action::stopped(&e), "{what}: {e:#}"),
        }
    }
}

/// The Skype token a message, or an edit of a scheduled one, began its wait
/// with has run out by the time it may go, and another task has renewed the
/// sign-in meanwhile: it goes, once, with the new token. Before, it failed
/// with "Skype token expired" and nothing went (TASK-1002).
#[tokio::test]
async fn a_try_after_the_wait_takes_the_sign_in_as_it_is_then() {
    use crate::api::client::chat_gate;
    let id = "1794321304559";
    let with = |token: &str, lasts: u64| {
        let mut c = crate::test_support::signed_in_config();
        c.set_skype_token(token.into(), Some(lasts));
        c
    };
    for edits in [false, true] {
        let server = MockServer::start();
        let client = server.sign_in_with(with("run-out", 0));
        let draft = json!({"id": id, "content": "<p>at two</p>"});
        server.json("GET", DRAFTS, 200, json!({ "drafts": [draft] }));
        server.json("POST", DRAFTS, 201, json!({"id": 7}));
        server.on("PUT", &format!("{DRAFTS}/{id}"), |_| Reply::status(200));
        chat_gate::note(DRAFTS, 429, Some(std::time::Duration::from_secs(3)));
        let (mut o, at) = (outgoing(), later());
        let going = async {
            if edits {
                edit_draft(&client, TeamsClient::new, id, &mut o, at, at, true, true).await
            } else {
                let made = schedule(&client, TeamsClient::new, &o, at).await;
                made.map(|id| assert_eq!(id, "7"))
            }
        };
        // (Asked for once the wait has begun: join polls in this order.)
        let renewed = async {
            let _ = server.sign_in_with(with("renewed", 3600));
        };
        let (r, ()) = tokio::join!(going, renewed);
        r.unwrap();
        let all = server.requests();
        let made = if edits { "PUT" } else { "POST" };
        assert_eq!(all.iter().filter(|r| r.method == made).count(), 1, "{made}");
        for r in &all {
            let token = r.header("authentication");
            assert_eq!(token, Some("skypetoken=renewed"), "{} {}", r.method, r.url);
        }
    }
}

/// Signed out while a try renews its sign-in: nothing goes out, though the
/// client it was given would still do (TASK-1002).
#[tokio::test]
async fn nothing_goes_once_signed_out_while_the_sign_in_is_renewed() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.json("POST", DRAFTS, 201, json!({"id": 7}));
    let renew = || {
        let client = server.sign_in();
        server.sign_out();
        std::future::ready(Ok(client))
    };
    let e = schedule(&client, renew, &outgoing(), later())
        .await
        .unwrap_err();
    assert!(user_action::stopped(&e), "{e:#}");
    assert!(server.requests().is_empty());
}

/// An edit of a scheduled message waits out a 429 as well (TASK-1002),
/// reading the list again before the next try: onto the draft as it is
/// then, its clip put back once; sent meanwhile, there's no second PUT.
#[tokio::test]
async fn an_edit_waits_out_a_429_and_looks_at_the_draft_again() {
    let clip = "<video itemtype=\"http://schema.skype.com/AMSVideo\" src=\"x\">c</video>";
    let waiting =
        json!({"id": "1794321304559", "content": format!("<p>&nbsp;</p>{clip}<p>at two</p>")});
    let tomb = json!({"id": "1794321304559", "content": "", "properties": {"deletetime": 1}});
    for (second, puts) in [(waiting.clone(), 2), (tomb, 1)] {
        let server = MockServer::start();
        let client = server.sign_in();
        let url = format!("{DRAFTS}/1794321304559");
        let page = |d: &serde_json::Value| Reply::json(200, json!({ "drafts": [d] }));
        server.sequence("GET", DRAFTS, vec![page(&waiting), page(&second)]);
        server.sequence(
            "PUT",
            &url,
            vec![
                Reply::json(429, json!({})).header("retry-after", "1"),
                Reply::status(200),
            ],
        );
        let mut o = outgoing();
        let at = later();
        let r = edit_draft(
            &client,
            fresh(&server),
            "1794321304559",
            &mut o,
            at,
            at,
            true,
            true,
        )
        .await;
        let sent = server.requests_to(&url);
        assert_eq!(sent.len(), puts);
        let content = sent[puts - 1].json()["message"]["content"].clone();
        let content = content.as_str().unwrap_or_default();
        assert_eq!(content.matches("<video").count(), 1, "{content}");
        if puts == 2 {
            r.unwrap();
            assert_eq!(o.content, content, "as saved");
        } else {
            let e = r.unwrap_err();
            let gone = NotWaiting { gone: true };
            assert_eq!(e.downcast_ref::<NotWaiting>(), Some(&gone), "{e:#}");
        }
    }
}
