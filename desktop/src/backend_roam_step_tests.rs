// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

use super::super::*;
use super::RoamStep::*;

const CHAT: &str = "19:roam-quote@thread.v2";
const Q: &str = "1797953783192";

fn quote(id: &str) -> api::messages::Quote {
    api::messages::Quote {
        message_id: id.into(),
        sender_mri: "8:orgid:aaaa".into(),
        sender_name: "OST Test 1".into(),
        preview: "a \"quick\" one & <b>not bold</b> \u{1F642}".into(),
    }
}

/// Teams' own card for message `id`: its id and wording are Teams'.
fn teams_card(id: &str) -> String {
    format!(
        "<card class=\"skipProofing\" itemscope=\"QuotedReplyCard\" itemid=\"2ce8fa8a971a4f98ba3602afed7696a0\" data-itemprops=\"{{&quot;from&quot;:&quot;8:orgid:aaaa&quot;,&quot;messageId&quot;:&quot;{id}&quot;,&quot;preview&quot;:&quot;a quick one&quot;,&quot;timestamp&quot;:{id},&quot;userName&quot;:&quot;Test 1&quot;,&quot;quotedMessageReplyChainId&quot;:&quot;&quot;,&quot;emojis&quot;:[]}}\"> </card>"
    )
}

fn roamed(id: &str, time: i64, content: &str) -> api::drafts::Roamed {
    api::drafts::Roamed {
        id: id.into(),
        chat: CHAT.into(),
        reply_to: String::new(),
        client_message_id: "348".into(),
        content: content.into(),
        mentions: String::new(),
        time_ms: time,
        deleted: content.is_empty(),
    }
}

/// A draft typed here at 50, never roamed.
fn typed(text: &str, quotes: Option<&str>) -> Draft {
    Draft {
        text: text.into(),
        html: format!("<p>{text}</p>"),
        time: 50,
        quote: quotes.map(quote),
        ..Default::default()
    }
}

/// One roamed as "7", in step with the service's at 45; `came_with` is
/// the quote the service's has.
fn shared(text: &str, time: u64, quotes: Option<&str>, came_with: Option<&str>) -> Draft {
    Draft {
        time,
        roam: Some(RoamState {
            id: "7".into(),
            client_message_id: "348".into(),
            synced: 45,
            roamed_quote: came_with.map(quote),
        }),
        ..typed(text, quotes)
    }
}

/// A draft with a post's fields, a delivery option and a schedule set here
/// at 50, nothing written yet.
fn unwritten(quotes: Option<&str>) -> Draft {
    Draft {
        time: 50,
        quote: quotes.map(quote),
        importance: "urgent".into(),
        schedule_ms: 1_900_000_000_000,
        post: Some(json!({ "subject": "Plans", "title": "Q1" })),
        ..Default::default()
    }
}

