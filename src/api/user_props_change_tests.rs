// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The writes that start from a fresh read of the user properties: the team
//! order and the recent reactions (TASK-0883), a setting changed in the JSON
//! object it is saved in (TASK-1371); and what is saved, in the answer kept.

use super::*;
use crate::api::emoticons::add_recent_reactions;
use crate::api::preferences::{
    set_property, update_call_accessibility_settings, update_personal_settings,
};
use crate::api::teams::{move_team, team_moved};
use crate::test_support::{MockServer, Reply};
use serde_json::{Value, json};

const PROPS: &str = "https://amer.ng.msg.teams.microsoft.com/v1/users/ME/properties";

/// The properties' requests so far: "GET", or "PUT <name>".
fn asked(server: &MockServer) -> Vec<String> {
    server
        .requests_to(PROPS)
        .iter()
        .map(|r| match r.query("name") {
            Some(name) => format!("{} {name}", r.method),
            None => r.method.clone(),
        })
        .collect()
}

/// The properties as a service keeps them: a PUT changes what the next GET
/// gives (404 as long as the account never saved one: null).
fn keep_properties(server: &MockServer, first: Value) -> Arc<Mutex<Value>> {
    let props = Arc::new(Mutex::new(first));
    let (read, written) = (props.clone(), props.clone());
    server.on("GET", PROPS, move |_| match read.lock().unwrap().clone() {
        Value::Null => Reply::json(404, json!({"message": "UserProperties not found"})),
        props => Reply::json(200, props),
    });
    server.on("PUT", PROPS, move |r| {
        for (k, v) in r.json().as_object().unwrap() {
            written.lock().unwrap()[k] = v.clone();
        }
        Reply::json(200, json!({}))
    });
    props
}

fn order(teams: &[&str]) -> Value {
    crate::api::teams::teams_order_body(&ids(teams))["teamsOrder"].clone()
}

