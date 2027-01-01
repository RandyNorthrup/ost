// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Pushes delivered again (delivered.rs, TASK-1135): a chat message's push
//! delivered twice announces once, the bounds let an old one through.

use super::*;
use serde_json::json;

const ME: &str = "8:orgid:me";

/// One chat push holding `id` (its `version`), as the chat service sends it.
fn push(chat: &str, id: &str, version: &str) -> String {
    json!({ "eventMessages": [{
        "resourceType": "NewMessage",
        "resourceLink": format!("https://x/v1/users/ME/conversations/{chat}/messages/{id}"),
        "resource": {
            "id": id, "version": version, "messagetype": "RichText/Html",
            "content": "<p>hi</p>", "imdisplayname": "Ann",
            "from": "https://x/v1/users/ME/contacts/8:orgid:ann",
            "conversationLink": format!("https://x/v1/users/ME/conversations/{chat}"),
        }
    }]})
    .to_string()
}

/// What the push loop (backend_qobject.rs) does with one delivery: each
/// message's bubble and notification (the desktop notification, or the
/// in-app card with its sound) when it's announced.
#[derive(Default)]
struct Shown {
    bubbles: usize,
    notifications: usize,
}

fn deliver(
    json: &str,
    recovered: bool,
    seen: &mut Delivered,
    now: Instant,
    shown: &mut Shown,
) -> usize {
    let msgs = teams_cli::event_hub::message_events(json);
    let n = msgs.len();
    for (_, announce) in announce(msgs, recovered, ME, seen, now) {
        if announce {
            shown.bubbles += 1;
            shown.notifications += 1;
        }
    }
    n
}

/// AC #2: the desktop notification (no in-app banners): the same push
/// twice notifies once.
#[test]
fn a_message_delivered_twice_notifies_once() {
    let (mut seen, mut shown, t) = (Delivered::default(), Shown::default(), Instant::now());
    let p = push("19:a@thread.v2", "1001", "1001");
    assert_eq!(deliver(&p, false, &mut seen, t, &mut shown), 1);
    assert_eq!(
        deliver(&p, false, &mut seen, t, &mut shown),
        1,
        "delivered again"
    );
    assert_eq!(shown.notifications, 1);
}

/// AC #2: the in-app card (and the sound its add plays): one, also when
/// the second delivery comes after the first card has gone (5 s by
/// default).
#[test]
fn a_message_delivered_again_after_its_card_has_gone_shows_no_second_card() {
    let (mut seen, mut shown, t) = (Delivered::default(), Shown::default(), Instant::now());
    let p = push("19:a@thread.v2", "1002", "1002");
    deliver(&p, false, &mut seen, t, &mut shown);
    deliver(&p, false, &mut seen, t + Duration::from_secs(6), &mut shown);
    assert_eq!(shown.notifications, 1, "one card, one sound");
}

/// AC #3: during a call, the in-call chat bubble: one.
#[test]
fn a_message_delivered_twice_in_a_call_bubbles_once() {
    let (mut seen, mut shown, t) = (Delivered::default(), Shown::default(), Instant::now());
    let p = push("19:a@thread.v2", "1003", "1003");
    deliver(&p, false, &mut seen, t, &mut shown);
    deliver(&p, false, &mut seen, t + Duration::from_secs(1), &mut shown);
    assert_eq!(shown.bubbles, 1);
}

/// Never swallowing a real one: another message, the same message's new
/// version, the same ids in another account, all announced.
#[test]
fn another_message_or_version_or_account_is_announced() {
    let (mut seen, mut shown, t) = (Delivered::default(), Shown::default(), Instant::now());
    deliver(
        &push("19:a@thread.v2", "1004", "1004"),
        false,
        &mut seen,
        t,
        &mut shown,
    );
    deliver(
        &push("19:a@thread.v2", "1005", "1005"),
        false,
        &mut seen,
        t,
        &mut shown,
    );
    deliver(
        &push("19:a@thread.v2", "1004", "1010"),
        false,
        &mut seen,
        t,
        &mut shown,
    );
    deliver(
        &push("19:b@thread.v2", "1004", "1004"),
        false,
        &mut seen,
        t,
        &mut shown,
    );
    assert_eq!(shown.notifications, 4);
    let m = teams_cli::event_hub::message_events(&push("19:a@thread.v2", "1004", "1004"));
    let other = announce(m, false, "8:orgid:other", &mut seen, t);
    assert!(other[0].1, "another account's");
    // An edit never reaches here (the push's skypeeditedid): as before.
    let mut edit: serde_json::Value =
        serde_json::from_str(&push("19:a@thread.v2", "1004", "1011")).unwrap();
    edit["eventMessages"][0]["resource"]["skypeeditedid"] = json!("1004");
    assert!(teams_cli::event_hub::message_events(&edit.to_string()).is_empty());
}

