// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! What is kept of a post that missed some of its channels, from the
//! service's answers (TASK-1335). The store is the process's own: each test
//! has cross-posts of its own, and the one that empties it runs alone.

use super::*;
use crate::api::messages::{EditExtras, edit_message_with, new_cross_post};
use crate::test_support::MockServer;
use serde_json::{Value, json};

const CHAT: &str = "https://amer.ng.msg.teams.microsoft.com";
const TEAMS: &str = "https://teams.microsoft.com/api/csa/amer/api/v1/teams/";
const CROSS: &str = "https://teams.microsoft.com/api/csa/amer/api/v1/teams/users/me/crossposts";
const OWN: &str = "19:own@thread.tacv2";
const OTHER: &str = "19:other@thread.tacv2";
const THIRD: &str = "19:third@thread.tacv2";

static ALONE: tokio::sync::RwLock<()> = tokio::sync::RwLock::const_new(());

fn signed_in() -> (MockServer, TeamsClient) {
    let server = MockServer::start();
    let client = server.sign_in();
    server.mint_tokens();
    (server, client)
}

/// The answer to a new post `post` of the cross-post `id`.
fn answer(id: &str, post: &str, failed: Value) -> Value {
    json!({ "crossPostId": id, "parentMessageId": post, "failedChannelIds": failed })
}

fn kept(id: &str) -> Option<Missed> {
    all().remove(id)
}

/// A post of yours in [`OWN`] that went to other channels too.
fn own_post(server: &MockServer, id: &str, cross: &str) {
    own_post_as(server, id, cross, |_| {});
}

/// The same, changed by `change`.
fn own_post_as(server: &MockServer, id: &str, cross: &str, change: impl FnOnce(&mut Value)) {
    let mut post = json!({
        "id": id, "clientmessageid": format!("c{id}"), "messagetype": "RichText/Html",
        "contenttype": "Text", "content": "<p>first <b>line</b></p>",
        "from": format!("{CHAT}/v1/users/ME/contacts/8:orgid:{}", crate::test_support::ME_OID),
        "imdisplayname": "Ann", "conversationid": OWN,
        "originalarrivaltime": "2026-11-01T10:00:00.000Z",
        "composetime": "2026-11-01T10:00:00.000Z",
        "properties": { "subject": "Plans", "replyPermission": "AuthorAndOwners", "importance": "high" },
    });
    change(&mut post);
    if !cross.is_empty() {
        post["properties"]["crossPostId"] = cross.into();
        server.json(
            "GET",
            &format!("{CROSS}/{cross}"),
            200,
            json!({ "successfulChannelIds": [OTHER, OWN] }),
        );
    }
    server.json(
        "GET",
        &format!("{CHAT}/v1/users/ME/conversations/19%3Aown%40thread.tacv2/messages/{id}"),
        200,
        post,
    );
}

async fn post(client: &TeamsClient) -> String {
    let others = [OTHER.to_string(), THIRD.to_string()];
    new_cross_post(client, &json!({ "content": "<p>x</p>" }), OWN, &others)
        .await
        .unwrap()
}

/// A post's answer names the channels it didn't reach: they're kept for
/// it, with Retry only while one of them may take it later. An answer that
/// names none leaves nothing.
#[tokio::test]
async fn a_post_keeps_the_channels_it_missed() {
    let _shared = ALONE.read().await;
    let (server, client) = signed_in();
    let cases = [
        (json!({ OTHER: 403, THIRD: 429 }), vec![OTHER, THIRD], true),
        (json!({ THIRD: 403 }), vec![THIRD], false),
        (json!({ OTHER: 408 }), vec![OTHER], true),
        (json!({ OTHER: 409 }), vec![OTHER], true),
        (json!({ OTHER: 412 }), vec![OTHER], true),
        (json!({ OTHER: 500 }), vec![OTHER], true),
        (json!({ OTHER: 404 }), vec![OTHER], false),
    ];
    for (i, (failed, channels, can_retry)) in cases.into_iter().enumerate() {
        let id = format!("miss{i}");
        let mut told = changes();
        told.mark_unchanged();
        server.json("POST", CROSS, 201, answer(&id, "2000", failed));
        assert_eq!(post(&client).await, "2000");
        assert_eq!(
            kept(&id),
            Some(Missed {
                channel: OWN.into(),
                post: "2000".into(),
                edit: false,
                channels: channels.iter().map(|c| c.to_string()).collect(),
                taken_out: vec![],
                can_retry,
                retrying: false,
            }),
            "case {i}"
        );
        assert!(told.has_changed().unwrap(), "the page is told");
    }
    for (id, failed) in [("whole1", json!({})), ("whole2", Value::Null)] {
        server.json("POST", CROSS, 201, answer(id, "2001", failed));
        assert_eq!(post(&client).await, "2001");
        assert_eq!(kept(id), None);
    }
}