/// apply_roamed's decision for one chat as a table: Teams' cases for the
/// text (none here, the same, another; the shared one deleted or changed
/// there), then what a quote adds, then a draft here without a text.
#[test]
fn another_devices_drafts_are_taken_offered_or_marked() {
    let theirs = || vec![roamed("9", 60, "<p>theirs</p>")];
    let offered = |time| Draft {
        conflict: Some(RemoteDraft {
            id: "9".into(),
            time,
            ..Default::default()
        }),
        ..typed("mine", None)
    };
    let new7 = || vec![roamed("7", 60, "<p>new</p>")];
    type Case<'a> = (
        &'a str,
        Option<Draft>,
        Option<&'a str>,
        Vec<api::drafts::Roamed>,
        RoamStep,
    );
    let words = "<p>mine</p>";
    let carded = |id: &str| teams_card(id) + words;
    let elsewhere = api::drafts::Roamed {
        chat: "19:another@thread.v2".into(),
        ..roamed("9", 60, "<p>theirs</p>")
    };
    let cases: Vec<Case> = vec![
        // Another device's own draft.
        ("none here", None, None, theirs(), Adopt(0)),
        (
            "another text here",
            Some(typed("mine", None)),
            None,
            theirs(),
            Conflict(0),
        ),
        ("offered already", Some(offered(60)), None, theirs(), Leave),
        (
            "offered, changed since",
            Some(offered(55)),
            None,
            theirs(),
            Conflict(0),
        ),
        (
            "the same",
            Some(typed("mine", None)),
            None,
            vec![roamed("9", 60, words)],
            Same(0),
        ),
        (
            "the same, placed",
            Some(shared("mine", 40, None, None)),
            Some("7"),
            vec![roamed("9", 60, words)],
            Leave,
        ),
        ("deleted", None, None, vec![roamed("9", 60, "")], Leave),
        ("another chat's", None, None, vec![elsewhere.clone()], Leave),
        (
            "behind another chat's",
            None,
            None,
            vec![elsewhere, roamed("9", 60, words)],
            Adopt(1),
        ),
        // The draft this device shares.
        (
            "shared, deleted",
            Some(shared("mine", 40, None, None)),
            Some("7"),
            vec![roamed("7", 60, "")],
            Cleared { remove: true },
        ),
        (
            "shared, deleted, edited here",
            Some(shared("mine", 50, None, None)),
            Some("7"),
            vec![roamed("7", 60, "")],
            Cleared { remove: false },
        ),
        (
            "shared, deleted, gone here",
            None,
            Some("7"),
            vec![roamed("7", 60, "")],
            Cleared { remove: false },
        ),
        (
            "shared, changed",
            Some(shared("mine", 40, None, None)),
            Some("7"),
            new7(),
            Adopt(0),
        ),
        (
            "shared, changed, edited here",
            Some(shared("mine", 50, None, None)),
            Some("7"),
            new7(),
            Conflict(0),
        ),
        (
            "shared, changed, gone here",
            None,
            Some("7"),
            new7(),
            Adopt(0),
        ),
        (
            "shared, older than in step",
            Some(shared("mine", 40, None, None)),
            Some("7"),
            vec![roamed("7", 44, "<p>old</p>")],
            Leave,
        ),
        // Quotes: another device's own draft.
        (
            "the same quote, in Teams' words",
            Some(typed("mine", Some(Q))),
            None,
            vec![roamed("9", 60, &carded(Q))],
            Same(0),
        ),
        (
            "an older OST's, without its quote",
            Some(typed("mine", Some(Q))),
            None,
            vec![roamed("9", 60, words)],
            Same(0),
        ),
        (
            "a quote there, none here",
            Some(typed("mine", None)),
            None,
            vec![roamed("9", 60, &carded(Q))],
            Conflict(0),
        ),
        (
            "another quote there",
            Some(typed("mine", Some("1797953783100"))),
            None,
            vec![roamed("9", 60, &carded(Q))],
            Conflict(0),
        ),
        // Quotes: the draft this device shares, the text as it is here.
        (
            "shared, quoted there",
            Some(shared("mine", 40, None, None)),
            Some("7"),
            vec![roamed("7", 60, &carded(Q))],
            Quote(0),
        ),
        (
            "shared, quoted there with another text",
            Some(shared("mine", 40, None, None)),
            Some("7"),
            vec![roamed("7", 60, &(teams_card(Q) + "<p>new</p>"))],
            Adopt(0),
        ),
        (
            "shared, quoted there, gone here",
            None,
            Some("7"),
            vec![roamed("7", 60, &carded(Q))],
            Adopt(0),
        ),
        (
            "shared, dismissed there",
            Some(shared("mine", 40, Some(Q), Some(Q))),
            Some("7"),
            vec![roamed("7", 60, words)],
            Quote(0),
        ),
        (
            "shared, saved by an older OST, quoted here",
            Some(shared("mine", 40, Some(Q), None)),
            Some("7"),
            vec![roamed("7", 60, words)],
            Leave,
        ),
        (
            "shared, set here, not there yet",
            Some(shared("mine", 50, Some(Q), None)),
            Some("7"),
            vec![roamed("7", 60, words)],
            Leave,
        ),
        (
            "shared, dismissed here, not there yet",
            Some(shared("mine", 50, None, Some(Q))),
            Some("7"),
            vec![roamed("7", 60, &carded(Q))],
            Leave,
        ),
        (
            "shared, both changed the quote",
            Some(shared("mine", 50, None, Some(Q))),
            Some("7"),
            vec![roamed("7", 60, &carded("1797953783100"))],
            Conflict(0),
        ),
        (
            "shared, the same quote",
            Some(shared("mine", 40, Some(Q), None)),
            Some("7"),
            vec![roamed("7", 60, &carded(Q))],
            Leave,
        ),
        // Nothing written here: their text joins what is set here.
        (
            "no text here",
            Some(unwritten(None)),
            None,
            theirs(),
            Adopt(0),
        ),
        (
            "no text here, a quote there",
            Some(unwritten(None)),
            None,
            vec![roamed("9", 60, &carded(Q))],
            Adopt(0),
        ),
        (
            "no text here, a quote here",
            Some(unwritten(Some(Q))),
            None,
            theirs(),
            Adopt(0),
        ),
        (
            "no text here, the same quote",
            Some(unwritten(Some(Q))),
            None,
            vec![roamed("9", 60, &carded(Q))],
            Adopt(0),
        ),
        (
            "no text here, another quote there",
            Some(unwritten(Some("1797953783100"))),
            None,
            vec![roamed("9", 60, &carded(Q))],
            Conflict(0),
        ),
        (
            "shared, changed, no text here",
            Some(unwritten(None)),
            Some("7"),
            new7(),
            Adopt(0),
        ),
        (
            "shared, changed, no text here, another quote there",
            Some(unwritten(Some("1797953783100"))),
            Some("7"),
            vec![roamed("7", 60, &carded(Q))],
            Conflict(0),
        ),
        (
            "shared, deleted, no text here",
            Some(unwritten(None)),
            Some("7"),
            vec![roamed("7", 60, "")],
            Cleared { remove: false },
        ),
    ];
    for (name, local, known, list, want) in cases {
        assert_eq!(
            roam_step(local.as_ref(), known, CHAT, &list, |_| true),
            want,
            "{name}"
        );
        // One that can't be shown is neither taken nor offered.
        let unread = roam_step(local.as_ref(), known, CHAT, &list, |_| false);
        assert!(
            matches!(unread, Leave | Cleared { .. }),
            "{name}: {unread:?}"
        );
    }
}

/// A channel post with its fields set here and no text yet, and another
/// device's text for that channel: that text, with the fields, the delivery
/// option, the schedule and the quote as they are here, nothing to choose
/// and nothing more to take (TASK-1034).
#[test]
fn another_devices_text_joins_the_fields_set_here() {
    let list = [roamed("9", 60, "<p>theirs</p>")];
    let theirs = RemoteDraft {
        id: "9".into(),
        client_message_id: "348".into(),
        text: "theirs".into(),
        edit_html: "<p>theirs</p>".into(),
        time: 60,
        ..Default::default()
    };
    for quotes in [None, Some(Q)] {
        let ours = unwritten(quotes);
        let step = |d: &Draft, known| roam_step(Some(d), known, CHAT, &list, |_| true);
        assert_eq!(step(&ours, None), Adopt(0), "{quotes:?}");
        let taken = taken_draft(&theirs, Some(&ours), 60, 61);
        assert_eq!(taken.text, "theirs");
        assert_eq!(
            Draft {
                text: String::new(),
                edit_html: String::new(),
                time: ours.time,
                roam: None,
                ..taken.clone()
            },
            ours,
            "all else as it was here"
        );
        assert_eq!(step(&taken, Some("9")), Leave, "{quotes:?}");
    }
}