/// TASK-0707's messages read back after a message loss announce nothing,
/// whichever comes first: a push announced, then read back (nothing more);
/// read back, then its late push (announced once: nothing was before).
#[test]
fn a_recovered_message_and_its_push_announce_once_in_either_order() {
    let (mut seen, t) = (Delivered::default(), Instant::now());
    let mut shown = Shown::default();
    let p = push("19:a@thread.v2", "1006", "1006");
    deliver(&p, false, &mut seen, t, &mut shown);
    deliver(&p, true, &mut seen, t, &mut shown);
    assert_eq!(shown.notifications, 1, "pushed, then read back");
    let mut shown = Shown::default();
    let q = push("19:a@thread.v2", "1007", "1007");
    deliver(&q, true, &mut seen, t, &mut shown);
    assert_eq!(
        shown.notifications, 0,
        "read back: history, nothing announced"
    );
    deliver(&q, false, &mut seen, t, &mut shown);
    deliver(&q, false, &mut seen, t, &mut shown);
    assert_eq!(shown.notifications, 1, "read back, then pushed (twice)");
}

/// No account yet, or no message id: always announced, never remembered
/// (a delivery that couldn't be told apart lets its redelivery through).
#[test]
fn without_an_account_or_an_id_it_goes_through() {
    let (mut seen, t) = (Delivered::default(), Instant::now());
    let m = teams_cli::event_hub::message_events(&push("19:a@thread.v2", "1008", "1008"));
    for _ in 0..2 {
        assert!(announce(m.clone(), false, "", &mut seen, t)[0].1);
    }
    let mut no_id = m[0].clone();
    no_id.message_id.clear();
    assert_eq!(message_key(ME, &no_id), None);
    assert_eq!(call_key(ME, None, "{}"), None);
    assert_eq!(call_key(ME, Some(""), "{}"), None);
    assert_eq!(call_key("", Some("c1"), "{}"), None);
}

/// The bounds: the 1001st key lets the oldest go, and that one, asked
/// again, goes through (it rings, it notifies) instead of being blocked.
#[test]
fn past_a_thousand_keys_the_oldest_goes_through_again() {
    let (mut seen, t) = (Delivered::default(), Instant::now());
    for i in 0..MAX_KEYS {
        assert!(seen.first(&format!("k{i}"), t));
    }
    assert!(!seen.first("k0", t), "still remembered at the limit");
    assert!(seen.first("k-new", t), "the 1001st: k0, the oldest, goes");
    assert!(seen.first("k0", t), "evicted: goes through");
    assert!(!seen.first("k-new", t));
    assert!(!seen.first("k999", t));
}

/// The bounds: thirty minutes on, the same key goes through again.
#[test]
fn after_thirty_minutes_the_same_key_goes_through_again() {
    let (mut seen, t) = (Delivered::default(), Instant::now());
    assert!(seen.first("k", t));
    assert!(!seen.first("k", t + MAX_AGE - Duration::from_secs(1)));
    assert!(seen.first("k", t + MAX_AGE + Duration::from_secs(1)));
}

