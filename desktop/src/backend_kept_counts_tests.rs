// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The Quick views' counts kept for the next start (TASK-0909): whose they
//! are, what an earlier build's file gives, and what a read changes.

use super::*;
use teams_cli::test_support::MockServer;

const A: &str = "8:orgid:33333333-3333-3333-3333-00000000000a";
const B: &str = "8:orgid:33333333-3333-3333-3333-00000000000b";
const SAVED_URL: &str =
    "https://amer.ng.msg.teams.microsoft.com/v1/users/ME/conversations/48:saved/messages";

fn counts() -> Counts {
    Counts {
        saved: Some(3),
        saved_row: Some(StreamRow {
            id: SAVED.into(),
            version: "7".into(),
        }),
        followed: Some(2),
        followed_unread: Some(1),
        mentions_unread: Some(4),
        reminders_due: Some(1),
    }
}

/// `me`'s file with these counts.
fn file(me: &str, quick: Value) -> Value {
    let mut b = body(me, &json!([{ "id": "19:a@thread.v2" }]), None);
    b["quick"] = quick;
    b
}

fn place(channel: Option<&str>, unread: bool) -> Place {
    Place {
        channel: channel.map(str::to_string),
        unread,
    }
}

#[test]
fn a_start_keeps_the_counts_of_its_file_until_they_are_read() {
    let mut k = Kept::new();
    let b = file(A, json!(counts()));
    assert_eq!(counts_of(&b), Some(counts()));
    k.start_from(1, &b).expect("a kept start");
    let q = k.quick_of(&A.to_ascii_uppercase()).expect("A's");
    assert_eq!(q.counts_now(""), counts(), "written again as they were");
    // One read: the others stay.
    k.keep_quick(1, A, true, 100, |q| q.counts.reminders_due = Some(0));
    let after = Counts {
        reminders_due: Some(0),
        ..counts()
    };
    assert_eq!(k.quick_of(A).unwrap().counts_now(""), after);
    // A load later in the run doesn't bring the file's back.
    k.start_from(2, &b).expect("a kept start");
    assert_eq!(k.counts_to_show(A), Some(after));
}

#[test]
fn an_earlier_builds_file_has_no_counts() {
    let old = body(A, &json!([{ "id": "19:a@thread.v2" }]), None);
    for b in [old, file(A, json!(null)), file(A, json!({ "saved": -1 }))] {
        let mut k = Kept::new();
        assert!(k.start_from(1, &b).is_some(), "its list still shows");
        assert_eq!(k.counts_to_show(A), None, "no count is shown");
        assert!(k.saved_of(A).is_none(), "so 48:saved is read");
    }
    // Some counts, but no row for the saved ones: read too.
    let mut k = Kept::new();
    k.start_from(1, &file(A, json!({ "saved": 3 }))).unwrap();
    let (n, of) = k.saved_of(A).expect("a count to show");
    assert_eq!((n, of.row()), (3, None));
}

#[test]
fn the_counts_are_their_accounts_alone() {
    let mut k = Kept::new();
    k.start_from(1, &file(A, json!(counts()))).unwrap();
    assert!(k.quick_of(B).is_none(), "A's aren't written into B's file");
    assert!(k.saved_of(B).is_none(), "nor do they keep B from reading");
    // B signed in: its first count starts from none of A's.
    k.keep_quick(2, B, true, 100, |q| q.counts.saved = Some(9));
    let b_alone = Counts {
        saved: Some(9),
        ..Counts::default()
    };
    assert_eq!(k.quick_of(B).unwrap().counts_now(""), b_alone);
    // A's read, answered after its sign-in ended, changes nothing.
    let wait = k.keep_quick(1, A, false, 101, |q| q.counts.saved = Some(3));
    assert_eq!(wait, None);
    assert_eq!(k.quick_of(B).unwrap().counts_now(""), b_alone);
    // A start of A's drops B's.
    k.start_from(3, &file(A, json!(counts()))).unwrap();
    assert!(k.quick_of(B).is_none());
    // A sign-out: nothing is left, nor does a late read bring any back.
    k.forget();
    k.keep_quick(3, A, false, 102, |q| q.counts.saved = Some(3));
    assert!(k.quick_of(A).is_none());
}

#[test]
fn a_followed_thread_counts_where_the_list_counts_it() {
    let places = [
        place(None, true),
        place(Some("19:known@thread.tacv2"), false),
        place(Some("19:gone@thread.tacv2"), true),
    ];
    let teams = json!([{ "id": "t", "channels": [{ "id": "19:known@thread.tacv2" }] }]);
    assert_eq!(counted(&places, &teams.to_string()), Some((2, 1)));
    // No team at all: as ChatList's countFollowed, each counts.
    assert_eq!(counted(&places, "[]"), Some((3, 2)));
    // The teams not read yet: it can't be told, but without a channel.
    assert_eq!(counted(&places, ""), None);
    assert_eq!(counted(&places[..1], ""), Some((1, 1)));

    let mut k = Kept::new();
    k.start_from(1, &file(A, json!(counts()))).unwrap();
    k.keep_quick(1, A, true, 100, |q| {
        q.followed = Some(places.to_vec());
        q.mentions = Some(places.to_vec());
    });
    let q = k.quick_of(A).unwrap();
    assert_eq!(q.counts_now(""), counts(), "until the teams are read");
    let c = q.counts_now(&teams.to_string());
    assert_eq!((c.followed, c.followed_unread), (Some(2), Some(1)));
    assert_eq!(c.mentions_unread, Some(1));
}

#[tokio::test]
async fn a_failed_read_keeps_the_count_and_an_answer_replaces_it() {
    static K: Mutex<Kept> = Mutex::new(Kept::new());
    let server = MockServer::start();
    let client = server.sign_in();
    let me = client.self_mri().unwrap();
    lock(&K).start_from(1, &file(&me, json!(counts()))).unwrap();
    // (No list read in this sign-in: asked for the count alone, it reads.)
    server.json("GET", SAVED_URL, 500, json!({}));
    assert!(
        saved_answer_in(&K, &client, UNLESS_UNCHANGED)
            .await
            .is_err()
    );
    assert_eq!(server.requests_to(SAVED_URL).len(), 1);
    assert_eq!(lock(&K).saved_of(&me).unwrap().0, 3, "the kept count stays");
    // Nothing saved ever: 404 is a count of none, with no row to go by.
    server.json("GET", SAVED_URL, 404, json!({}));
    let v = saved_answer_in(&K, &client, UNLESS_UNCHANGED).await;
    assert_eq!(answer_name("quick-saved", &v), "quick-saved");
    assert_eq!(v.unwrap(), json!([]));
    let (n, of) = lock(&K).saved_of(&me).unwrap();
    assert_eq!((n, of.row()), (0, None));
}

/// A kept count's answer isn't "quick-saved", whose data the Saved view
/// takes for its items.
#[test]
fn a_kept_count_is_answered_under_its_own_name() {
    let name = |op, v| answer_name(op, &Ok(v)).to_string();
    assert_eq!(name("quick-saved", json!({ "saved": 3 })), KEPT_COUNTS);
    assert_eq!(name("quick-saved", json!([])), "quick-saved");
    assert_eq!(name("team-join", json!({})), "team-join");
    let failed = Err(anyhow::anyhow!("HTTP 429"));
    assert_eq!(answer_name("quick-saved", &failed), "quick-saved");
}