/// A drafts list as the service gives it: each draft's id, its version
/// (its time) and content ("" once deleted), all of [`CHAT`].
fn page(drafts: &[(&str, i64, &str)]) -> serde_json::Value {
    let one = |(id, time, content): &(&str, i64, &str)| {
        json!({
            "clientmessageid": "348", "content": content, "conversationid": "48:drafts",
            "draftType": "RegularDraft", "id": id, "innerThreadId": CHAT,
            "messagetype": "RichText/Html", "version": time.to_string(), "properties": {},
        })
    };
    json!({ "drafts": drafts.iter().map(one).collect::<Vec<_>>() })
}

/// What a drafts list does to the chat's draft here, its slot as `slot`.
fn list_does(slot: &RoamSlot, local: Option<&Draft>, page: &serde_json::Value) -> RoamStep {
    let slots = HashMap::from([(
        CHAT.to_string(),
        RoamSlot {
            id: slot.id.clone(),
            pending: slot.pending,
            gone: slot.gone.clone(),
            ..Default::default()
        },
    )]);
    let list = drafts_read(page, &slots);
    roam_step(local, slot.id.as_deref(), CHAT, &list, |_| true)
}

/// A message sent (or its text cleared), its draft shared as "7": no drafts
/// list brings the text back, whether it was read before the delete went,
/// before it was done, or after it failed. Another device's own draft comes
/// once this one's save is answered, and a text written here after that is
/// the chat's again, with what another device then makes of it.
#[test]
fn a_text_sent_here_comes_back_from_no_list() {
    let before = page(&[("7", 60, "<p>mine</p>")]);
    let phones = page(&[("7", 60, "<p>mine</p>"), ("9", 70, "<p>theirs</p>")]);
    for delete_fails in [false, true] {
        let mut slot = RoamSlot {
            id: Some("7".into()),
            ..Default::default()
        };
        // (Nothing sent yet: as a change of it anywhere.)
        assert_eq!(list_does(&slot, None, &before), Adopt(0));
        let number = slot.begin();
        assert_eq!(list_does(&slot, None, &before), Leave, "about to go");
        assert_eq!(slot.turn(false).as_deref(), Some("7"));
        assert_eq!(list_does(&slot, None, &before), Leave, "on its way");
        assert_eq!(
            list_does(&slot, None, &phones),
            Leave,
            "the next list has it"
        );
        if !delete_fails {
            slot.placed(None);
        }
        slot.answered(number);
        assert_eq!(list_does(&slot, None, &before), Leave, "{delete_fails}");
        assert_eq!(list_does(&slot, None, &phones), Adopt(0), "{delete_fails}");
        // Written anew: over the one still there, else as a new one.
        let number = slot.begin();
        let id = slot.turn(true);
        assert_eq!(id.as_deref(), delete_fails.then_some("7"));
        slot.placed(id.or(Some("8".into())));
        slot.answered(number);
        let now = slot.id.clone().unwrap();
        let theirs = page(&[(&now, 90, "<p>changed there</p>")]);
        let mut again = shared("again", 80, None, None);
        again.roam.as_mut().unwrap().synced = 85;
        assert_eq!(list_does(&slot, Some(&again), &theirs), Adopt(0));
    }
}

/// A save that a newer one overtook doesn't count the lists in again: a
/// draft's first save answered after the message was sent, its delete
/// still to come.
#[test]
fn an_overtaken_saves_answer_brings_no_text_back() {
    let list = page(&[("8", 60, "<p>mine</p>")]);
    let mut slot = RoamSlot::default();
    let first = slot.begin();
    assert_eq!(slot.turn(true), None);
    let sent = slot.begin();
    slot.placed(Some("8".into()));
    slot.answered(first);
    assert_eq!(list_does(&slot, None, &list), Leave, "its delete waits");
    assert_eq!(slot.turn(false).as_deref(), Some("8"));
    slot.placed(None);
    slot.answered(sent);
    assert_eq!(list_does(&slot, None, &list), Leave);
    // Another device's delete still counts, of any draft.
    let gone = page(&[("8", 61, "")]);
    let slots = HashMap::from([(CHAT.to_string(), slot)]);
    assert!(drafts_read(&gone, &slots)[0].deleted);
}

