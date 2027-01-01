// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The feed's newest page, read once for everyone asking at start
//! (TASK-0893), and again once something changed it.

use super::*;
use crate::test_support::{MockServer, Reply};
use serde_json::json;

const FEED: &str =
    "https://amer.ng.msg.teams.microsoft.com/v1/users/ME/conversations/48:notifications/messages";

fn url() -> String {
    format!("{FEED}?pageSize=200&view=msnp24Equivalent")
}

fn reads(server: &MockServer) -> usize {
    let sent = server.requests_to(FEED);
    sent.iter().filter(|r| r.method == "GET").count()
}

#[tokio::test]
async fn the_starts_readers_share_the_feeds_page() {
    super::super::user_props::keep_in_this_test();
    let server = MockServer::start();
    let client = server.sign_in();
    server.json("GET", FEED, 200, json!({"messages": []}));
    // Activity and Settings at once, then Settings again a little later.
    let page = url();
    let (items, text) = tokio::join!(
        feed_page(&client, 200, None),
        feed_read::newest(&client, &page)
    );
    assert!(items.unwrap().0.is_empty());
    assert!(text.unwrap().contains("messages"));
    feed_read::newest(&client, &page).await.unwrap();
    assert_eq!(reads(&server), 1);
    // An item marked read here changes the feed: read again.
    let item = format!("{}/1/properties?name=isread", FEED);
    server.json("PUT", &item, 200, json!({}));
    client
        .chat_request(reqwest::Method::PUT, &item, &json!({"isread": "true"}))
        .await
        .unwrap();
    feed_page(&client, 200, None).await.unwrap();
    assert_eq!(reads(&server), 2);
}

/// A feed gone stale while pushes were lost shows in the chat list, whose
/// row for it names an item the last read didn't bring (TASK-1465). An item
/// OST doesn't show was brought all the same.
#[tokio::test]
async fn the_chat_lists_row_tells_a_feed_gone_stale() {
    let server = MockServer::start();
    let client = server.sign_in();
    let listed = |id: &str| {
        let chat = json!({"id": "19:c@thread.v2", "lastMessage": {"id": "9"}});
        [
            chat,
            json!({"id": "48:notifications", "lastMessage": {"id": id}}),
        ]
    };
    feed_read::note_listed(&client, &listed("2"));
    assert!(!feed_read::behind(&client), "the first read is on its way");
    let page = json!({"messages": [{"id": "2"}, {"id": "1"}]});
    server.json("GET", FEED, 200, page);
    let (items, _) = feed_page(&client, 200, None).await.unwrap();
    assert!(items.is_empty());
    assert_eq!(feed_read::brought(&client), ["2", "1"]);
    assert!(!feed_read::behind(&client));
    feed_read::note_listed(&client, &listed("3"));
    assert!(feed_read::behind(&client));
    // (A list without a row for it says nothing new.)
    feed_read::note_listed(&client, &[]);
    assert!(feed_read::behind(&client));
    feed_read::forget();
    assert!(!feed_read::behind(&client), "an ended sign-in's");
}

/// A push that names the feed while a read is on its way: that read may be
/// older than it, so the next one asks.
#[tokio::test]
async fn a_push_during_a_read_makes_the_next_one_ask() {
    super::super::user_props::keep_in_this_test();
    let server = MockServer::start();
    let client = server.sign_in();
    let (entered_tx, entered) = std::sync::mpsc::channel::<()>();
    let (release, released) = std::sync::mpsc::channel::<()>();
    let entered_tx = std::sync::Mutex::new(entered_tx);
    let released = std::sync::Mutex::new(released);
    server.on("GET", FEED, move |_| {
        let _ = entered_tx.lock().unwrap().send(());
        released.lock().unwrap().recv().unwrap();
        Reply::json(200, json!({"messages": []}))
    });
    let page = url();
    let mut first = std::pin::pin!(feed_read::newest(&client, &page));
    // (Asked and not answered yet: the push comes between.)
    while entered.try_recv().is_err() {
        assert!(futures::poll!(&mut first).is_pending());
        tokio::task::yield_now().await;
    }
    feed_read::changed();
    release.send(()).unwrap();
    release.send(()).unwrap();
    first.await.unwrap();
    feed_page(&client, 200, None).await.unwrap();
    assert_eq!(reads(&server), 2);
}

/// A sign-out while a read is on its way: its page isn't kept.
#[tokio::test]
async fn a_read_that_a_sign_out_overtakes_keeps_nothing() {
    super::super::user_props::keep_in_this_test();
    let server = MockServer::start();
    let client = server.sign_in();
    server.on("GET", FEED, |_| {
        std::thread::sleep(std::time::Duration::from_millis(20));
        Reply::json(200, json!({"messages": []}))
    });
    let page = url();
    let mut read = std::pin::pin!(feed_read::newest(&client, &page));
    assert!(futures::poll!(&mut read).is_pending());
    assert_eq!(feed_read::held(), 1);
    feed_read::forget();
    assert!(read.await.unwrap().contains("messages"));
    assert_eq!(feed_read::held(), 0);
}

/// A reader that was waiting for something else while the account signed
/// out asks only after it: it gets its page and leaves nothing behind.
#[tokio::test]
async fn a_read_begun_after_the_sign_out_keeps_nothing() {
    super::super::user_props::keep_in_this_test();
    let server = MockServer::start();
    server.json("GET", FEED, 200, json!({"messages": []}));
    let client = server.sign_in();
    crate::auth::oauth::sign_out_on_this_thread();
    crate::auth::oauth::forget_account_caches();
    let page = feed_read::newest(&client, &url()).await.unwrap();
    assert!(page.contains("messages"));
    assert_eq!(feed_read::held(), 0, "the ended sign-in's page");
    // The next sign-in's is kept.
    let again = server.sign_in();
    feed_read::newest(&again, &url()).await.unwrap();
    assert_eq!(feed_read::held(), 1);
}

#[tokio::test]
async fn no_feed_yet_is_kept_and_a_failure_isnt() {
    super::super::user_props::keep_in_this_test();
    let server = MockServer::start();
    let client = server.sign_in();
    server.sequence(
        "GET",
        FEED,
        vec![
            Reply::json(503, json!({})),
            Reply::json(404, json!({})),
            Reply::json(200, json!({"messages": []})),
        ],
    );
    for _ in 0..3 {
        assert!(feed_page(&client, 200, None).await.is_err());
    }
    assert_eq!(reads(&server), 2);
    // Something happened: it exists.
    feed_read::changed();
    assert!(feed_page(&client, 200, None).await.is_ok());
    assert_eq!(reads(&server), 3);
}

/// What one sign-in read isn't the next one's, though the account is the
/// same.
#[tokio::test]
async fn another_sign_in_reads_its_own() {
    super::super::user_props::keep_in_this_test();
    let server = MockServer::start();
    server.json("GET", FEED, 200, json!({"messages": []}));
    let client = server.sign_in();
    feed_page(&client, 200, None).await.unwrap();
    crate::auth::oauth::sign_out_on_this_thread();
    let again = server.sign_in();
    feed_page(&again, 200, None).await.unwrap();
    assert_eq!(reads(&server), 2);
}
