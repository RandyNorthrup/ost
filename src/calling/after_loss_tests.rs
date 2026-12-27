// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! What of a meeting's state counts after lost updates (after_loss.rs).

use super::*;
use serde_json::json;

const ME: &str = "8:orgid:me";

fn roster(role: &str) -> Vec<super::super::roster::Participant> {
    let update = json!({ "callAgentPath": "conversation/rosterUpdate/", "body": { "participants": {
        ME: { "state": "active", "meetingRole": role, "details": { "displayName": "Me" } } } } });
    super::super::roster::roster_delta(&update.to_string()).expect("a roster update")
}

/// What lets you see names counts only when it was named since the last
/// loss: by the meeting's word, by your role, or by either; until it was
/// asked it waits, then it counts as the strict side. What hides them
/// anyway is as known.
#[test]
fn what_lets_you_see_names_counts_only_when_named_since_the_last_loss() {
    let k = AfterLoss::new(2);
    for (word, role) in [(true, false), (false, true), (true, true)] {
        assert_eq!(
            k.taken(2, word, role),
            Taken::Known,
            "{word} {role}: no loss"
        );
        assert_eq!(
            k.taken(3, word, role),
            Taken::Waiting,
            "{word} {role}: a loss"
        );
        let mut k = k;
        k.asking_over(3);
        assert_eq!(
            k.taken(3, word, role),
            Taken::Strict,
            "{word} {role}: asked"
        );
        assert_eq!(
            k.taken(4, word, role),
            Taken::Strict,
            "{word} {role}: and lost again"
        );
    }
    assert_eq!(k.taken(3, false, false), Taken::Known);
    assert!(!k.lost(2) && k.lost(3));
}

/// Each of the two is known again on its own, and only the one that lets
/// you see names helps.
#[test]
fn the_word_and_the_role_are_known_again_each_on_its_own() {
    let mut k = AfterLoss::new(0);
    k.word_named(1);
    assert!(k.word_known(1) && !k.role_known(1));
    assert_eq!(k.taken(1, true, false), Taken::Known);
    assert_eq!(k.taken(1, true, true), Taken::Known);
    // It says it hides them: your role alone would show them.
    assert_eq!(k.taken(1, false, true), Taken::Waiting);
    k.asking_over(1);
    assert_eq!(k.taken(1, false, true), Taken::Strict);
    k.role_named(1);
    assert_eq!(k.taken(1, false, true), Taken::Known);
    // The next loss waits again: what was known is still newer than the
    // asking before it.
    assert_eq!(k.taken(2, false, true), Taken::Waiting);
    // An older word changes nothing.
    k.word_named(0);
    assert!(k.word_known(1));
}

/// An update counts for what it names: the word on the masking either way,
/// your role when it gives one.
#[test]
fn an_update_counts_for_what_it_names() {
    let word = |cap: serde_json::Value| {
        json!({ "callAgentPath": "conversation/conversationUpdate/", "body": {
            "conversationUpdate": { "meetingDetails": { "meetingCapability": cap } } } })
    };
    for named in [json!("Attendee"), json!("")] {
        let mut k = AfterLoss::new(0);
        k.hear(&word(json!({ "maskIdentitiesForRole": named })), 1);
        assert!(k.word_known(1), "{named}");
    }
    let mut k = AfterLoss::new(0);
    k.hear(&word(json!({ "lockMeeting": true })), 1);
    k.hear(&json!({}), 1);
    assert!(!k.word_known(1), "silence isn't a word");
    k.hear_roster(&roster(""), ME, 1);
    k.hear_roster(&roster("presenter"), "8:orgid:someone", 1);
    assert!(!k.role_known(1));
    k.hear_roster(&roster("attendee"), "8:ORGID:ME", 1);
    assert!(k.role_known(1));
}

/// Asked at once after a loss, then 60, 120 and 240 s after an asking that
/// left it open, then not until the next loss, which starts over.
#[test]
fn a_meeting_is_asked_again_after_longer_and_longer() {
    let waits: Vec<_> = (0..6)
        .map(|n| asked_again_after(n).map(|d| d.as_secs()))
        .collect();
    assert_eq!(waits, [None, Some(60), Some(120), Some(240), None, None]);
    let mut a = Askings::default();
    assert_eq!(a.next(0), None, "nothing lost");
    let first = a.next(1).expect("at once");
    assert!(first <= Instant::now());
    assert_eq!(a.next(1), Some(first), "the same asking");
    for secs in [60, 120, 240] {
        a.over();
        let left = a.next(1).expect("again") - Instant::now();
        assert!(
            left <= Duration::from_secs(secs) && left > Duration::from_secs(secs - 30),
            "{secs}: {left:?}"
        );
    }
    a.over();
    assert_eq!(a.next(1), None);
    assert!(a.next(2).expect("a new loss") <= Instant::now());
}