/// A message sent, and OST closed before its draft's delete was answered:
/// after the next start no list brings the text back, while that delete goes
/// once more. Another device's own draft of the chat arrives, and so does
/// what one wrote in the same draft since the send.
#[test]
fn a_text_sent_before_a_restart_comes_back_from_no_list() {
    use crate::draft_deletes::{self, ByList};
    let _one = draft_deletes::TEST_LOCK
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let dir = std::env::temp_dir().join(format!("ost-sent-restart-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("draft-deletes.json");
    let now = teams_cli::clock::now_ms();
    let start = |all: &HashMap<String, Draft>| {
        let kept = draft_deletes::open(Some(path.clone()), now);
        let mut slots = HashMap::new();
        let again = places_at_start(all, kept, &mut slots);
        (slots, again)
    };
    // The run it's written in: roamed as "7", then sent.
    let all = HashMap::from([(CHAT.to_string(), shared("mine", 40, None, None))]);
    let (mut slots, again) = start(&all);
    assert_eq!(again, [""; 0]);
    let slot = slots.get_mut(CHAT).unwrap();
    slot.sent = Some(now);
    slot.keep_delete(CHAT, ME);
    // The next one: its draft is gone here.
    let none = HashMap::new();
    let (mut slots, again) = start(&none);
    assert_eq!(again, [""; 0]);
    let mine = page(&[("7", 60, "<p>mine</p>")]);
    let phones = page(&[("7", 60, "<p>mine</p>"), ("9", 70, "<p>theirs</p>")]);
    assert_eq!(list_does(&slots[CHAT], None, &mine), Leave);
    assert_eq!(list_does(&slots[CHAT], None, &phones), Adopt(0));
    let kept = draft_deletes::kept().remove(0);
    assert_eq!((&*kept.account, kept.at_ms), (ME, now));
    // Its own text, also where the service's clock is ahead: deleted.
    let late = page(&[("7", now + 60_000, "<p>mine</p>")]);
    let list = api::drafts::roamed_from(&late);
    assert_eq!(draft_deletes::by_list(&kept, &list), ByList::Delete);
    // Written on elsewhere since: that arrives.
    let on = page(&[("7", now + 60_000, "<p>mine, and more</p>")]);
    let list = api::drafts::roamed_from(&on);
    assert_eq!(draft_deletes::by_list(&kept, &list), ByList::Theirs);
    slots.get_mut(CHAT).unwrap().discard("7", true);
    assert_eq!(list_does(&slots[CHAT], None, &on), Adopt(0));
    // A draft that goes there now isn't one to delete.
    let (slots, again) = start(&all);
    assert_eq!(again, ["7"]);
    assert!(slots[CHAT].gone.is_empty());
    // Changed here since it roamed: what is there isn't known by its text.
    let edited = HashMap::from([(CHAT.to_string(), shared("mine", 50, None, None))]);
    let (slots, _) = start(&edited);
    assert_eq!(
        (slots[CHAT].id.as_deref(), &*slots[CHAT].text),
        (Some("7"), "")
    );
    draft_deletes::open(None, now);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// The account the drafts to delete are of.
const ME: &str = "8:orgid:aaaa";

/// No draft is kept to be deleted, and the slots of [`CHAT`]: its draft there
/// as "7" with "mine" in it.
fn shared_as_7() -> HashMap<String, RoamSlot> {
    crate::draft_deletes::open(None, 0);
    HashMap::from([(
        CHAT.to_string(),
        RoamSlot {
            id: Some("7".into()),
            text: api::drafts::text_mark("<p>mine</p>"),
            ..Default::default()
        },
    )])
}

/// The chat's text is sent or cleared at `now`, as `roam_draft` does it: the
/// number of its delete.
fn sent(slot: &mut RoamSlot, now: i64) -> u64 {
    slot.sent = Some(now);
    slot.keep_delete(CHAT, ME);
    slot.begin()
}

/// What `page` has deleted, and what it then does to the chat's draft.
fn list_has(
    slots: &mut HashMap<String, RoamSlot>,
    local: Option<&Draft>,
    page: &serde_json::Value,
) -> (Vec<String>, RoamStep) {
    let list = api::drafts::roamed_from(page);
    let deletes = deletes_by_list(crate::draft_deletes::kept(), &list, slots);
    let step = list_does(&slots[CHAT], local, page);
    (deletes.into_iter().map(|k| k.id).collect(), step)
}

/// The ids of the drafts still to be deleted, and when each was sent.
fn to_delete() -> Vec<(String, i64)> {
    let kept = crate::draft_deletes::kept();
    kept.into_iter().map(|k| (k.id, k.at_ms)).collect()
}

/// A message sent in this run, and a new text in the same chat, which goes to
/// the same draft: no list has that deleted, or the new text would go with
/// it. The same for one left by an earlier run whose chat goes there by the
/// time its delete's turn comes.
#[test]
fn a_text_written_again_is_not_deleted_as_the_one_before() {
    use crate::draft_deletes;
    let _one = draft_deletes::TEST_LOCK
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let list = page(&[("7", 60, "<p>mine</p>")]);
    let none = || (Vec::new(), Leave);
    let mut slots = shared_as_7();
    sent(slots.get_mut(CHAT).unwrap(), 100);
    assert_eq!(list_has(&mut slots, None, &list), none(), "just sent");
    // Written again before the delete went: its turn updates "7".
    let slot = slots.get_mut(CHAT).unwrap();
    slot.sent = None;
    let number = slot.begin();
    assert_eq!(slot.turn(true).as_deref(), Some("7"));
    let again = typed("again", None);
    let has = list_has(&mut slots, Some(&again), &list);
    assert_eq!(has, none(), "written again");
    // That failed: the chat's text still goes there, at its next change.
    slots.get_mut(CHAT).unwrap().answered(number);
    let (deletes, _) = list_has(&mut slots, Some(&again), &list);
    assert_eq!(deletes, [""; 0], "its save failed");
    let kept = draft_deletes::kept();
    assert_eq!(kept.len(), 1);
    assert!(!still_to_delete(&kept[0], &kept, &slots));
    // It went: "7" is that text's.
    let slot = slots.get_mut(CHAT).unwrap();
    slot.saved(CHAT, ME, Some("7"), Some(("7".into(), "again".into())));
    assert_eq!(to_delete(), []);
    // After a start it's an earlier run's, until its chat goes there.
    sent(slots.get_mut(CHAT).unwrap(), 100);
    let mut slots = HashMap::new();
    let kept = draft_deletes::kept();
    let again = places_at_start(&HashMap::new(), kept.clone(), &mut slots);
    assert_eq!(again, [""; 0]);
    let has = list_has(&mut slots, None, &list);
    assert_eq!(has, (vec!["7".to_string()], Leave), "an earlier run's");
    assert!(still_to_delete(&kept[0], &kept, &slots));
    slots.get_mut(CHAT).unwrap().placed(Some("7".into()));
    let ours = still_to_delete(&kept[0], &kept, &slots);
    assert!(!ours, "its chat's own by now");
    draft_deletes::clear();
}

/// A draft sent here is as old as its send, however long its delete waits
/// and however often it's tried: what another device wrote in it meanwhile
/// is newer, so it arrives and is not deleted.
#[test]
fn a_text_from_elsewhere_while_a_delete_waits_arrives() {
    let _one = crate::draft_deletes::TEST_LOCK
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let mut slots = shared_as_7();
    let slot = slots.get_mut(CHAT).unwrap();
    sent(slot, 100);
    assert_eq!(to_delete(), [("7".to_string(), 100)]);
    // (Cleared once more: a second try of the same delete.)
    let number = sent(slot, 500);
    assert_eq!(slot.turn(false).as_deref(), Some("7"));
    assert_eq!(to_delete(), [("7".to_string(), 100)], "as old as its send");
    let theirs = page(&[("7", 300, "<p>theirs</p>")]);
    // Its answer is on its way: a list changes nothing.
    assert_eq!(list_has(&mut slots, None, &theirs), (vec![], Leave));
    assert_eq!(to_delete().len(), 1);
    // It failed.
    slots.get_mut(CHAT).unwrap().answered(number);
    assert_eq!(list_has(&mut slots, None, &theirs), (vec![], Adopt(0)));
    assert_eq!(to_delete(), [], "that device's now");
    // The chat's draft now: no delete of this one goes for it.
    let slot = slots.get_mut(CHAT).unwrap();
    slot.took(Some("7".into()), api::drafts::text_mark("<p>theirs</p>"));
    slot.keep_delete(CHAT, ME);
    assert_eq!(to_delete(), [], "nothing sent since");
    assert!(!slot.lets_go("7"));
}

/// A delete that failed is tried again in the same run, by each list that
/// shows the text as it was sent, one at a time; until it's answered no list
/// brings the text back.
#[test]
fn a_failed_delete_goes_again_with_the_next_list_that_shows_it() {
    let _one = crate::draft_deletes::TEST_LOCK
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let mut slots = shared_as_7();
    let slot = slots.get_mut(CHAT).unwrap();
    let number = sent(slot, 100);
    slot.turn(false);
    slot.answered(number);
    let mine = page(&[("7", 60, "<p>mine</p>")]);
    let seven = || (vec!["7".to_string()], Leave);
    let none = || (Vec::new(), Leave);
    assert_eq!(list_has(&mut slots, None, &mine), seven());
    assert_eq!(list_has(&mut slots, None, &mine), none(), "on its way");
    slots.get_mut(CHAT).unwrap().deleted("7", false);
    assert_eq!(to_delete().len(), 1, "failed again");
    assert_eq!(list_has(&mut slots, None, &mine), seven());
    // Before its turn came, a later list has another device's text in it.
    let kept = crate::draft_deletes::kept();
    assert!(still_to_delete(&kept[0], &kept, &slots));
    let theirs = page(&[("7", 300, "<p>theirs</p>")]);
    let mut later = HashMap::from([(CHAT.to_string(), RoamSlot::default())]);
    later.get_mut(CHAT).unwrap().deleting.insert("7".into());
    assert_eq!(list_has(&mut later, None, &theirs), (vec![], Adopt(0)));
    let now = crate::draft_deletes::kept();
    assert!(!still_to_delete(&kept[0], &now, &later));
    // Deleted: done, and the chat's next text goes to a new draft.
    let slot = slots.get_mut(CHAT).unwrap();
    slot.keep_delete(CHAT, ME);
    slot.deleted("7", true);
    assert_eq!(to_delete(), []);
    assert_eq!(slot.turn(true), None);
    assert_eq!(list_has(&mut slots, None, &mine), none());
}

/// A list that doesn't show a draft sent here says nothing of it, be it a
/// full page or a short one: nothing is deleted, and it stays kept and out of
/// the lists until one shows it.
#[test]
fn a_draft_no_list_shows_waits_for_one_that_does() {
    let _one = crate::draft_deletes::TEST_LOCK
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let mut slots = shared_as_7();
    sent(slots.get_mut(CHAT).unwrap(), 100);
    let mut slots = HashMap::new();
    places_at_start(&HashMap::new(), crate::draft_deletes::kept(), &mut slots);
    let ids: Vec<String> = (0..200).map(|i| format!("9{i}")).collect();
    let full: Vec<_> = ids.iter().map(|i| (i.as_str(), 70, "")).collect();
    let missing = json!({ "drafts": [], "missing": true });
    for list in [page(&full), page(&full[..1]), page(&[]), missing] {
        assert_eq!(list_has(&mut slots, None, &list), (vec![], Leave));
        assert_eq!(to_delete(), [("7".to_string(), 100)]);
    }
    let mine = page(&[("7", 60, "<p>mine</p>")]);
    let has = list_has(&mut slots, None, &mine);
    assert_eq!(has, (vec!["7".to_string()], Leave));
    crate::draft_deletes::clear();
}

/// A save on its way when the message is sent: its answer, which comes after
/// the send, leaves the draft to be deleted, by what that save put there.
/// The same for a draft's first save, whose id is known only then.
#[test]
fn an_older_saves_answer_leaves_the_draft_to_be_deleted() {
    let _one = crate::draft_deletes::TEST_LOCK
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let more = page(&[("7", 300, "<p>mine, and more</p>")]);
    for first in [false, true] {
        let mut slots = shared_as_7();
        let slot = slots.get_mut(CHAT).unwrap();
        if first {
            *slot = RoamSlot::default();
        }
        let save = slot.begin();
        let was = slot.turn(true);
        let delete = sent(slot, 100);
        assert_eq!(to_delete().len(), usize::from(!first));
        let text = api::drafts::text_mark("<p>mine, and more</p>");
        let there = Some(("7".to_string(), text));
        slot.saved(CHAT, ME, was.as_deref(), there);
        slot.answered(save);
        assert_eq!(to_delete(), [("7".to_string(), 100)], "{first}");
        // OST is closed before the delete goes: it goes after the start.
        let kept = crate::draft_deletes::kept();
        let mut next = HashMap::new();
        places_at_start(&HashMap::new(), kept, &mut next);
        let has = list_has(&mut next, None, &more);
        assert_eq!(has, (vec!["7".to_string()], Leave), "{first}");
        // Else its own answer has it done.
        assert_eq!(slot.turn(false).as_deref(), Some("7"));
        slot.saved(CHAT, ME, Some("7"), None);
        slot.answered(delete);
        assert_eq!(to_delete(), [], "{first}");
    }
}

/// A conflict's draft discarded here is offered by no list read before it
/// was deleted, and offered again where the delete failed.
#[test]
fn a_discarded_conflict_is_offered_again_only_if_it_stays() {
    let mine = typed("mine", None);
    let list = page(&[("9", 60, "<p>theirs</p>")]);
    let mut slot = RoamSlot::default();
    assert_eq!(list_does(&slot, Some(&mine), &list), Conflict(0));
    slot.discard("9", false);
    assert_eq!(list_does(&slot, Some(&mine), &list), Leave);
    slot.discard("9", true);
    assert_eq!(list_does(&slot, Some(&mine), &list), Conflict(0));
}

/// A channel reply's draft is its thread's, and the newest comes first.
#[test]
fn a_drafts_list_is_by_thread_newest_first() {
    let mut list = page(&[("7", 60, "<p>a</p>"), ("9", 70, "<p>b</p>")]);
    list["drafts"][0]["innerThreadId"] = json!(format!("{CHAT};messageid=17"));
    let read: Vec<_> = drafts_read(&list, &HashMap::new())
        .into_iter()
        .map(|r| (r.id, r.chat))
        .collect();
    let thread = format!("{CHAT};messageid=17");
    assert_eq!(
        read,
        [
            ("9".to_string(), CHAT.to_string()),
            ("7".to_string(), thread.clone())
        ]
    );
    // A thread's save holds back its own draft alone.
    let mut slot = RoamSlot::default();
    slot.begin();
    let slots = HashMap::from([(thread, slot)]);
    assert_eq!(drafts_read(&list, &slots).len(), 1);
}

/// From here to Teams: a quoted draft roams as Teams keeps one, its card
/// ahead of its text in each form a draft has; one without a quote as
/// before. Read back it is the same quote and the same draft.
#[test]
fn a_quoted_draft_roams_with_its_card_before_its_text() {
    let edited = Draft {
        html: String::new(),
        edit_html: "<p>my answer</p>".into(),
        ..typed("my answer", Some(Q))
    };
    let plain = Draft {
        html: String::new(),
        ..typed("my answer", Some(Q))
    };
    for d in [typed("my answer", Some(Q)), edited, plain] {
        let bare = draft_teams_form(&Draft {
            quote: None,
            ..d.clone()
        });
        assert!(!bare.0.contains("<card"), "{}", bare.0);
        let (html, mentions) = draft_teams_form(&d);
        assert_eq!(html, api::draft_quote::html(&quote(Q)) + &bare.0);
        assert_eq!(mentions, bare.1);
        assert_eq!(api::messages::split_quote(&html), (Some(quote(Q)), bare.0));
        let step = roam_step(Some(&d), None, CHAT, &[roamed("9", 60, &html)], |_| true);
        assert_eq!(step, Same(0));
    }
    // What the chat service is sent has it.
    let (content, mentions) = draft_teams_form(&typed("my answer", Some(Q)));
    let body = api::drafts::roam_body(&api::drafts::Outgoing {
        chat: CHAT,
        content: &content,
        mentions: &mentions,
        ..Default::default()
    });
    assert!(body["message"]["content"].as_str().is_some_and(|c| {
        c.starts_with("<card class=\"skipProofing\" itemscope=\"QuotedReplyCard\"")
    }));
}

/// The delivery option and the schedule don't roam: they're this device's.
#[test]
fn only_the_quote_goes_into_the_html() {
    let d = typed("my answer", Some(Q));
    let with = Draft {
        schedule_ms: 1_900_000_000_000,
        importance: "urgent".into(),
        ..d.clone()
    };
    assert_eq!(draft_teams_form(&with), draft_teams_form(&d));
}

/// A quote whose author a meeting hides has this session's token for its
/// author (identity_mask): it stays here, the text roams alone, and that
/// alone is no other draft.
#[test]
fn a_quote_of_a_hidden_person_stays_here() {
    let mut d = typed("my answer", Some(Q));
    d.quote.as_mut().unwrap().sender_mri = format!("{}00000000000000a1", identity_mask::TOKEN);
    let (html, _) = draft_teams_form(&d);
    assert!(
        !html.contains("<card") && !html.contains(identity_mask::TOKEN),
        "{html}"
    );
    assert_eq!(
        roam_step(Some(&d), None, CHAT, &[roamed("9", 60, &html)], |_| true),
        Same(0)
    );
}

/// A quote from another device's card is shown as the chat's meeting allows
/// (draft_json's shown_quote scrubs it): neither the hidden person's name
/// nor their id, in it or in what they wrote.
#[test]
fn a_roamed_quote_shows_no_hidden_person() {
    let (me, ann) = (
        "8:orgid:00000000-0000-0000-0000-00000000000a",
        "8:orgid:00000000-0000-0000-0000-0000000000a1",
    );
    let mask = identity_mask::mask_of(
        true,
        &[
            json!({ "id": me, "name": "Me Self", "role": "attendee" }),
            json!({ "id": ann, "name": "Ann Lee", "role": "attendee", "identity_masked": true }),
        ],
        me,
        CHAT,
        "Attendee",
        "Attendee (%1)",
    );
    let card = api::draft_quote::html(&api::messages::Quote {
        message_id: Q.into(),
        sender_mri: ann.into(),
        sender_name: "Ann Lee".into(),
        preview: "Ann Lee's plan".into(),
    });
    let rd = RemoteDraft {
        quote: api::messages::split_quote(&card).0,
        ..Default::default()
    };
    let taken = taken_draft(&rd, None, 60, 61);
    let mut shown = json!(taken.quote);
    mask.scrub(&mut shown, false);
    assert_eq!(shown["message_id"], Q);
    assert_eq!(shown["sender_name"], "Attendee");
    assert!(
        !shown.to_string().contains("Ann") && !shown.to_string().contains(ann),
        "{shown}"
    );
    // Back from the box as shown, it doesn't roam with that token.
    let kept = Draft {
        quote: serde_json::from_value(shown).unwrap(),
        ..taken
    };
    assert!(!draft_teams_form(&kept).0.contains("<card"));
}

/// A draft from Teams in the drafts list, as the service has it, read as
/// apply_roamed reads it: its quote from its card, which is in neither its
/// text nor what goes in the box; none without a card, or with one that
/// names no message, and its text all there.
#[test]
fn a_draft_from_teams_is_read_with_its_quote() {
    let read = |content: &str| {
        let page = json!({ "drafts": [{
            "clientmessageid": "348", "content": content, "conversationid": "48:drafts",
            "draftType": "RegularDraft", "id": "9", "innerThreadId": CHAT,
            "messagetype": "RichText/Html", "version": "60",
            "from": "https://x/v1/users/ME/contacts/8:orgid:bbbb", "imdisplayname": "OST Test 2",
            "properties": { "mentions": "[]", "qtdMsgs": "[]" },
        }] });
        let list = api::drafts::roamed_from(&page);
        remote_draft(&list[0], &page["drafts"][0], "8:orgid:bbbb", "OST Test 2").unwrap()
    };
    let rd = read(&(teams_card(Q) + "<p>my <b>answer</b></p>"));
    let got = rd.quote.as_ref().unwrap();
    assert_eq!(
        (
            got.message_id.as_str(),
            got.sender_mri.as_str(),
            got.sender_name.as_str(),
            got.preview.as_str()
        ),
        (Q, "8:orgid:aaaa", "Test 1", "a quick one")
    );
    assert_eq!(
        (rd.id.as_str(), rd.text.as_str(), rd.time),
        ("9", "my answer", 60)
    );
    assert!(
        rd.edit_html.contains("answer") && !rd.edit_html.contains("card"),
        "{}",
        rd.edit_html
    );
    for content in [
        "<p>my answer</p>".to_string(),
        teams_card("").replace(":,", ":0,") + "<p>my answer</p>",
        teams_card(Q).replace("QuotedReplyCard", "OtherCard") + "<p>my answer</p>",
    ] {
        let rd = read(&content);
        assert_eq!(
            (rd.quote, rd.text.as_str()),
            (None, "my answer"),
            "{content}"
        );
    }
}

/// From Teams to here: the quote comes with the draft, goes with it when a
/// later version from there has none, and one set here stays.
#[test]
fn a_taken_drafts_quote_comes_and_goes_with_it() {
    let theirs = |time, quotes: Option<&str>| RemoteDraft {
        id: "7".into(),
        text: "theirs".into(),
        edit_html: "<p>theirs</p>".into(),
        time,
        quote: quotes.map(quote),
        ..Default::default()
    };
    let id = |d: &Draft| d.quote.as_ref().map(|q| q.message_id.clone());
    let taken = taken_draft(&theirs(60, Some(Q)), None, 60, 61);
    assert_eq!(taken.quote, Some(quote(Q)));
    assert_eq!(taken.roam.as_ref().unwrap().roamed_quote, Some(quote(Q)));
    // Saved by its box in between, its name and text as a meeting shows
    // them: the same quote still.
    let mut saved = taken.clone();
    saved.quote.as_mut().unwrap().sender_name = "Attendee".into();
    for came in [&taken, &saved] {
        assert_eq!(
            id(&taken_draft(&theirs(70, None), Some(came), 70, 71)),
            None
        );
    }
    // Another quoted here since: this device's own, kept.
    let own = Draft {
        quote: Some(quote("1797953783100")),
        ..taken.clone()
    };
    let kept = taken_draft(&theirs(70, None), Some(&own), 70, 71);
    assert_eq!(id(&kept).as_deref(), Some("1797953783100"));
    // Theirs wins where it has one.
    let both = taken_draft(&theirs(70, Some(Q)), Some(&own), 70, 71);
    assert_eq!(id(&both).as_deref(), Some(Q));
}

/// A quote set, then dismissed on another device with the text as it is:
/// the draft takes that alone. Its own form stays, with a pasted picture
/// that isn't uploaded yet (its file doesn't roam, so theirs shows none),
/// and so do its delivery option and schedule.
#[test]
fn a_quote_changed_there_leaves_the_drafts_own_pictures() {
    let src = "file:///home/x/pasted.png";
    let mine = Draft {
        text: "mine\u{fffc}".into(),
        html: format!("<p>mine<img src=\"{src}\" /></p>"),
        media: vec![json!({
            "kind": "pasted", "src": src, "path": src, "title": "image", "width": 60, "height": 40,
        })],
        importance: "urgent".into(),
        schedule_ms: 1_900_000_000_000,
        ..shared("mine", 40, None, None)
    };
    let (bare, _) = draft_teams_form(&mine);
    assert!(
        bare.contains("<img") && !bare.contains("pasted.png"),
        "its file doesn't roam: {bare}"
    );
    let theirs = |r: &api::drafts::Roamed| RemoteDraft {
        id: r.id.clone(),
        client_message_id: r.client_message_id.clone(),
        text: "mine".into(),
        edit_html: "<p>mine</p>".into(),
        time: r.time_ms as u64,
        quote: api::messages::split_quote(&r.content).0,
        ..Default::default()
    };
    let mut d = mine.clone();
    for (r, at, quotes) in [
        (roamed("7", 60, &(teams_card(Q) + &bare)), 61, Some(Q)),
        (roamed("7", 70, &bare), 71, None),
    ] {
        let list = [r];
        let step = |d: &Draft| roam_step(Some(d), Some("7"), CHAT, &list, |_| true);
        assert_eq!(step(&d), Quote(0), "{quotes:?}");
        d = with_their_quote(d, &theirs(&list[0]), at);
        assert_eq!(quoted_id(d.quote.as_ref()), quotes);
        // In step with it now: nothing more to take.
        assert_eq!(step(&d), Leave, "{quotes:?}");
        let place = d.roam.clone();
        assert_eq!(place.as_ref().map(|p| p.synced), Some(at));
        assert_eq!(
            Draft {
                quote: None,
                time: mine.time,
                roam: mine.roam.clone(),
                ..d.clone()
            },
            mine,
            "all but the quote as it was"
        );
    }
}

/// A quote set, changed or dismissed with the text as it was roams the
/// draft once: the box's next saves find nothing changed. The draft is
/// changed here then, so the service's older copy isn't taken over it.
#[test]
fn a_changed_quote_alone_roams_the_draft_once() {
    let mut drafts = HashMap::from([(CHAT.to_string(), shared("mine", 40, None, None))]);
    // The box's two saves of its options (Conversation's saveDraft: the
    // backend's setDraftOptions and keepDraftOptions): how many roam it.
    let save = |drafts: &mut HashMap<String, Draft>, quotes: Option<&str>, at: u64| {
        let options =
            json!({ "quote": quotes.map(quote), "importance": "urgent", "scheduleAt": 0 });
        let (_, set) = roaming_its_quote(drafts, CHAT, Some(at), |all| {
            chat::box_options_into_drafts(all, CHAT, &options)
        });
        let ((kept, _), keep) = roaming_its_quote(drafts, CHAT, Some(at), |all| {
            chat::options_into_drafts(all, CHAT, &options, at)
        });
        assert!(kept);
        [set, keep].iter().filter(|r| **r).count()
    };
    // (Urgent alone doesn't roam.)
    assert_eq!(save(&mut drafts, None, 50), 0);
    assert_eq!(drafts[CHAT].time, 40);
    for (step, quotes) in [Some(Q), Some("1797953783100"), None]
        .into_iter()
        .enumerate()
    {
        let at = 60 + step as u64;
        assert_eq!(save(&mut drafts, quotes, at), 1, "{quotes:?}");
        assert_eq!(save(&mut drafts, quotes, at + 100), 0, "{quotes:?} again");
        assert_eq!(drafts[CHAT].time, at);
    }
    // Dismissed here; the service's copy, still quoting it, comes back in
    // a list read before this one went: left.
    let old = roamed("7", 70, &(teams_card("1797953783100") + "<p>mine</p>"));
    assert_eq!(
        roam_step(Some(&drafts[CHAT]), Some("7"), CHAT, &[old], |_| true),
        Leave
    );
    // Its name and text in a meeting's words: the same quote.
    let mut masked = HashMap::from([(CHAT.to_string(), typed("mine", Some(Q)))]);
    let mut shown = quote(Q);
    shown.sender_name = "Attendee".into();
    let (_, roams) = roaming_its_quote(&mut masked, CHAT, Some(90), |all| {
        chat::keep_options_in_draft(all.get_mut(CHAT).unwrap(), &json!({ "quote": shown }))
    });
    assert!(!roams);
    assert_eq!(masked[CHAT].time, 50);
    // Where drafts don't roam: never, and the draft is as edited last.
    let mut local = HashMap::from([(CHAT.to_string(), typed("mine", Some(Q)))]);
    let (_, roams) = roaming_its_quote(&mut local, CHAT, None, |all| {
        chat::keep_options_in_draft(all.get_mut(CHAT).unwrap(), &json!({}))
    });
    assert!(!roams);
    assert_eq!((local[CHAT].time, &local[CHAT].quote), (50, &None));
    // A draft made or gone meanwhile: its text's own save roams it.
    let (_, roams) = roaming_its_quote(&mut masked, CHAT, Some(90), |all| all.remove(CHAT));
    assert!(!roams);
    let (_, roams) = roaming_its_quote(&mut masked, CHAT, Some(90), |all| {
        all.insert(CHAT.into(), typed("mine", Some(Q)))
    });
    assert!(!roams);
}

/// A drafts file of 0.6.x, without the new fields, loads whole; one with
/// them comes back as it was written, and has them only where they're set.
#[test]
fn an_older_drafts_file_still_loads() {
    let old = parse_drafts(
        r#"{"19:q@thread.v2":{"text":"my answer","html":"<p>my answer</p>","time":10,"roam":{"id":"9","client_message_id":"348","synced":12},"conflict":{"id":"8","text":"theirs","time":11},"quote":{"message_id":"1797953783192","sender_mri":"8:orgid:aaaa","sender_name":"OST Test 1","preview":"hi"},"importance":"high"}}"#,
    );
    let d = &old["19:q@thread.v2"];
    assert_eq!(
        (d.text.as_str(), d.importance.as_str()),
        ("my answer", "high")
    );
    assert_eq!(quoted_id(d.quote.as_ref()), Some(Q));
    let place = d.roam.as_ref().unwrap();
    assert_eq!((place.synced, &place.roamed_quote), (12, &None));
    assert_eq!(d.conflict.as_ref().unwrap().quote, None);
    let again = serde_json::to_string(&old).unwrap();
    assert!(!again.contains("roamed_quote"), "{again}");
    assert_eq!(parse_drafts(&again), old);

    let mut new = HashMap::from([(CHAT.to_string(), shared("mine", 40, Some(Q), Some(Q)))]);
    new.get_mut(CHAT).unwrap().conflict = Some(RemoteDraft {
        id: "9".into(),
        quote: Some(quote("1797953783100")),
        ..Default::default()
    });
    assert_eq!(parse_drafts(&serde_json::to_string(&new).unwrap()), new);
}