fn ids(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

/// The team order now, by its places.
fn saved_order(props: &Mutex<Value>) -> Vec<String> {
    let list: Vec<Value> =
        serde_json::from_str(props.lock().unwrap()["teamsOrder"].as_str().unwrap()).unwrap();
    for (i, t) in list.iter().enumerate() {
        assert_eq!(t["order"], json!(i));
    }
    list.iter()
        .map(|t| t["teamId"].as_str().unwrap().to_string())
        .collect()
}

/// A change starts from the properties as they are now, not as the last read
/// kept them.
#[tokio::test]
async fn a_move_is_made_in_a_fresh_read_not_the_kept_one() {
    keep_in_this_test();
    let server = MockServer::start();
    let client = server.sign_in();
    let props = keep_properties(&server, json!({"teamsOrder": order(&["a", "b", "c"])}));
    // Kept by the app's own reads.
    user_properties(&client).await.unwrap();
    // Another device moves c to the front; here a moves to the end.
    props.lock().unwrap()["teamsOrder"] = order(&["c", "a", "b"]);
    let saved = move_team(&client, &ids(&["b", "c", "a"]), "a")
        .await
        .unwrap();
    assert_eq!(saved, ids(&["c", "a", "b"]), "after c, where it was put");
    assert_eq!(saved_order(&props), saved);
    assert_eq!(asked(&server), ["GET", "GET", "PUT teamsOrder"]);
    // And the next reader has it with no request.
    let kept = user_properties(&client).await.unwrap();
    assert_eq!(kept["teamsOrder"], order(&["c", "a", "b"]));
    assert_eq!(asked(&server).len(), 3);
}

/// A write chosen while a reader's request is on its way (its answer from
/// before another device's change) still starts from a read of its own.
#[tokio::test]
async fn a_read_on_its_way_isnt_the_fresh_one() {
    keep_in_this_test();
    let server = MockServer::start();
    let client = server.sign_in();
    let (entered_tx, entered) = std::sync::mpsc::channel::<()>();
    let (release, released) = std::sync::mpsc::channel::<()>();
    let (entered_tx, released) = (Mutex::new(entered_tx), Mutex::new(released));
    let reads = std::sync::atomic::AtomicUsize::new(0);
    server.on("GET", PROPS, move |_| {
        if reads.fetch_add(1, Ordering::SeqCst) == 0 {
            entered_tx.lock().unwrap().send(()).unwrap();
            released.lock().unwrap().recv().unwrap();
            return Reply::json(200, json!({"recentReactions": "[\"like\"]"}));
        }
        Reply::json(200, json!({"recentReactions": "[\"cool\",\"like\"]"}))
    });
    server.on("PUT", PROPS, |_| Reply::json(200, json!({})));
    let write = async {
        while entered.try_recv().is_err() {
            tokio::task::yield_now().await;
        }
        let (saved, ()) = tokio::join!(add_recent_reactions(&client, &["fire"]), async {
            release.send(()).unwrap();
        });
        saved.unwrap()
    };
    let (read, saved) = tokio::join!(user_properties(&client), write);
    assert_eq!(read.unwrap()["recentReactions"], json!("[\"like\"]"));
    assert_eq!(saved, ids(&["fire", "cool", "like"]));
    assert_eq!(asked(&server), ["GET", "GET", "PUT recentReactions"]);
}

/// A second change made while the first's write is still on its way starts
/// after it is answered: read before that, it would put the older list back.
#[tokio::test]
async fn a_change_waits_for_the_one_before_to_be_written() {
    let server = MockServer::start();
    let client = server.sign_in();
    let props = keep_properties(&server, json!({"recentReactions": "[\"like\"]"}));
    let (entered_tx, entered) = std::sync::mpsc::channel::<()>();
    let (release, released) = std::sync::mpsc::channel::<()>();
    let (entered_tx, released) = (Mutex::new(entered_tx), Mutex::new(released));
    let written = props.clone();
    server.on("PUT", PROPS, move |r| {
        let _ = entered_tx.lock().unwrap().send(());
        // (Taken in only when let go; the later writes at once.)
        let _ = released.lock().unwrap().recv();
        written.lock().unwrap()["recentReactions"] = r.json()["recentReactions"].clone();
        Reply::json(200, json!({}))
    });
    const OTHER: &str = "https://amer.ng.msg.teams.microsoft.com/v1/users/ME/other";
    server.json("GET", OTHER, 200, json!({}));
    let first = add_recent_reactions(&client, &["fire"]);
    let second = async {
        while entered.try_recv().is_err() {
            tokio::task::yield_now().await;
        }
        let mut second = std::pin::pin!(add_recent_reactions(&client, &["heart"]));
        // (Time enough for a read of its own: other requests come and go.)
        for _ in 0..5 {
            let other = std::pin::pin!(client.chat_get(OTHER));
            match futures::future::select(second.as_mut(), other).await {
                futures::future::Either::Left(_) => panic!("done before the first was written"),
                futures::future::Either::Right((other, _)) => assert!(other.is_ok()),
            }
        }
        assert_eq!(asked(&server), ["GET", "PUT recentReactions"]);
        drop(release);
        second.await
    };
    let (first, second) = tokio::join!(first, second);
    assert_eq!(first.unwrap(), ids(&["fire", "like"]));
    assert_eq!(second.unwrap(), ids(&["heart", "fire", "like"]));
}

/// The fresh read fails (refused, throttled, a server error): nothing is
/// written, though an older answer is kept, and the error says so.
#[tokio::test]
async fn a_failed_fresh_read_writes_nothing() {
    keep_in_this_test();
    for status in [403, 500, 429] {
        let server = MockServer::start();
        let client = server.sign_in();
        let props = json!({"teamsOrder": order(&["a", "b"]), "recentReactions": "[\"like\"]"});
        keep_properties(&server, props);
        user_properties(&client).await.unwrap();
        server.on("GET", PROPS, move |_| {
            Reply::json(status, json!({})).header("retry-after", "60")
        });
        let e = move_team(&client, &ids(&["b", "a"]), "b")
            .await
            .unwrap_err();
        let said = format!("{e:#}");
        assert!(said.contains("not written"), "{said}");
        assert!(said.contains(&format!("HTTP {status}")), "{said}");
        assert!(add_recent_reactions(&client, &["fire"]).await.is_err());
        assert!(
            asked(&server).iter().all(|r| r == "GET"),
            "{status}: {:?}",
            asked(&server)
        );
    }
}

/// A property of each of the three writers of settings saved whole.
const SETTINGS: [&str; 3] = [
    "userPersonalSettings",
    "callAccessibilitySettings",
    "keyboardShortcutsSettings",
];

/// Change a setting in the property `name`, by its own writer.
async fn change_setting(client: &TeamsClient, name: &str, patch: Value) -> Result<()> {
    match name {
        "userPersonalSettings" => update_personal_settings(client, &patch).await?,
        "callAccessibilitySettings" => {
            update_call_accessibility_settings(client, &patch).await?;
        }
        _ => {
            set_property(client, name, &patch).await?;
        }
    }
    Ok(())
}

/// The settings saved in the property `name`, those of `names`.
fn saved_settings(props: &Mutex<Value>, name: &str, names: [&str; 3]) -> [Value; 3] {
    let all: Value = serde_json::from_str(props.lock().unwrap()[name].as_str().unwrap()).unwrap();
    names.map(|n| all[n].clone())
}

/// Another device changes settings after the last read here kept them: they
/// stay as it left them when one beside them is changed here (written back
/// whole from the kept answer, they were lost).
#[tokio::test]
async fn a_setting_changed_here_leaves_another_devices_as_they_are() {
    keep_in_this_test();
    for name in SETTINGS {
        let server = MockServer::start();
        let client = server.sign_in();
        let props = keep_properties(&server, json!({name: r#"{"theirs":"old"}"#}));
        // Kept by the app's own reads.
        user_properties(&client).await.unwrap();
        props.lock().unwrap()[name] = json!(r#"{"theirs":"new","added":true}"#);
        change_setting(&client, name, json!({"mine": 1}))
            .await
            .unwrap();
        assert_eq!(
            saved_settings(&props, name, ["theirs", "added", "mine"]),
            [json!("new"), json!(true), json!(1)],
            "{name}"
        );
        assert_eq!(asked(&server), ["GET", "GET", &format!("PUT {name}")]);
    }
}

/// Two settings of one property changed at once, by its own writer and from
/// Settings (the header's call button and a switch there, say): both stay.
#[tokio::test]
async fn two_settings_changed_at_once_are_both_saved() {
    for name in SETTINGS {
        let server = MockServer::start();
        let client = server.sign_in();
        let props = keep_properties(&server, json!({name: r#"{"old":true}"#}));
        let written = props.clone();
        server.on("PUT", PROPS, move |r| {
            // (A read sent before this one is answered gives the older ones.)
            std::thread::sleep(std::time::Duration::from_millis(200));
            written.lock().unwrap()[name] = r.json()[name].clone();
            Reply::json(200, json!({}))
        });
        let (one, two) = (json!({"one": 1}), json!({"two": 2}));
        let (first, second) = tokio::join!(
            change_setting(&client, name, one),
            set_property(&client, name, &two)
        );
        first.unwrap();
        second.unwrap();
        assert_eq!(
            saved_settings(&props, name, ["old", "one", "two"]),
            [json!(true), json!(1), json!(2)],
            "{name}"
        );
    }
}

/// The fresh read fails: no setting is written from the answer kept before,
/// and the error says so.
#[tokio::test]
async fn a_setting_isnt_written_when_the_fresh_read_fails() {
    keep_in_this_test();
    for name in SETTINGS {
        for status in [403, 500, 429] {
            let server = MockServer::start();
            let client = server.sign_in();
            keep_properties(&server, json!({name: r#"{"theirs":"old"}"#}));
            user_properties(&client).await.unwrap();
            server.on("GET", PROPS, move |_| {
                Reply::json(status, json!({})).header("retry-after", "60")
            });
            let e = change_setting(&client, name, json!({"mine": 1}))
                .await
                .unwrap_err();
            let said = format!("{e:#}");
            assert!(said.contains("not written"), "{name}: {said}");
            assert!(said.contains(&format!("HTTP {status}")), "{name}: {said}");
            assert_eq!(asked(&server), ["GET", "GET"], "{name} {status}");
        }
    }
}

/// Twelve settings changed one after the other in Settings, the app's own
/// readers between them, in an account that has properties and in one that
/// never saved any: one read for all twelve (the service refuses them after
/// about ten in half an hour, as measured). Each is saved, and known here at once.
#[tokio::test]
async fn twelve_settings_changed_in_a_row_cost_one_read() {
    keep_in_this_test();
    for first in [json!({"favorites": "{}"}), Value::Null] {
        let server = MockServer::start();
        let client = server.sign_in();
        let props = keep_properties(&server, first);
        for i in 0..3 {
            for name in SETTINGS {
                let patch = json!({ format!("s{i}"): i });
                change_setting(&client, name, patch).await.unwrap();
                user_properties(&client).await.unwrap();
            }
            let (name, value) = [
                ("readReceiptsEnabled", "false"),
                ("messageDensity", "compact"),
                ("callViewMode", "minimized"),
            ][i];
            set_property(&client, name, &json!(value)).await.unwrap();
            let kept = user_properties(&client).await.unwrap();
            assert_eq!(kept[name], json!(value), "{name} as kept here");
            assert_eq!(known(&client, name).as_deref(), Some(value));
            assert_eq!(props.lock().unwrap()[name], json!(value), "{name}");
        }
        for name in SETTINGS {
            let saved = saved_settings(&props, name, ["s0", "s1", "s2"]);
            assert_eq!(saved, [json!(0), json!(1), json!(2)], "{name}");
        }
        let asked = asked(&server);
        assert_eq!(asked.iter().filter(|r| *r == "GET").count(), 1);
        assert_eq!(asked.len(), 13, "{asked:?}");
    }
}

/// A change later than the ten seconds the one before shares its read for
/// starts from a read of its own, whatever the readers still use.
#[tokio::test]
async fn a_change_ten_seconds_later_reads_again() {
    keep_in_this_test();
    let server = MockServer::start();
    let client = server.sign_in();
    let props = keep_properties(&server, json!({}));
    add_recent_reactions(&client, &["fire"]).await.unwrap();
    props.lock().unwrap()["recentReactions"] = json!("[\"cool\",\"fire\"]");
    let ago = Instant::now().checked_sub(SHARED_FOR).unwrap();
    slot(&client).kept.lock().await.as_mut().unwrap().at = ago;
    user_properties(&client).await.unwrap();
    assert_eq!(asked(&server).len(), 2, "still kept for the readers");
    let saved = add_recent_reactions(&client, &["heart"]).await.unwrap();
    assert_eq!(saved, ids(&["heart", "cool", "fire"]));
    assert_eq!(asked(&server).len(), 4);
}

/// A write whose answer was an error may have been saved all the same: the
/// next change starts from a read of its own.
#[tokio::test]
async fn a_change_after_a_failed_write_reads_again() {
    keep_in_this_test();
    let server = MockServer::start();
    let client = server.sign_in();
    let props = keep_properties(&server, json!({"recentReactions": "[\"like\"]"}));
    let written = props.clone();
    server.on("PUT", PROPS, move |r| {
        let saved = r.json()["recentReactions"].clone();
        let status = if saved == json!("[\"fire\",\"like\"]") {
            500
        } else {
            200
        };
        written.lock().unwrap()["recentReactions"] = saved;
        Reply::json(status, json!({}))
    });
    assert!(add_recent_reactions(&client, &["fire"]).await.is_err());
    let saved = add_recent_reactions(&client, &["heart"]).await.unwrap();
    assert_eq!(saved, ids(&["heart", "fire", "like"]));
    assert_eq!(asked(&server).iter().filter(|r| *r == "GET").count(), 2);
}

/// One property saved twice at the same time: which came last only the
/// service knows, so neither goes into the kept answer.
#[tokio::test]
async fn writes_that_cross_are_read_again() {
    keep_in_this_test();
    let server = MockServer::start();
    let client = server.sign_in();
    let props = keep_properties(&server, json!({"messageDensity": "old"}));
    user_properties(&client).await.unwrap();
    let written = props.clone();
    server.on("PUT", PROPS, move |r| {
        std::thread::sleep(std::time::Duration::from_millis(200));
        written.lock().unwrap()["messageDensity"] = r.json()["messageDensity"].clone();
        Reply::json(200, json!({}))
    });
    let (compact, comfy) = (json!("compact"), json!("comfy"));
    let (one, two) = tokio::join!(
        set_property(&client, "messageDensity", &compact),
        set_property(&client, "messageDensity", &comfy)
    );
    assert!(one.is_ok() && two.is_ok());
    let now = user_properties(&client).await.unwrap();
    assert_eq!(asked(&server).iter().filter(|r| *r == "GET").count(), 2);
    let saved = props.lock().unwrap()["messageDensity"].clone();
    assert_eq!(now["messageDensity"], saved);
}

/// The chat list's Retry: the next reader asks again within the minute, and
/// what was known of a property stays known till its answer.
#[tokio::test]
async fn a_retry_reads_the_properties_again() {
    keep_in_this_test();
    let server = MockServer::start();
    let client = server.sign_in();
    let props = keep_properties(&server, json!({"readReceiptsEnabled": "false"}));
    let receipts = || known(&client, "readReceiptsEnabled");
    user_properties(&client).await.unwrap();
    props.lock().unwrap()["readReceiptsEnabled"] = json!("true");
    user_properties(&client).await.unwrap();
    assert_eq!(asked(&server).len(), 1, "kept for the minute");
    read_again();
    assert_eq!(receipts().as_deref(), Some("false"));
    user_properties(&client).await.unwrap();
    assert_eq!(asked(&server).len(), 2, "asked again");
    assert_eq!(receipts().as_deref(), Some("true"));
}

/// An account that never saved a property (404): its first order is the one
/// shown, its first recent reaction goes before Teams' own list, and its
/// first settings are saved.
#[tokio::test]
async fn an_account_with_no_properties_saves_its_first() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.json(
        "GET",
        PROPS,
        404,
        json!({"message": "UserProperties not found"}),
    );
    server.on("PUT", PROPS, |_| Reply::json(200, json!({})));
    let saved = move_team(&client, &ids(&["b", "a", "c"]), "b")
        .await
        .unwrap();
    assert_eq!(saved, ids(&["b", "a", "c"]));
    let recent = add_recent_reactions(&client, &["fire"]).await.unwrap();
    assert_eq!(recent[0], "fire");
    assert!(recent.len() > 1);
    assert!(
        move_team(&client, &ids(&["a"]), "gone").await.is_err(),
        "a team not in the list moves nowhere"
    );
    assert_eq!(asked(&server).len(), 4);
    for name in SETTINGS {
        let saved = change_setting(&client, name, json!({"mine": 1})).await;
        assert!(saved.is_ok(), "{name}: {saved:?}");
    }
    assert_eq!(asked(&server).len(), 10);
}

/// The sign-in ends while the fresh read is on its way (a sign-out, another
/// account): nothing is written with it, and nothing is asked after.
#[tokio::test]
async fn a_sign_in_that_ended_writes_nothing() {
    let server = MockServer::start();
    let client = server.sign_in();
    let (entered_tx, entered) = std::sync::mpsc::channel::<()>();
    let (release, released) = std::sync::mpsc::channel::<()>();
    let (entered_tx, released) = (Mutex::new(entered_tx), Mutex::new(released));
    server.on("GET", PROPS, move |_| {
        entered_tx.lock().unwrap().send(()).unwrap();
        released.lock().unwrap().recv().unwrap();
        Reply::json(200, json!({"teamsOrder": order(&["a", "b"])}))
    });
    server.on("PUT", PROPS, |_| Reply::json(200, json!({})));
    let switch = async {
        while entered.try_recv().is_err() {
            tokio::task::yield_now().await;
        }
        crate::auth::oauth::sign_out_on_this_thread();
        release.send(()).unwrap();
    };
    let shown = ids(&["b", "a"]);
    let (saved, ()) = tokio::join!(move_team(&client, &shown, "b"), switch);
    assert!(saved.is_err());
    assert_eq!(asked(&server), ["GET"]);
    assert!(add_recent_reactions(&client, &["fire"]).await.is_err());
    assert_eq!(asked(&server), ["GET"], "not even read any more");
}

#[test]
fn a_move_is_made_in_the_order_the_service_has() {
    let moved =
        |order: &[&str], shown: &[&str], team: &str| team_moved(&ids(order), &ids(shown), team);
    // As shown, when nothing else changed.
    assert_eq!(
        moved(&["a", "b", "c"], &["b", "a", "c"], "b"),
        ["b", "a", "c"]
    );
    assert_eq!(
        moved(&["a", "b", "c"], &["b", "c", "a"], "a"),
        ["b", "c", "a"]
    );
    // First stays first, whatever another device put there meanwhile.
    assert_eq!(
        moved(&["c", "a", "b"], &["b", "a", "c"], "b"),
        ["b", "c", "a"]
    );
    // A team this list doesn't show stays where it is.
    assert_eq!(
        moved(&["a", "other", "b", "c"], &["a", "c", "b"], "c"),
        ["a", "c", "other", "b"]
    );
    // Teams without a place yet come after, as shown.
    assert_eq!(
        moved(&["b"], &["b", "d", "a", "c"], "d"),
        ["b", "d", "a", "c"]
    );
    assert_eq!(moved(&[], &["b", "a"], "b"), ["b", "a"]);
}