/// An invitation's key: the same body wrapped another way (its keys in
/// another order) and with another ecsEtag or potentialCallNotificationSent
/// is the same key; any other change (a forward, another fork) isn't.
#[test]
fn an_invitation_redelivered_is_the_same_key_and_a_changed_one_isnt() {
    let a = r#"{"callNotification":{"from":{"id":"8:orgid:ann"},"links":{"attach":"https://x/a"}},"debugContent":{"callId":"c1","ecsEtag":"\"e1\"","potentialCallNotificationSent":false,"callStartTime":"2026-12-20T16:44:47Z"}}"#;
    let b = r#"{"debugContent":{"potentialCallNotificationSent":true,"callStartTime":"2026-12-20T16:44:47Z","ecsEtag":"\"e2\"","callId":"c1"},"callNotification":{"links":{"attach":"https://x/a"},"from":{"id":"8:orgid:ann"}}}"#;
    let forwarded = a.replace("8:orgid:ann", "8:orgid:bob");
    assert_eq!(call_key(ME, Some("c1"), a), call_key(ME, Some("c1"), b));
    assert_ne!(
        call_key(ME, Some("c1"), a),
        call_key(ME, Some("c1"), &forwarded)
    );
    assert_ne!(
        call_key(ME, Some("c1"), a),
        call_key("8:orgid:other", Some("c1"), a)
    );
}

/// An @mention of you gets one banner, whether its message or its Activity
/// item comes first (TASK-1465); an urgent message's repeats still come, and
/// another message, or the same id elsewhere, is another mention.
#[test]
fn one_mention_gets_one_banner() {
    use MentionBy::{Item, Message};
    let at = Instant::now();
    for (first, second) in [(Message, Item), (Item, Message)] {
        let mut seen = Delivered::default();
        assert!(seen.mention_from(first, "19:C@thread.skype", "1", at));
        assert!(!seen.mention_from(second, "19:c@thread.skype", "1", at));
        assert!(seen.mention_from(first, "19:c@thread.skype", "1", at));
        assert!(seen.mention_from(second, "19:c@thread.skype", "2", at));
        assert!(seen.mention_from(second, "19:d@thread.skype", "1", at));
    }
}

/// A channel's message makes no banner of its own: the first thing
/// maybe_notify asks is whether it's one (TASK-1465).
#[test]
fn a_channels_message_makes_no_banner() {
    let src = include_str!("backend_chat.rs");
    let at = src
        .find("pub(super) fn maybe_notify(")
        .expect("maybe_notify");
    let body = &src[at..];
    let body = &body[..body.find("\n    }\n").expect("its end")];
    let channel = body
        .find("if self.is_channel_conversation(&m.conversation_id) {\n            return;")
        .expect("a channel's goes no further");
    let urgent = body.find("schedule_urgent_repeats(").expect("the repeats");
    assert!(channel < urgent);
}

/// The banners of every window of an account come from one place, and a
/// sign-out takes what the last account's mentions left with it: another
/// account's banner is never held back for it (TASK-1465).
#[test]
fn banners_are_shown_once_and_for_their_own_account() {
    let qml = concat!(env!("CARGO_MANIFEST_DIR"), "/qml");
    let mut shown_by = Vec::new();
    for entry in std::fs::read_dir(qml).expect("qml") {
        let path = entry.expect("its entry").path();
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        // (The harness's own looks at the banners aren't in the app's way.)
        if name.ends_with(".qml") && !name.starts_with("HarnessMode_") {
            let text = std::fs::read_to_string(&path).expect("its text");
            let times = text.matches("function onBannerRequested(").count();
            shown_by.extend(std::iter::repeat_n(name.to_string(), times));
        }
    }
    assert_eq!(shown_by, ["Main.qml"]);
    let src = include_str!("backend_chat.rs");
    let forgets = &src[src.find("fn forget_activity(").expect("forget_activity")..];
    let forgets = &forgets[..forgets.find("\n    }\n").expect("its end")];
    for field in ["activity_seen", "activity_awaited", "mention_banners"] {
        assert!(forgets.contains(&format!("r.{field} = ")), "{field}");
    }
}

/// The urgent message's repeats (schedule_urgent_repeats) notify again on
/// purpose through maybe_notify: the delivery check is at the push loop,
/// never inside maybe_notify.
#[test]
fn the_urgent_repeats_are_not_asked() {
    let src = include_str!("backend_chat.rs");
    let at = src
        .find("pub(super) fn maybe_notify(")
        .expect("maybe_notify");
    let body = &src[at..at + src[at..].find("\n    }\n").expect("its end")];
    assert!(!body.contains("delivered::"), "maybe_notify asks nothing");
    let lp = include_str!("backend_qobject.rs");
    assert!(
        lp.contains("super::delivered::announce("),
        "the push loop asks"
    );
}