/// An edit that misses a channel says so of the edit; the next one that
/// reaches all of them takes it away.
#[tokio::test]
async fn an_edit_keeps_the_channels_it_missed() {
    let _shared = ALONE.read().await;
    let (server, client) = signed_in();
    own_post(&server, "2100", "edited1");
    let put = format!("{CROSS}/edited1");
    let edit = async |x: &EditExtras| {
        edit_message_with(&client, OWN, "2100", "<p>new</p>", None, None, x)
            .await
            .unwrap();
    };
    server.json(
        "PUT",
        &put,
        200,
        json!({ "failedChannelIds": { OTHER: 403 } }),
    );
    edit(&EditExtras::default()).await;
    let m = kept("edited1").unwrap();
    assert!(m.edit && !m.can_retry, "{m:?}");
    assert_eq!((m.channel.as_str(), m.post.as_str()), (OWN, "2100"));
    assert_eq!(m.channels, [OTHER]);
    server.json("PUT", &put, 200, json!({ "failedChannelIds": {} }));
    edit(&EditExtras::default()).await;
    assert_eq!(kept("edited1"), None);

    // Given other channels in its edit, it's a post there that missed one.
    own_post(&server, "2101", "");
    server.json(
        "POST",
        TEAMS,
        201,
        answer("given1", "2101", json!({ THIRD: 500 })),
    );
    edit_message_with(
        &client,
        OWN,
        "2101",
        "<p>new</p>",
        None,
        None,
        &EditExtras {
            cross_channels: Some(vec![THIRD.into()]),
            team_id: "19:team@thread.tacv2".into(),
            post: true,
            ..Default::default()
        },
    )
    .await
    .unwrap();
    let m = kept("given1").unwrap();
    assert!(!m.edit && m.can_retry, "{m:?}");
    assert_eq!(
        (m.post.as_str(), &m.channels[..]),
        ("2101", &[THIRD.to_string()][..])
    );
}

/// Retry asks for the post again by its cross-post, with no body: what the
/// answer still misses is kept, a refusal leaves it all as it was.
#[tokio::test]
async fn a_retry_asks_for_the_channels_a_post_missed() {
    let _shared = ALONE.read().await;
    let (server, client) = signed_in();
    server.json(
        "POST",
        CROSS,
        201,
        answer("again1", "2200", json!({ OTHER: 429, THIRD: 500 })),
    );
    post(&client).await;
    let url = format!("{CROSS}/again1");

    server.json("POST", &url, 503, json!({}));
    retry(&client, "again1").await.unwrap_err();
    let m = kept("again1").unwrap();
    assert!(m.can_retry && !m.retrying, "{m:?}");
    assert_eq!(m.channels, [OTHER, THIRD]);

    // (While it's asked, a second one doesn't go, and nothing is said.)
    server.on("POST", &url, |_| {
        assert!(kept("again1").unwrap().retrying);
        crate::test_support::Reply::json(200, answer("again1", "2200", json!({ THIRD: 403 })))
    });
    let before = server.requests_to(&url).len();
    let (a, b) = tokio::join!(retry(&client, "again1"), retry(&client, "again1"));
    a.unwrap();
    b.unwrap();
    let asked = server.requests_to(&url);
    assert_eq!(asked.len(), before + 1);
    assert_eq!(asked.last().unwrap().url, url);
    assert!(asked.last().unwrap().body.is_empty(), "no body");
    let m = kept("again1").unwrap();
    assert_eq!(
        (&m.channels[..], m.can_retry),
        (&[THIRD.to_string()][..], false)
    );
    assert_eq!((m.channel.as_str(), m.post.as_str()), (OWN, "2200"));

    server.json("POST", &url, 200, answer("again1", "2200", json!({})));
    retry(&client, "again1").await.unwrap();
    assert_eq!(kept("again1"), None);
    retry(&client, "again1").await.unwrap_err();
}

/// Retry after an edit saves the post again as it is now, in all of its
/// channels, with its subject, who may reply and its delivery option.
#[tokio::test]
async fn a_retried_edit_saves_the_post_as_it_is() {
    let _shared = ALONE.read().await;
    let (server, client) = signed_in();
    own_post(&server, "2300", "edited2");
    let put = format!("{CROSS}/edited2");
    server.json(
        "PUT",
        &put,
        200,
        json!({ "failedChannelIds": { OTHER: 429 } }),
    );
    let x = EditExtras::default();
    edit_message_with(&client, OWN, "2300", "<p>new</p>", None, None, &x)
        .await
        .unwrap();

    server.json("PUT", &put, 429, json!({}));
    retry(&client, "edited2").await.unwrap_err();
    let m = kept("edited2").unwrap();
    assert!(m.edit && m.can_retry && !m.retrying, "{m:?}");

    server.json("PUT", &put, 200, json!({}));
    retry(&client, "edited2").await.unwrap();
    assert_eq!(kept("edited2"), None);
    let b = last_put(&server);
    assert_eq!(b["channelIds"], json!([OTHER, OWN]));
    assert_eq!(b["messageId"], "2300");
    assert_eq!(b["message"]["content"], "<p>first <b>line</b></p>");
    assert_eq!(b["message"]["properties"]["subject"], "Plans");
    assert_eq!(
        b["message"]["properties"]["replyPermission"],
        "AuthorAndOwners"
    );
    assert_eq!(b["message"]["properties"]["importance"], "high");
    assert_eq!(b["message"]["postType"], "Standard");
}

/// The body of the last PUT the service got.
fn last_put(server: &MockServer) -> Value {
    let puts = server.requests();
    let put = puts.iter().rfind(|r| r.method == "PUT");
    put.expect("no PUT").json()
}

/// A retried edit saves a recorded clip and a banner as the post has them:
/// the clip once, however often it's retried (Codex on #1266).
#[tokio::test]
async fn a_retried_edit_keeps_a_clip_once() {
    let _shared = ALONE.read().await;
    let (server, client) = signed_in();
    let content = "<p>&nbsp;</p><video src=\"https://us-api.asm.skype.com/v1/objects/0-wus-d1-clip/views/video\" itemscope itemtype=\"http://schema.skype.com/AMSVideo\" data-duration=\"PT3S\">Video-Clip</video><p>words</p>";
    let cards =
        json!([{ "contentType": crate::api::messages::ANNOUNCEMENT_BANNER, "content": {} }]);
    own_post_as(&server, "2310", "clip1", |post| {
        post["content"] = content.into();
        post["amsreferences"] = json!(["0-wus-d1-clip"]);
        post["properties"]["cards"] = cards.to_string().into();
    });
    let failed = json!({ "failedChannelIds": { OTHER: 429 } });
    server.json("PUT", &format!("{CROSS}/clip1"), 200, failed);
    let x = EditExtras::default();
    edit_message_with(&client, OWN, "2310", "<p>words</p>", None, None, &x)
        .await
        .unwrap();
    assert_eq!(last_put(&server)["message"]["content"], content);
    for _ in 0..2 {
        retry(&client, "clip1").await.unwrap();
        let m = &last_put(&server)["message"];
        assert_eq!(m["content"], content);
        assert_eq!(m["amsreferences"], json!(["0-wus-d1-clip"]));
        assert_eq!(m["properties"]["cards"], cards.to_string());
        assert_eq!(m["postType"], "Announcement");
    }
}

/// A retried edit asks for the channel it added, which the service's list
/// doesn't have yet, and leaves out the one it took the post out of, which
/// the list still has (Codex on #1266).
#[tokio::test]
async fn a_retried_edit_is_for_the_channels_it_chose() {
    let _shared = ALONE.read().await;
    let (server, client) = signed_in();
    own_post(&server, "2320", "chosen1");
    let failed = json!({ "failedChannelIds": { OTHER: 500, THIRD: 500 } });
    let put = format!("{CROSS}/chosen1");
    server.json("PUT", &put, 200, failed);
    let x = EditExtras {
        cross_channels: Some(vec![THIRD.into()]),
        post: true,
        ..Default::default()
    };
    edit_message_with(&client, OWN, "2320", "<p>new</p>", None, None, &x)
        .await
        .unwrap();
    let m = kept("chosen1").unwrap();
    assert_eq!(m.channels, [OTHER, THIRD]);
    assert_eq!(m.taken_out, [OTHER]);
    // (Twice: the first one misses them again.)
    for left in [json!({ OTHER: 500, THIRD: 500 }), json!({})] {
        server.json("PUT", &put, 200, json!({ "failedChannelIds": left }));
        retry(&client, "chosen1").await.unwrap();
        assert_eq!(last_put(&server)["channelIds"], json!([THIRD, OWN]));
    }
    assert_eq!(kept("chosen1"), None);
}

/// It's still there after a restart, until Cancel, which asks the service
/// nothing; another account's sign-in takes it all, also an answer that
/// comes only then.
#[tokio::test]
async fn it_outlives_a_restart_and_goes_with_the_account() {
    let _alone = ALONE.write().await;
    let dir = std::env::temp_dir().join(format!("ost-cross-post-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("cross-posts.json");
    let start = || {
        *lock() = Store::default();
        open(Some(path.clone()));
    };
    let failed = answer("kept1", "2400", json!({ OTHER: 429 }));
    start();
    assert_eq!(all(), BTreeMap::new());
    answered(account(), "kept1", (OWN, "2400"), None, &failed);
    answered(account(), "kept2", (OWN, "2401"), None, &failed);
    answered(account(), "", (OWN, "2402"), None, &failed);
    lock().missed.get_mut("kept1").unwrap().retrying = true;
    let both = all();
    assert_eq!(both.len(), 2);
    dismiss("kept2");
    dismiss("unknown");
    start();
    let m = kept("kept1").unwrap();
    assert!(!m.retrying, "a retry ends with its run");
    assert_eq!(m.channels, both["kept1"].channels);
    assert_eq!(kept("kept2"), None);

    let before = account();
    clear();
    assert_eq!(all(), BTreeMap::new());
    assert!(!path.exists());
    answered(before, "kept1", (OWN, "2400"), None, &failed);
    assert_eq!(all(), BTreeMap::new(), "the account that left");
    start();
    assert_eq!(all(), BTreeMap::new());
    std::fs::write(&path, "not json").unwrap();
    start();
    assert_eq!(all(), BTreeMap::new());
    *lock() = Store::default();
    let _ = std::fs::remove_dir_all(&dir);
}
