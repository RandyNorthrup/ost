// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The meeting's identity masking (backend_identity_mask.rs).

use super::*;
use serde_json::json;

/// The tests that set the shared masking, one at a time.
pub(in crate::backend) static SHARED: std::sync::Mutex<()> = std::sync::Mutex::new(());

const ME: &str = "8:orgid:00000000-0000-0000-0000-00000000000a";
const ANN: &str = "8:orgid:00000000-0000-0000-0000-0000000000a1";
const BOB: &str = "8:orgid:00000000-0000-0000-0000-0000000000b2";
const PRESENTER: &str = "8:orgid:00000000-0000-0000-0000-0000000000c3";
const GONE: &str = "8:orgid:00000000-0000-0000-0000-0000000000d4";
const THREAD: &str = "19:meeting_abc@thread.v2";

fn roster(my_role: &str) -> Vec<Value> {
    vec![
        json!({ "id": ME, "name": "Me Self", "role": my_role }),
        json!({ "id": ANN, "name": "Ann Lee", "role": "attendee", "identity_masked": true }),
        json!({ "id": BOB, "name": "Bob Ray", "role": "attendee", "identity_masked": true, "unmasked_name": "Bob Ray" }),
        json!({ "id": PRESENTER, "name": "Pat Presenter", "role": "presenter" }),
    ]
}

fn mask(active: bool, my_role: &str) -> Mask {
    mask_of(
        active,
        &roster(my_role),
        ME,
        THREAD,
        "Attendee",
        "Attendee (%1)",
    )
}

fn hidden() -> Masked {
    Masked {
        name: "Attendee".into(),
        identity_shown: false,
    }
}

/// Where the plain pass finds the name `word` in `text`, but inside `keep`.
fn word_hits(text: &str, word: &str, keep: &[(usize, usize)]) -> Vec<(usize, usize)> {
    let mut seen = HashMap::new();
    let word = letters_of(word, &mut seen);
    letter_hits(text, &plain_letters(text, &mut seen), &word, keep)
}

fn word_spans(text: &str, word: &str) -> Vec<(usize, usize)> {
    word_hits(text, word, &[])
}

/// `text` as the plain pass leaves it, `with` for the name `word`.
fn replace_word_except(text: &str, word: &str, with: &str, keep: &[(usize, usize)]) -> String {
    replaced(text, &word_hits(text, word, keep), with)
}

#[test]
fn an_attendee_sees_masked_people_as_attendee_with_no_identity() {
    let m = mask(true, "attendee");
    assert!(m.viewer_attendee);
    assert_eq!(m.hide(ANN), Some(hidden()));
    assert!(m.identity_hidden(ANN));
    // The same person under another prefix (a guest's two identities).
    assert!(m.identity_hidden("8:teamsvisitor:000000000000000000000000000000a1"));
    // The roster gives the real name (a viewer allowed it): "Attendee (name)".
    assert_eq!(
        m.hide(BOB),
        Some(Masked {
            name: "Attendee (Bob Ray)".into(),
            identity_shown: true
        })
    );
    assert!(!m.identity_hidden(BOB));
    // Not masked: as they are. Yourself: always yourself.
    assert_eq!(m.hide(PRESENTER), None);
    assert_eq!(m.hide(ME), None);
    // Someone not in the roster: masked in the meeting's views, but nothing
    // outside them is refused for them.
    assert_eq!(m.hide(GONE), Some(hidden()));
    assert!(!m.identity_hidden(GONE));
    // A token is always hidden.
    assert!(m.identity_hidden(&token(ANN)));
    assert!(Mask::default().identity_hidden(&token(ANN)));
    // Only Ann's real name is taken out of the text (Bob's is shown).
    assert_eq!(m.hidden_names, vec!["Ann Lee".to_string()]);
}

#[test]
fn organizers_and_presenters_keep_people_not_in_the_roster() {
    for role in ["organizer", "presenter", "Coorganizer"] {
        let m = mask(true, role);
        assert!(!m.viewer_attendee, "{role}");
        assert_eq!(m.hide(GONE), None, "{role}");
        assert!(m.hide(ANN).is_some(), "{role}");
    }
}

#[test]
fn nothing_is_masked_when_the_meeting_doesnt_hide_names() {
    let m = mask(false, "attendee");
    assert_eq!(m.hide(ANN), None);
    assert!(!m.identity_hidden(ANN));
    let mut v = json!([{ "sender": "Ann Lee", "sender_mri": ANN, "html": "hi Ann Lee" }]);
    let before = v.clone();
    m.scrub(&mut v, false);
    assert_eq!(v, before);
}

#[test]
fn tokens_are_stable_per_person_and_not_the_identity() {
    assert_eq!(
        token(ANN),
        token("8:teamsvisitor:000000000000000000000000000000A1")
    );
    assert_ne!(token(ANN), token(BOB));
    assert!(token(ANN).starts_with(TOKEN));
    // (A keyed hash: not the identity, nor any part of it long enough to
    // find it by.)
    assert!(!token(ANN).contains(&canon(ANN)[20..]));
}

#[test]
fn chat_messages_mask_each_identity_where_it_is() {
    let m = mask(true, "attendee");
    let mut v = json!([
        { "sender": "Ann Lee", "sender_mri": ANN, "html": "<p>hi</p>",
          "reactions": [{ "key": "like", "users": [{ "mri": ANN, "name": "Ann Lee" }, { "mri": PRESENTER, "name": "Pat Presenter" }] }] },
        // Your own reply quoting Ann: you stay, the quote is masked.
        { "sender": "Me Self", "sender_mri": ME, "mine": true,
          "quote": { "sender_mri": ANN, "sender_name": "Ann Lee", "preview": "hi" } },
        // A presenter mentions Ann and forwards a message of hers.
        { "sender": "Pat Presenter", "sender_mri": PRESENTER,
          "html": "<p>thanks <span class=\"mention\">Ann Lee</span>, and ann lee again; Annabel stays</p>",
          "forward": { "sender_mri": ANN, "sender": "Ann Lee" } },
        // Bob, whose real name the roster gives: named, identity kept.
        { "sender": "Bob Ray", "sender_mri": BOB },
        // Someone who left: masked, and their name goes from the text too.
        { "sender": "Gone Person", "sender_mri": GONE },
        { "event": { "kind": "added", "actor_mri": PRESENTER, "actor": "Pat Presenter", "text": "Pat Presenter added Gone Person" } },
        // A control row as the backend makes it: its actor and targets by
        // MRI, its people with their names.
        { "event": { "kind": "AddMember", "actor": PRESENTER, "targets": [ANN],
                     "people": [{ "mri": PRESENTER, "name": "Pat Presenter" }, { "mri": ANN, "name": "Ann Lee" }] } }
    ]);
    m.scrub(&mut v, false);
    assert_eq!(v[0]["sender"], "Attendee");
    assert_eq!(v[0]["sender_mri"], token(ANN));
    assert_eq!(v[0]["reactions"][0]["users"][0]["name"], "Attendee");
    assert_eq!(v[0]["reactions"][0]["users"][1]["name"], "Pat Presenter");
    assert_eq!(v[1]["sender"], "Me Self");
    assert_eq!(v[1]["sender_mri"], ME);
    assert_eq!(v[1]["quote"]["sender_name"], "Attendee");
    assert_eq!(v[1]["quote"]["sender_mri"], token(ANN));
    assert_eq!(v[2]["sender"], "Pat Presenter");
    assert_eq!(
        v[2]["html"],
        "<p>thanks <span class=\"mention\">Attendee</span>, and Attendee again; Annabel stays</p>"
    );
    assert_eq!(v[2]["forward"]["sender"], "Attendee");
    assert_eq!(v[3]["sender"], "Attendee (Bob Ray)");
    assert_eq!(v[3]["sender_mri"], BOB);
    assert_eq!(v[4]["sender"], "Attendee");
    assert_eq!(v[5]["event"]["text"], "Pat Presenter added Attendee");
    assert_eq!(v[6]["event"]["actor"], PRESENTER);
    assert_eq!(v[6]["event"]["targets"][0], token(ANN));
    assert_eq!(v[6]["event"]["people"][1]["name"], "Attendee");
    // No real name or identity of Ann's (or the absent person's) is left.
    let text = serde_json::to_string(&v).unwrap();
    for leak in ["Ann Lee", "ann lee", "Gone Person", ANN, GONE] {
        assert!(!text.contains(leak), "{leak} in {text}");
    }
}

#[test]
fn the_roster_keeps_ids_and_captions_lose_them() {
    let m = mask(true, "attendee");
    let mut r = Value::Array(roster("attendee"));
    m.scrub(&mut r, true);
    assert_eq!(
        (r[1]["id"].as_str(), r[1]["name"].as_str()),
        (Some(ANN), Some("Attendee"))
    );
    assert_eq!(r[2]["name"], "Attendee (Bob Ray)");
    assert_eq!(r[0]["name"], "Me Self");
    assert_eq!(r[3]["name"], "Pat Presenter");
    let mut c = json!([
        { "userId": ANN, "name": "Ann Lee", "text": "hello Ann Lee" },
        { "userId": ME, "name": "Me Self", "text": "hi" },
    ]);
    m.scrub(&mut c, false);
    assert_eq!(c[0]["userId"], token(ANN));
    assert_eq!(c[0]["name"], "Attendee");
    assert_eq!(c[0]["text"], "hello Attendee");
    assert_eq!(c[1]["name"], "Me Self");
}

#[test]
fn whole_words_only_ignoring_case_and_html_escapes() {
    assert_eq!(
        replace_word_except("Ann Lee, ANN LEE; Ann Leeds", "Ann Lee", "X", &[]),
        "X, X; Ann Leeds"
    );
    assert_eq!(
        replace_word_except("Zoë Ångström!", "zoë ångström", "X", &[]),
        "X!"
    );
    assert_eq!(replace_word_except("", "Ann", "X", &[]), "");
    assert_eq!(replace_word_except("Ann", "", "X", &[]), "Ann");
    let m = mask_of(
        true,
        &[json!({ "id": ANN, "name": "Ann O'Lee", "identity_masked": true })],
        ME,
        THREAD,
        "Attendee",
        "Attendee (%1)",
    );
    let mut v = json!({ "html": "<p>Ann O&#39;Lee</p>" });
    m.scrub(&mut v, false);
    assert_eq!(v["html"], "<p>Attendee</p>");
}

/// A quote back in a compose box (0.6.1's returned message and kept
/// draft) shows its author as the meeting chat allows; another chat's, and
/// no quote, are as they are.
#[test]
fn a_quote_back_in_the_box_is_masked_as_its_chat_is() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    assert!(set(mask(true, "attendee")));
    let quote = json!({ "message_id": "1797900000001", "sender_mri": ANN,
        "sender_name": "Ann Lee", "preview": "Ann Lee's plan" });
    let shown = shown_quote(THREAD, &quote);
    assert_eq!(shown["message_id"], "1797900000001");
    assert!(!shown.to_string().contains("Ann Lee"), "{shown}");
    assert_eq!(shown_quote("19:other@thread.v2", &quote), quote);
    assert_eq!(shown_quote(THREAD, &Value::Null), Value::Null);
    forget();
    assert_eq!(shown_quote(THREAD, &quote), quote);
}

/// A kept box's quote back in its box (Conversation's arriveBox, through
/// ChatBackend.shownQuote) is masked as its chat is now, though it was
/// kept before the masking began (Codex on #1010); another chat's is as it
/// is, and what isn't a quote is null.
#[test]
fn a_kept_boxs_quote_is_masked_as_its_chat_is_now() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    let quote = json!({ "message_id": "1797900000003", "sender_mri": ANN,
        "sender_name": "Ann Lee", "preview": "Ann Lee's plan" });
    let kept = quote.to_string();
    assert_eq!(shown_quote_json(THREAD, &kept), kept, "no masking yet");
    assert!(set(mask(true, "attendee")));
    let shown: Value = serde_json::from_str(&shown_quote_json(THREAD, &kept)).unwrap();
    assert_eq!(shown["message_id"], "1797900000003");
    assert!(
        !shown.to_string().contains("Ann Lee"),
        "her name and the preview that names her: {shown}"
    );
    assert_eq!(shown_quote_json("19:other@thread.v2", &kept), kept);
    assert_eq!(shown_quote_json(THREAD, "null"), "null");
    assert_eq!(shown_quote_json(THREAD, ""), "null");
    assert_eq!(shown_quote_json(THREAD, "[1]"), "null");
    forget();
}

/// An edit that wasn't saved, back in its edit box (edit_draft_json): its
/// quote's author as the meeting chat allows now, even when the draft was
/// kept while it showed more; the rest of the draft as it was kept, the
/// quote's message id kept (Done rebuilds the quote from it). Another
/// chat's draft, and one after the masking ends, are as kept.
/// A message handed back to its box (compose_returned: one that couldn't
/// go, or a scheduled one Teams didn't take): its quote as the meeting
/// chat allows, the rest of its draft as it was; another chat's, and one
/// without a quote, as they are.
#[test]
fn a_message_handed_back_to_its_box_shows_its_quote_as_its_chat_allows() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    let draft = json!({ "html": "<p>as Ann Lee said</p>", "scheduleAt": 1797900000000_i64,
        "quote": { "message_id": "1797900000003", "sender_mri": ANN,
            "sender_name": "Ann Lee", "preview": "Ann Lee's plan" } });
    assert_eq!(shown_draft(THREAD, &draft), draft);
    assert!(set(mask(true, "attendee")));
    let shown = shown_draft(THREAD, &draft);
    assert!(!shown["quote"].to_string().contains("Ann Lee"), "{shown}");
    assert_eq!(shown["quote"]["message_id"], "1797900000003");
    assert_eq!(shown["html"], draft["html"]);
    assert_eq!(shown["scheduleAt"], draft["scheduleAt"]);
    assert_eq!(shown_draft("19:other@thread.v2", &draft), draft);
    let plain = json!({ "html": "<p>hi</p>" });
    assert_eq!(shown_draft(THREAD, &plain), plain);
    forget();
}

#[test]
fn an_edit_draft_back_in_its_box_shows_its_quote_as_its_chat_allows() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    let quote = json!({ "message_id": "1797900000002", "sender_mri": ANN,
        "sender_name": "Ann Lee", "preview": "Ann Lee's plan" });
    let back = crate::edit_drafts::EditBack {
        html: "<p>as Ann Lee said</p>".into(),
        quote: quote.to_string(),
        media: "[]".into(),
        importance: "high".into(),
        extras: "{}".into(),
        session: 0,
        was_at_ms: 0,
    };
    let (other, msg) = ("19:other-edit-mask@thread.v2", "1797900000009");
    crate::edit_drafts::keep(THREAD, msg, back.clone());
    crate::edit_drafts::keep(other, msg, back.clone());
    // Kept before the masking: as kept.
    let kept = |chat: &str| -> Value {
        serde_json::from_str(&crate::edit_drafts::shown_json(chat, msg).unwrap()).unwrap()
    };
    assert_eq!(kept(THREAD)["quote"], quote.to_string());
    // The meeting hides Ann now: her name goes from the quote shown.
    assert!(set(mask(true, "attendee")));
    let d = kept(THREAD);
    let q: Value = serde_json::from_str(d["quote"].as_str().unwrap()).unwrap();
    assert_eq!(q["message_id"], "1797900000002");
    assert!(!q.to_string().contains("Ann Lee"), "{q}");
    assert_eq!(d["html"], back.html);
    assert_eq!(d["importance"], "high");
    assert_eq!(kept(other)["quote"], quote.to_string());
    // (The draft itself is kept as it was.)
    assert_eq!(
        crate::edit_drafts::draft(THREAD, msg).unwrap().quote,
        quote.to_string()
    );
    forget();
    assert_eq!(kept(THREAD)["quote"], quote.to_string());
    crate::edit_drafts::drop_draft(THREAD, msg);
    crate::edit_drafts::drop_draft(other, msg);
    assert!(crate::edit_drafts::shown_json(THREAD, msg).is_none());
}

#[test]
fn the_meeting_chat_keeps_its_masking_after_the_call() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    assert!(for_chat(THREAD).is_none());
    assert!(set(mask(true, "attendee")));
    assert!(!set(mask(true, "attendee")), "unchanged");
    assert!(current().identity_hidden(ANN));
    assert!(for_chat("19:MEETING_abc@thread.v2").is_some());
    assert!(for_chat("19:other@thread.v2").is_none());
    let json = format!(r#"[{{"sender":"Ann Lee","sender_mri":"{ANN}"}}]"#);
    assert!(!scrub_chat_json(THREAD, &json).contains("Ann Lee"));
    assert_eq!(scrub_chat_json("19:other@thread.v2", &json), json);
    assert!(!scrub_call_json(&json, false).contains("Ann Lee"));
    // The call ends: the backend sets the masking off for the next call.
    assert!(set(mask(false, "attendee")));
    assert!(!current().active);
    assert_eq!(scrub_call_json(&json, false), json);
    // Its chat is still masked.
    assert!(!scrub_chat_json(THREAD, &json).contains("Ann Lee"));
    forget();
    assert_eq!(scrub_chat_json(THREAD, &json), json);
}

#[test]
fn identities_compare_by_their_own_part() {
    assert_eq!(canon("8:orgid:AB-cd"), "abcd");
    assert_eq!(canon("8:teamsvisitor:abcd"), "abcd");
    assert_eq!(canon(""), "");
    assert_eq!(canon("plain"), "plain");
    assert_eq!(
        name_keys("sender_mri", false),
        ["sender", "sender_name", "senderName", "senderDisplayName"]
    );
    assert!(name_keys("mri", false).contains(&"name".to_string()));
    assert!(id_key("userId") && id_key("sender_mri") && id_key("id") && !id_key("name"));
}

#[test]
fn people_lists_lose_the_people_whose_identity_is_hidden() {
    let m = mask(true, "attendee");
    let json = format!(
        r#"[{{"mri":"{ANN}","name":"Ann Lee","mail":"ann@contoso.com"}},{{"mri":"{BOB}","name":"Bob Ray","mail":"bob@contoso.com"}},{{"mri":"{ME}","name":"Me Self"}},{{"mri":"{PRESENTER}","name":"Pat Presenter"}}]"#
    );
    let out = people_json(Some(&m), &json);
    assert!(
        !out.contains("Ann Lee") && !out.contains("ann@") && !out.contains(ANN),
        "{out}"
    );
    let v: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v.as_array().unwrap().len(), 3);
    assert_eq!(v[0]["name"], "Attendee (Bob Ray)");
    // Grouped lists (the call's invitees and suggestions) too.
    let grouped = format!(
        r#"{{"invited":[{{"id":"{ANN}","name":"Ann Lee"}}],"suggested":[{{"id":"{PRESENTER}","name":"Pat Presenter"}}]}}"#
    );
    let out = people_json(Some(&m), &grouped);
    assert!(!out.contains("Ann Lee"), "{out}");
    assert!(out.contains("Pat Presenter"));
    assert_eq!(people_json(None, &json), json);
    // A hidden person's e-mail is emptied where they are, and taken out of
    // the rest of the text.
    let mut v = json!([{ "sender_mri": ANN, "sender": "Ann Lee", "mail": "ann@contoso.com" }, { "html": "write to ann@contoso.com" }]);
    m.scrub(&mut v, false);
    assert_eq!(v[0]["mail"], "");
    assert_eq!(v[1]["html"], "write to Attendee");
}

#[test]
fn one_person_with_their_text() {
    let m = mask(true, "attendee");
    let (mri, name, text) = person_with(&m, ANN, "Ann Lee", "Ann Lee here");
    assert_eq!(
        (mri, name.as_str(), text.as_str()),
        (token(ANN), "Attendee", "Attendee here")
    );
    let (mri, name, _) = person_with(&m, PRESENTER, "Pat Presenter", "");
    assert_eq!((mri.as_str(), name.as_str()), (PRESENTER, "Pat Presenter"));
    let (mri, name, _) = person_with(&Mask::default(), ANN, "Ann Lee", "");
    assert_eq!((mri.as_str(), name.as_str()), (ANN, "Ann Lee"));
}

/// A pushed message's preview text goes through the mask before the banner
/// or the bubble has it (TASK-1141): a hidden name a line break splits is
/// masked, a quoted message's words aren't there at all, and the words for
/// a reply without text stay with previews off.
#[test]
fn a_hidden_name_is_masked_in_the_preview_text() {
    let quote = "<blockquote itemtype=\"http://schema.skype.com/Reply\" itemid=\"1\"><strong itemprop=\"mri\" itemid=\"8:orgid:q\">Ann Lee</strong><p itemprop=\"preview\">Ann Lee was here</p></blockquote>";
    let shown = |own: &str| {
        let push = json!({ "resourceType": "NewMessage", "resource": {
            "id": "2",
            "messagetype": "RichText/Html",
            "content": format!("{quote}{own}"),
            "from": format!("https://chat.example/v1/users/ME/contacts/{ANN}"),
            "imdisplayname": "Ann Lee",
            "conversationLink": "https://chat.example/v1/users/ME/conversations/19:meeting_a@thread.v2",
        }});
        let msg = teams_cli::event_hub::message_events(&push.to_string()).remove(0);
        let (_, name, text) = person_with(
            &mask(true, "attendee"),
            &msg.sender_mri,
            &msg.sender_name,
            &msg.text,
        );
        assert_eq!(name, "Attendee");
        (text, msg.label)
    };
    let (text, label) = shown("<p>ask Ann<br>Lee</p>");
    assert_eq!(text, "ask Attendee");
    assert_eq!(
        crate::backend::banner_preview(false, label, &text),
        "Message preview hidden"
    );
    let (text, label) = shown("<p><img src=\"https://chat.example/p.png\"></p>");
    assert_eq!(
        crate::backend::banner_preview(false, label, &text),
        "Sent an image"
    );
}

/// A message without text carries Teams' words for it to the banner and
/// the bubble (TASK-1140): the masked-name path passes them unchanged.
#[test]
fn teams_words_for_a_message_without_text_pass_the_mask_unchanged() {
    let m = mask(true, "attendee");
    for words in [
        "Sent an image",
        "Sent a file",
        "🎙 Audio message",
        "📍 Location",
        "🎥 Video",
        "📷 GIF",
        "Sent a card",
        "Message has no preview",
    ] {
        let (_, name, text) = person_with(&m, ANN, "Ann Lee", words);
        assert_eq!((name.as_str(), text.as_str()), ("Attendee", words));
    }
}

#[test]
fn the_prejoin_people_are_masked_when_the_service_masks_any() {
    let info = format!(
        r#"{{"present":2,"people":[{{"id":"{ANN}","name":"Ann Lee","role":"attendee","identity_masked":true}},{{"id":"{PRESENTER}","name":"Pat Presenter","role":"presenter","identity_masked":false}}]}}"#
    );
    let out = scrub_prejoin(&info, ME, "Attendee", "Attendee (%1)");
    assert!(!out.contains("Ann Lee") && !out.contains(ANN), "{out}");
    assert!(out.contains("Pat Presenter"));
    let plain =
        format!(r#"{{"people":[{{"id":"{ANN}","name":"Ann Lee","identity_masked":false}}]}}"#);
    assert_eq!(
        scrub_prejoin(&plain, ME, "Attendee", "Attendee (%1)"),
        plain
    );
    assert_eq!(scrub_prejoin("", ME, "Attendee", "Attendee (%1)"), "");
}

#[test]
fn a_bare_name_shows_only_when_the_roster_shows_it() {
    let m = mask(true, "attendee");
    let mut v = json!([{ "speaker": "Pat Presenter" }, { "speaker": "Someone Else" }, { "speaker": "me self" }, { "speaker": "" }]);
    for e in v.as_array_mut().unwrap() {
        m.bare_name(e, "speaker");
    }
    assert_eq!(
        v,
        json!([{ "speaker": "Pat Presenter" }, { "speaker": "Attendee" }, { "speaker": "me self" }, { "speaker": "" }])
    );
    // An organizer sees them as they are.
    let o = mask(true, "organizer");
    let mut e = json!({ "speaker": "Someone Else" });
    o.bare_name(&mut e, "speaker");
    assert_eq!(e["speaker"], "Someone Else");
}

/// Report a concern's list of a meeting's chat (TASK-1356): someone hidden
/// and without a name is "Attendee" under a token there, no part of their
/// id shown, as the roster has them; the token is their id again for the
/// report. Someone the meeting shows keeps their id, name or not.
#[test]
fn a_hidden_person_without_a_name_is_an_attendee_in_a_reports_list() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    set(mask(true, "attendee"));
    let answer = json!({ "op": "meeting-chat-report-info", "ok": true,
        "data": { "people": [{ "id": ANN, "name": "" }, { "id": PRESENTER, "name": "" }] } });
    let shown: Value = serde_json::from_str(&scrub_chat_json(THREAD, &answer.to_string())).unwrap();
    assert_eq!(
        shown["data"]["people"],
        json!([{ "id": token(ANN), "name": "Attendee" }, { "id": PRESENTER, "name": "" }])
    );
    forget();
    let members = [ME, ANN, PRESENTER].map(String::from);
    let chosen = || vec![token(ANN), PRESENTER.to_string()];
    assert_eq!(
        people_behind(chosen(), &members),
        Some(vec![ANN.to_string(), PRESENTER.to_string()])
    );
    assert_eq!(
        people_behind(chosen(), &members[2..]),
        None,
        "left the chat"
    );
}

#[test]
fn the_roster_marks_whose_identity_is_hidden() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    set(mask(true, "attendee"));
    let json = serde_json::to_string(&roster("attendee")).unwrap();
    let v: Value = serde_json::from_str(&scrub_roster(&json)).unwrap();
    assert_eq!(v[1]["identity_hidden"], true);
    assert_eq!(v[1]["id"], ANN);
    assert_eq!(v[1]["name"], "Attendee");
    assert!(v[2].get("identity_hidden").is_none());
    assert!(v[0].get("identity_hidden").is_none());
    forget();
    assert_eq!(scrub_roster(&json), json);
}

/// Every way a view of a meeting gets a person goes through the masking:
/// each property or signal that carries people is set only where the
/// line (or the one before) says how it's masked ("identity_mask"), or to
/// nothing. A new place that sets one fails here until it is masked.
#[test]
fn every_view_that_names_people_is_set_through_the_masking() {
    // Every setter of a property that names people, and every such signal
    // (the audit's lists, below).
    let carriers: Vec<String> = PEOPLE
        .iter()
        .map(|(p, _)| format!("set_{p}("))
        .chain(MASKED_BY_ITS_DATA.iter().map(|p| format!("set_{p}(")))
        .chain(PEOPLE_SIGNALS.iter().map(|s| format!("{s}(")))
        .collect();
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut unmasked = Vec::new();
    let mut seen = 0;
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        if !name.ends_with(".rs") || name.ends_with("_tests.rs") {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        for (i, line) in lines.iter().enumerate() {
            let code = line.split("//").next().unwrap_or_default();
            for c in &carriers {
                // The generated setter or signal (a method call), not the
                // module's own masking wrapper (calling::/chat::set_…) or
                // its declaration.
                let Some(at) = code.find(&format!(".{c}")) else {
                    continue;
                };
                if code.contains("fn ")
                    || code[..at].ends_with("calling::")
                    || code[..at].ends_with("chat::")
                {
                    continue;
                }
                seen += 1;
                let empty = [
                    "QString::default()",
                    "QString::from(\"[]\")",
                    "QString::from(\"{}\")",
                ]
                .iter()
                .any(|e| code.contains(e));
                let marked = line.contains("identity_mask")
                    || (i > 0 && lines[i - 1].contains("identity_mask"));
                if !empty && !marked {
                    unmasked.push(format!("{name}:{}: {}", i + 1, line.trim()));
                }
            }
        }
    }
    assert!(
        seen >= carriers.len(),
        "only {seen} places found: the scan is broken"
    );
    assert!(
        unmasked.is_empty(),
        "set without the meeting's masking:\n{}",
        unmasked.join("\n")
    );
}

#[test]
fn addresses_keep_the_names_in_them() {
    let m = mask_of(
        true,
        &[json!({ "id": ANN, "name": "Ann", "identity_masked": true })],
        ME,
        THREAD,
        "Attendee",
        "Attendee (%1)",
    );
    let mut v = json!([{
        "sender": "Pat", "sender_mri": PRESENTER,
        "html": "<p>Ann wrote <a href=\"https://contoso-my.sharepoint.com/personal/ann_contoso_com/report.docx\">ann's report</a>.</p>",
        "text": "Ann, see ann_contoso_com and ann@contoso.com and ann.lee. Thanks Ann.",
        "files": [{ "object_url": "https://contoso-my.sharepoint.com/personal/ann_contoso_com/Documents/report.docx",
                    "title": "Ann report", "share_url": "/personal/ann_contoso_com/x" }],
        "preview": "https://example.com/ann"
    }]);
    m.scrub(&mut v, false);
    assert_eq!(
        v[0]["html"],
        "<p>Attendee wrote <a href=\"https://contoso-my.sharepoint.com/personal/ann_contoso_com/report.docx\">Attendee's report</a>.</p>"
    );
    assert_eq!(
        v[0]["text"],
        "Attendee, see ann_contoso_com and ann@contoso.com and ann.lee. Thanks Attendee."
    );
    assert_eq!(
        v[0]["files"][0]["object_url"],
        "https://contoso-my.sharepoint.com/personal/ann_contoso_com/Documents/report.docx"
    );
    assert_eq!(v[0]["files"][0]["share_url"], "/personal/ann_contoso_com/x");
    assert_eq!(v[0]["files"][0]["title"], "Attendee report");
    assert_eq!(v[0]["preview"], "https://example.com/ann");
    // Text that only starts like an address is text (Codex).
    let mut v = json!([{ "sender": "Pat", "sender_mri": PRESENTER,
        "text": "/ Ann joined", "html": "https://contoso.com said Ann was here" }]);
    m.scrub(&mut v, false);
    assert_eq!(v[0]["text"], "/ Attendee joined");
    assert_eq!(v[0]["html"], "https://contoso.com said Attendee was here");
}

#[test]
fn permitted_names_stay_whole_when_a_hidden_name_is_part_of_them() {
    const SMITH: &str = "8:orgid:00000000-0000-0000-0000-0000000000e5";
    let r = vec![
        json!({ "id": ME, "name": "Me Ann", "role": "attendee" }),
        json!({ "id": ANN, "name": "Ann", "role": "attendee", "identity_masked": true }),
        json!({ "id": SMITH, "name": "Ann Smith", "role": "presenter" }),
    ];
    let m = mask_of(true, &r, ME, THREAD, "Attendee", "Attendee (%1)");
    let mut v = json!([
        { "sender": "Ann Smith", "sender_mri": SMITH, "html": "<p>thanks Ann Smith and Ann</p>" },
        { "sender": "Me Ann", "sender_mri": ME, "mine": true, "text": "hello Ann" },
        { "sender": "Ann", "sender_mri": ANN, "text": "hi" },
    ]);
    m.scrub(&mut v, false);
    assert_eq!(v[0]["sender"], "Ann Smith");
    assert_eq!(v[0]["html"], "<p>thanks Ann Smith and Attendee</p>");
    assert_eq!(v[1]["sender"], "Me Ann");
    assert_eq!(v[1]["text"], "hello Attendee");
    assert_eq!(v[2]["sender"], "Attendee");
    let mut list = json!([{ "id": THREAD, "sender": "Ann Smith", "preview": "Ann said hi" }]);
    m.scrub(&mut list, false);
    assert_eq!(list[0]["sender"], "Ann Smith");
    assert_eq!(list[0]["preview"], "Attendee said hi");
}

#[test]
fn search_hits_are_masked_by_their_chat() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    set(mask(true, "attendee"));
    let json = format!(
        r#"{{"key":"k","hits":[{{"thread":"{THREAD}","sender_mri":"{ANN}","sender_name":"Ann Lee","sender_mail":"ann@contoso.com","text":"Ann Lee here"}},{{"thread":"19:other@thread.v2","sender_mri":"{ANN}","sender_name":"Ann Lee"}}],"page":{{"messages":{{"hits":[{{"conversation":"{THREAD}","sender_name":"Someone Else","text":"hi"}}]}}}}}}"#
    );
    let out: Value = serde_json::from_str(&scrub_hits(&json)).unwrap();
    assert_eq!(out["hits"][0]["sender_name"], "Attendee");
    assert_eq!(out["hits"][0]["sender_mail"], "");
    assert_eq!(out["hits"][0]["sender_mri"], token(ANN));
    assert_eq!(out["hits"][0]["text"], "Attendee here");
    // Another chat's hit is as it was.
    assert_eq!(out["hits"][1]["sender_name"], "Ann Lee");
    // A name with no identity beside it, shown only when the roster does.
    assert_eq!(
        out["page"]["messages"]["hits"][0]["sender_name"],
        "Attendee"
    );
    forget();
    assert_eq!(scrub_hits(&json), json);
}

#[test]
fn kept_masks_are_each_accounts_and_outlast_a_restart() {
    let dir = std::env::temp_dir().join(format!("ost-mask-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("meeting-masks.json");
    // No file yet, or one that isn't ours to read: nothing kept.
    assert!(load_kept_known(&path, "a").0.is_empty());
    std::fs::write(&path, b"not json").unwrap();
    assert!(load_kept_known(&path, "a").0.is_empty());
    let _ = std::fs::remove_file(&path);

    let ours = HashMap::from([(THREAD.to_ascii_lowercase(), mask(true, "attendee"))]);
    let theirs = HashMap::from([("19:other@thread.v2".to_string(), mask(true, "attendee"))]);
    save_kept(&path, "a", &ours);
    save_kept(&path, "b", &theirs);
    // Read back as a new start would: each account's own, the other's
    // untouched by its save.
    assert_eq!(load_kept_known(&path, "a").0, ours);
    assert_eq!(load_kept_known(&path, "b").0, theirs);
    assert!(load_kept_known(&path, "c").0.is_empty());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&path).unwrap().permissions().mode();
        assert_eq!(mode & 0o077, 0, "only the user reads the kept masks");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// A load can't overtake a write (Codex, TASK-0901): a mask asked to be
/// written while the writer is held back (a slow disk), then the same
/// account's masks read again (signed out and back in: state() reads them
/// through load_kept_known_now). The read waits for the write and finds the
/// mask; it doesn't read the older file, which the next save would write
/// over the mask for good.
#[test]
fn a_load_waits_for_the_writes_asked_before_it() {
    let dir = std::env::temp_dir().join(format!("ost-mask-flush-load-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("meeting-masks.json");
    let kept = HashMap::from([(THREAD.to_ascii_lowercase(), mask(true, "attendee"))]);
    let held = WRITER_HELD.lock().unwrap_or_else(|e| e.into_inner());
    save_kept_later(path.clone(), "a".into(), kept.clone());
    let (tx, rx) = std::sync::mpsc::channel();
    let at = path.clone();
    let load = std::thread::spawn(move || tx.send(load_kept_known_now(&at, "a").0).unwrap());
    assert!(
        rx.recv_timeout(std::time::Duration::from_millis(300))
            .is_err(),
        "the load waits for the write"
    );
    drop(held);
    let read = rx.recv().unwrap();
    assert_eq!(read, kept);
    load.join().unwrap();
    let _ = std::fs::remove_dir_all(&dir);
}

/// At quit (and before a restart) what is still queued is written: the
/// flush returns once it is on disk; held up past its limit, it returns
/// false rather than keep the process from ending (Codex, TASK-0901).
/// (The second write is asked while the writer is held on the first, so
/// it waits beside the flush: written before the flush answers.)
#[test]
fn the_quit_flush_writes_what_is_queued() {
    let dir = std::env::temp_dir().join(format!("ost-mask-flush-quit-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("meeting-masks.json");
    let first = HashMap::from([("19:first@thread.v2".to_string(), mask(true, "attendee"))]);
    let last = HashMap::from([(THREAD.to_ascii_lowercase(), mask(true, "attendee"))]);
    let held = WRITER_HELD.lock().unwrap_or_else(|e| e.into_inner());
    save_kept_later(path.clone(), "a".into(), first);
    assert!(
        !flush_kept(Some(std::time::Duration::from_millis(100))),
        "held up: not in time, and the wait ends"
    );
    save_kept_later(path.clone(), "a".into(), last.clone());
    drop(held);
    assert!(flush_kept(None));
    // (Read at once: the flush answered after the write, not before.)
    assert_eq!(load_kept_known(&path, "a").0, last);
    let _ = std::fs::remove_dir_all(&dir);
}

/// Changes faster than the disk (a slow disk, a roster churning a
/// masking meeting's people) hold one copy of the masks waiting, not one
/// per change: the newest replaces the one not yet written, and it is the
/// one written (Codex security review, TASK-0901).
#[test]
fn masks_asked_faster_than_the_disk_writes_wait_as_one_copy() {
    let dir = std::env::temp_dir().join(format!("ost-mask-burst-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("meeting-masks.json");
    let kept = |i: usize| HashMap::from([(format!("19:m{i}@thread.v2"), mask(true, "attendee"))]);
    let held = WRITER_HELD.lock().unwrap_or_else(|e| e.into_inner());
    for i in 0..200 {
        save_kept_later(path.clone(), "a".into(), kept(i));
    }
    assert!(
        kept_pending(&path) <= 1,
        "one copy waits, not {}",
        kept_pending(&path)
    );
    drop(held);
    assert!(flush_kept(None));
    assert_eq!(load_kept_known(&path, "a").0, kept(199));
    let _ = std::fs::remove_dir_all(&dir);
}

/// A kept-masks write that panics loses only itself: the writes after it
/// are done, and the writer thread goes on answering who waits for it
/// (flush_kept would otherwise wait for good). What it lost is written
/// with the next change to what is kept (every write is the owner's whole
/// set), not retried before.
#[test]
fn a_kept_masks_write_that_fails_loses_only_itself() {
    let dir = std::env::temp_dir().join(format!("ost-mask-fails-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let (bad, good) = (dir.join("bad.json"), dir.join("good.json"));
    let kept = HashMap::from([(THREAD.to_string(), mask(true, "attendee"))]);
    *PANIC_WRITING.lock().unwrap_or_else(|e| e.into_inner()) = Some(bad.clone());
    let went_on = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        write_kept(vec![
            (bad.clone(), "a".into(), kept.clone()),
            (good.clone(), "a".into(), kept.clone()),
        ]);
    }));
    *PANIC_WRITING.lock().unwrap_or_else(|e| e.into_inner()) = None;
    assert!(
        went_on.is_ok(),
        "the writer goes on after a write that fails"
    );
    assert_eq!(load_kept_known(&good, "a").0, kept, "the write after it");
    assert!(load_kept_known(&bad, "a").0.is_empty());
    save_kept_later(good.clone(), "b".into(), kept.clone());
    assert!(flush_kept(None));
    assert_eq!(load_kept_known(&good, "b").0, kept);
    // The next change to what is kept writes the whole set again, the lost
    // one's meeting included: the file catches up then, not later.
    let mut more = kept.clone();
    more.insert("19:meeting_more@thread.v2".into(), mask(true, "attendee"));
    save_kept_later(bad.clone(), "a".into(), more.clone());
    assert!(flush_kept(None));
    assert_eq!(
        load_kept_known(&bad, "a").0,
        more,
        "the next change writes it"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn of_the_writes_waiting_the_last_per_file_and_owner_goes_in_first_order() {
    let at = |p: &str| std::path::PathBuf::from(p);
    let kept = |t: &str| HashMap::from([(t.to_string(), mask(true, "attendee"))]);
    let writes = vec![
        (at("x"), "a".to_string(), kept("1")),
        (at("x"), "b".to_string(), kept("2")),
        (at("x"), "a".to_string(), kept("3")),
        (at("y"), "a".to_string(), kept("4")),
    ];
    let out = latest_writes(writes.into_iter());
    let got: Vec<(String, String, Vec<String>)> = out
        .into_iter()
        .map(|(p, o, k)| (p.display().to_string(), o, k.into_keys().collect()))
        .collect();
    assert_eq!(
        got,
        vec![
            ("x".into(), "a".into(), vec!["3".to_string()]),
            ("x".into(), "b".into(), vec!["2".to_string()]),
            ("y".into(), "a".into(), vec!["4".to_string()]),
        ]
    );
}

/// The kept masks are written by a thread of their own, never under the
/// call slot (TASK-0901): asked twice, the file ends with the second.
#[test]
fn kept_masks_are_written_off_the_lock_the_last_asked_kept() {
    let dir = std::env::temp_dir().join(format!("ost-mask-later-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("meeting-masks.json");
    let first = HashMap::from([("19:first@thread.v2".to_string(), mask(true, "attendee"))]);
    let last = HashMap::from([(THREAD.to_ascii_lowercase(), mask(true, "attendee"))]);
    save_kept_later(path.clone(), "a".into(), first);
    save_kept_later(path.clone(), "a".into(), last.clone());
    // Read as the app reads it (load_kept_known_now: once the writes asked
    // before are done), not by asking again and again: a plain
    // load_kept_known of a file not written yet puts an empty entry for
    // the account in it, which the writer's file then loses to (the app
    // never reads that way while a write is waiting).
    assert_eq!(load_kept_known_now(&path, "a").0, last);
    let _ = std::fs::remove_dir_all(&dir);
}

/// The start's masks (TASK-0909, Codex security review on #976): known only
/// when read for the account from a file that could be read. A missing file,
/// or one without the account, gets the account's (empty) entry, so the next
/// start knows them; an unreadable one is left as it is and never known.
#[test]
fn the_starts_masks_are_known_only_when_read_for_the_account() {
    let dir =
        std::env::temp_dir().join(format!("ost-mask-start-{}", uuid::Uuid::new_v4().simple()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("meeting-masks.json");
    let ours = HashMap::from([(THREAD.to_ascii_lowercase(), mask(true, "attendee"))]);
    // No file: not known; the account's entry is made.
    assert_eq!(load_kept_known(&path, "a"), (HashMap::new(), false));
    assert_eq!(load_kept_known(&path, "a"), (HashMap::new(), true));
    // Another account's file: not known for this one, then known.
    save_kept(&path, "b", &ours);
    assert_eq!(load_kept_known(&path, "c"), (HashMap::new(), false));
    assert_eq!(load_kept_known(&path, "c"), (HashMap::new(), true));
    assert_eq!(load_kept_known(&path, "b"), (ours.clone(), true));
    // A file that can't be read: never known, and left as it is.
    std::fs::write(&path, b"not json").unwrap();
    assert_eq!(load_kept_known(&path, "b"), (HashMap::new(), false));
    assert_eq!(load_kept_known(&path, "b"), (HashMap::new(), false));
    assert_eq!(std::fs::read(&path).unwrap(), b"not json");
    // The owner taken with them (a start's load_for_start).
    let _ = std::fs::remove_file(&path);
    save_kept(&path, "a", &ours);
    let mut s = State {
        call: None,
        kept: HashMap::new(),
        owner: String::new(),
        known: false,
        bare_before: None,
        lifted: Vec::new(),
        call_names: None,
    };
    own(&mut s, "a".into(), Some(&path));
    assert!(s.known);
    assert_eq!(s.kept, ours);
    let _ = std::fs::remove_dir_all(&dir);
}

/// The start reads what TASK-0901 keeps as the views do after (#976's
/// load_for_start, before the core knows the account): a channel meeting's
/// masking kept under its post (`thread#post`) masks the channel's kept
/// row, so the first frame hides at least what the loaded state does.
#[test]
fn the_start_reads_a_channel_meetings_mask_kept_under_its_post() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    let dir = std::env::temp_dir().join(format!(
        "ost-mask-start-post-{}",
        uuid::Uuid::new_v4().simple()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("meeting-masks.json");
    let key = meeting_key(CHANNEL, POST_A);
    assert!(key.contains('#'), "{key}");
    save_kept(
        &path,
        &canon(ME),
        &HashMap::from([(key, channel_mask(POST_A))]),
    );
    assert!(load_for_start_in(ME, Some(&path)), "known");
    let row =
        json!([{ "id": CHANNEL, "sender": "Ann Lee", "senderMri": ANN, "preview": "Ann Lee: hi" }])
            .to_string();
    let kept_row = crate::backend::kept_start::as_the_views_show(&row, "id", Some("sender"));
    assert!(
        !kept_row.contains("Ann Lee") && !kept_row.contains(ANN),
        "{kept_row}"
    );
    assert!(kept_row.contains(CHANNEL), "{kept_row}");
    // The same as the loaded state's own reading of the channel.
    assert_eq!(kept_row, scrub_by_chat(&row, "id", Some("sender")));
    forget();
    let _ = std::fs::remove_dir_all(&dir);
}

/// What the next start is kept from is what the views show: a masked
/// meeting's chat row and feed item without the hidden person's name, and
/// none of a meeting's while the masks aren't known.
#[test]
fn what_is_kept_is_what_the_views_show() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    set(mask(true, "attendee"));
    STATE.lock().unwrap().known = true;
    let row =
        json!([{ "id": THREAD, "sender": "Ann Lee", "senderMri": ANN, "preview": "Ann Lee: hi" },
        { "id": "19:a@thread.v2", "sender": "Cy", "preview": "hi" }])
        .to_string();
    let item = json!([{ "id": "1", "thread_id": THREAD, "actor_mri": ANN, "actor_name": "Ann Lee", "title": "Ann Lee", "preview": "Ann Lee replied" }])
    .to_string();
    let kept_row = crate::backend::kept_start::as_the_views_show(&row, "id", Some("sender"));
    let kept_item = crate::backend::kept_start::as_the_views_show(&item, "thread_id", None);
    for k in [&kept_row, &kept_item] {
        assert!(!k.contains("Ann Lee") && !k.contains(ANN), "{k}");
        assert!(k.contains(THREAD), "{k}");
    }
    assert!(kept_row.contains("\"Cy\""), "{kept_row}");
    STATE.lock().unwrap().known = false;
    let kept_row = crate::backend::kept_start::as_the_views_show(&row, "id", Some("sender"));
    assert!(
        !kept_row.contains(THREAD) && kept_row.contains("19:a@thread.v2"),
        "{kept_row}"
    );
    forget();
}

/// Restoring a held call drops the other call's meeting capabilities
/// before its thread and roster come back (a meeting's own are restored
/// after, by show_capability): otherwise the outgoing meeting's hidden
/// names would be taken as the restored meeting's, and its chat kept
/// masked for the session.
#[test]
fn a_restored_call_drops_the_other_calls_masking_first() {
    let src = include_str!("call_waiting.rs");
    let start = src.find("fn restore_held_call(").unwrap();
    let body = &src[start..];
    let body = &body[..body.find("\n    }\n").unwrap()];
    let cleared = body.find("set_call_identities_masked(false)").unwrap();
    assert!(cleared < body.find("set_call_thread_id(").unwrap());
    assert!(cleared < body.find("set_call_roster_json(").unwrap());
    assert!(cleared < body.find("set_call_meeting(").unwrap());
    // Not for a 1:1 call alone.
    let before = &body[..cleared];
    let open = before.rfind("if ").map(|i| &before[i..]);
    assert!(
        open.is_none_or(|o| o.matches('{').count() == o.matches('}').count()),
        "the clearing is for every restored call"
    );
}

/// Leaving a meeting for a breakout room (or coming back) clears its
/// roster: a mask made from no roster says nothing about its people or
/// your role, so the one kept for its chat stays (an organizer's chat
/// doesn't turn into an attendee's).
#[test]
fn a_mask_from_no_roster_keeps_the_kept_one() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    let organizer = mask(true, "organizer");
    set(organizer.clone());
    set(mask_of(true, &[], ME, THREAD, "Attendee", "Attendee (%1)"));
    set(mask_of(
        false,
        &[],
        ME,
        "19:meeting_room@thread.v2",
        "Attendee",
        "Attendee (%1)",
    ));
    assert_eq!(for_chat(THREAD), Some(organizer));
    forget();
}

/// The people lists of a meeting chat: each fetch of a chat's members
/// reaches the window through the masking (the main window's
/// show_chat_members, the call's chat members, a window of its own's
/// chatMembers reply). A new fetch fails this until it is masked too.
#[test]
fn every_member_list_fetch_is_masked() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut sites = Vec::new();
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        if !name.ends_with(".rs") || name.ends_with("_tests.rs") {
            continue;
        }
        let src = std::fs::read_to_string(&path).unwrap();
        for (i, line) in src.lines().enumerate() {
            if line.contains("members_with_presence(")
                && !line.contains("fn members_with_presence(")
            {
                sites.push(format!("{name}:{}", i + 1));
            }
        }
    }
    sites.sort();
    let files: Vec<&str> = sites.iter().map(|s| s.split(':').next().unwrap()).collect();
    assert_eq!(
        files,
        [
            "backend_calling.rs",
            "backend_chat.rs",
            "backend_qobject.rs"
        ],
        "a members fetch was added or moved ({sites:?}): mask it (identity_mask::people_json) and list it here"
    );
    let qobject = std::fs::read_to_string(dir.join("backend_qobject.rs")).unwrap();
    assert!(qobject.contains("let members = kind == \"chatMembers\";"));
    assert!(qobject.contains(
        "identity_mask::members_json(identity_mask::for_chat(thread).as_ref(), &answer)"
    ));
    let calling = std::fs::read_to_string(dir.join("backend_calling.rs")).unwrap();
    let chat = std::fs::read_to_string(dir.join("backend_chat.rs")).unwrap();
    // (The call's chat members go through set_call_chat_members_json and
    // the chat's through members_raw: both masked where they're set.)
    assert!(calling.contains("set_call_chat_members_json("));
    assert!(chat.contains("members_raw"));
}

/// A meeting's policy state goes before reset_meeting_view clears its
/// roster or changes the thread (breakout rooms).
#[test]
fn a_meeting_view_reset_drops_the_policy_state_first() {
    let src = include_str!("backend_calling.rs");
    let start = src.find("fn reset_meeting_view(").unwrap();
    let body = &src[start..];
    let body = &body[..body.find("\n    }\n").unwrap()];
    let reset = body.find("reset_meeting_policy_state();").unwrap();
    assert!(reset < body.find("set_call_roster_json(").unwrap());
    assert!(reset < body.find("set_call_thread_id(").unwrap());
    assert_eq!(body.matches("reset_meeting_policy_state();").count(), 1);
}

/// Nobody of a meeting being joined or answered is listed before it has said
/// whether it hides attendee names (Codex on #1131): the views are empty
/// from before its chat's members are read, and show who may be shown once
/// its masking is in force; a call's end, or the next one's start, lets go.
#[test]
fn a_meetings_people_wait_for_its_capability() {
    let src = include_str!("backend_calling.rs");
    let body = |start: &str, end: &str| {
        let f = &src[src.find(start).expect(start)..];
        &f[..f.find(end).unwrap()]
    };
    let awaited = "calling::await_capability(true);";
    for f in ["fn reset_meeting_view(", "fn answer_rung("] {
        let f = body(f, "\n    }\n");
        let reset = f.find("reset_meeting_policy_state();").unwrap();
        let at = f.find(awaited).unwrap();
        assert!(reset < at && at < f.find("load_call_chat_members();").unwrap());
        assert_eq!(f.matches(awaited).count(), 1);
    }
    assert_eq!(src.matches(awaited).count(), 2);
    let shown = body("fn show_capability(", "\n    }\n");
    let masked = shown.find("set_call_identities_masked(").unwrap();
    // (By what still counts of it after lost updates, too: TASK-1221.)
    let remasked = shown.find("calling::remask_call_views();").unwrap();
    assert!(masked < remasked);
    assert!(remasked < shown.find("calling::await_capability(false);").unwrap());
    let reset = body("fn reset_meeting_policy_state(", "\n}\n");
    let forgets = reset.find("calling::forget_awaited();").unwrap();
    assert!(forgets < reset.find("set_call_identities_masked(false)").unwrap());
    // A joined one always says it (default: nobody is hidden), before it
    // shows as connected.
    let joined = body("fn show_joined(", "\n    }\n");
    let said = joined
        .find("\n        self.as_mut().show_capability(v.capability, false);\n")
        .unwrap();
    assert!(said < joined.find("calling::set_call_state(").unwrap());
    assert!(!joined[..said].contains("return"));
    // An answered meeting that names no capability hides nobody.
    let answer = body("fn answer_rung(", "\n    }\n");
    assert!(answer.contains("None => calling::await_capability(false),"));
    // Every list of the call's people goes through it.
    for f in [
        "fn publish_call_people(",
        "fn set_call_chat_members_json(",
        "fn set_call_roster_extras_json(",
        "fn set_call_content_json(",
    ] {
        assert!(body(f, "\n}\n").contains("once_said("), "{f}");
    }

    use crate::backend::{calling, member_names};
    use cxx_qt_lib::QString;
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    let people = r#"[{"name":"Ada"}]"#;
    assert_eq!(calling::once_said(people, "[]"), people);
    calling::await_capability(true);
    assert_eq!(calling::once_said(people, "[]"), "[]");
    calling::await_capability(false);
    assert_eq!(calling::once_said(people, "[]"), people);

    // Over before it said so: what was read of it goes, and a read still
    // out is no longer wanted. With nothing awaited, it all stays.
    let invited = r#"{"thread":"19:meeting_a@thread.v2"}"#;
    for (awaits, kept) in [(false, invited), (true, "{}")] {
        calling::await_capability(awaits);
        calling::set_call_roster_extras_json(QString::from(invited));
        let turn = member_names::CALL.take();
        calling::forget_awaited();
        assert_eq!(calling::call_roster_extras_raw(), kept);
        assert_eq!(member_names::CALL.take() - turn, 1 + u64::from(awaits));
        assert_eq!(calling::once_said(people, "[]"), people);
    }
    calling::set_call_roster_extras_json(QString::from("{}"));
}

/// Yourself alone is a roster: a hidden-name meeting joined while nobody
/// else is there keeps its chat masked after the call (Codex).
#[test]
fn a_meeting_with_only_you_in_it_stays_masked_after_the_call() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    let me_only = vec![json!({ "id": ME, "name": "Me Self", "role": "attendee" })];
    set(mask_of(
        true,
        &me_only,
        ME,
        THREAD,
        "Attendee",
        "Attendee (%1)",
    ));
    set(mask_of(false, &[], ME, "", "Attendee", "Attendee (%1)"));
    let kept = for_chat(THREAD).expect("the meeting's chat stays masked");
    assert!(kept.active && kept.viewer_attendee);
    forget();
}

/// Someone hidden who leaves stays masked: their messages by identity, and
/// their name in what others wrote (Codex).
#[test]
fn a_hidden_person_stays_masked_after_they_leave() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    set(mask(true, "attendee"));
    let without_ann: Vec<Value> = roster("attendee")
        .into_iter()
        .filter(|p| p["id"] != ANN)
        .collect();
    set(mask_of(
        true,
        &without_ann,
        ME,
        THREAD,
        "Attendee",
        "Attendee (%1)",
    ));
    let now = current();
    assert!(now.hidden_names.iter().any(|n| n == "Ann Lee"));
    let mut v = json!([{ "sender_mri": PRESENTER, "sender_name": "Pat Presenter", "text": "Thanks Ann Lee" },
                       { "sender_mri": ANN, "sender_name": "Ann Lee", "text": "bye" }]);
    now.scrub(&mut v, false);
    assert_eq!(v[0]["text"], "Thanks Attendee");
    assert_eq!(v[1]["sender_name"], "Attendee");
    assert_ne!(v[1]["sender_mri"], ANN);
    // And so does the chat kept after the call.
    set(mask_of(false, &[], ME, "", "Attendee", "Attendee (%1)"));
    assert!(
        for_chat(THREAD)
            .unwrap()
            .hidden_names
            .iter()
            .any(|n| n == "Ann Lee")
    );
    forget();
}

/// When a meeting's masking changes, every view of the chats that names
/// people is published again through it, results already loaded among
/// them (Codex): remask_chat_views covers each.
#[test]
fn a_masking_change_republishes_every_chat_view() {
    let src = include_str!("backend_chat.rs");
    let start = src.find("pub(crate) fn remask_chat_views()").unwrap();
    let body = &src[start..];
    let body = &body[..body.find("\n}\n").unwrap()];
    for call in [
        "show_messages(",
        "show_chat_members(",
        "show_activity(",
        "publish_chats(",
        "show_find(",
        "show_search_page(",
        "pinned_banner_json(",
        "show_readers(",
        "refresh_typing(",
        "refresh_thread_windows(",
    ] {
        assert!(
            body.contains(call),
            "remask_chat_views doesn't republish {call}"
        );
    }
}

/// A URL preview's title and description are text: a hidden name in them
/// is masked; its addresses stay as they are (Codex).
#[test]
fn a_url_preview_is_masked_but_its_addresses_kept() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    set(mask(true, "attendee"));
    let mut v = json!([{ "sender_mri": PRESENTER, "sender_name": "Pat Presenter", "text": "see this",
        "url_preview": { "url": "https://contoso.com/ann-lee", "title": "Ann Lee's slides",
                         "description": "Made by Ann Lee", "image_url": "https://contoso.com/Ann Lee.png" } }]);
    current().scrub(&mut v, false);
    let p = &v[0]["url_preview"];
    assert_eq!(p["title"], "Attendee's slides");
    assert_eq!(p["description"], "Made by Attendee");
    assert_eq!(p["url"], "https://contoso.com/ann-lee");
    assert_eq!(p["image_url"], "https://contoso.com/Ann Lee.png");
    forget();
}

// The audit (TASK-0642): every string the backend publishes to QML, and
// every signal, classed as naming a meeting's people or not. A new one
// fails `every_published_string_is_classified` until it is classed; one
// that names people must be set only through the masking (the carriers'
// guard above) and be published again from crate::backend::
// republish_people_views when the masking changes.

/// Properties that can name a meeting's people, each with what publishes
/// it again from republish_people_views.
const PEOPLE: &[(&str, &str)] = &[
    ("messages_json", "show_messages("),
    ("chat_members_json", "show_chat_members("),
    ("calls_json", "shown_calls("),
    ("activity_json", "show_activity("),
    ("chats_json", "publish_chats("),
    ("find_json", "show_find("),
    ("search_page_json", "show_search_page("),
    ("pinned_json", "pinned_banner_json("),
    ("message_readers_json", "show_readers("),
    ("thread_windows_json", "refresh_thread_windows("),
    ("typing_text", "refresh_typing("),
    ("typing_avatar", "refresh_typing("),
    ("typing_avatar_id", "refresh_typing("),
    ("reminders_json", "set_reminders_json("),
    ("call_roster_json", "publish_call_people("),
    ("call_captions_json", "publish_call_people("),
    ("call_transcript_json", "publish_call_people("),
    ("call_chat_members_json", "set_call_chat_members_json("),
    ("call_roster_extras_json", "set_call_roster_extras_json("),
    ("call_lobby_json", "set_call_lobby_json("),
    ("call_content_json", "set_call_content_json("),
    ("chat_live_roster_json", "set_chat_live_roster_json("),
    ("call_recording_tip", "show_recording_indicator("),
    ("call_recording_notice", "show_recording_indicator("),
    ("live_meeting_rosters_json", "meeting_rosters_shown("),
    ("channel_action_result", "set_channel_action_result("),
    ("profile_card_json", "profile_card_shown("),
];

/// Masked from its own data (the service marks whom it masks), so it
/// doesn't change with the masking: the pre-join people.
const MASKED_BY_ITS_DATA: &[&str] = &["prejoin_info_json"];

/// Identities without names, kept in the call window by design (it acts
/// on people by id); their photo, card and chat are refused by id
/// (photo_for, request_profile, load_profile_card), and names come from
/// the masked roster.
const IDS_ONLY: &[&str] = &[
    // (Message ids, each with "edit" or "delete"; TASK-1204.)
    "failed_actions_json",
    "call_speaker_mri",
    "call_speakers_json",
    "call_speaking_json",
    "call_share_mri",
    "call_signing_json",
    "call_video_json",
    "call_compliance_json",
    "call_presenting_json",
    "call_peer_id",
];

/// Properties that name no meeting's people: settings, apps, files, your
/// own state, 1:1 and held calls' peers (not a meeting), a meeting's title
/// and organizers (shown as they are), the organizer-only breakout and
/// attendance views, directory and contact searches (nobody's meeting),
/// and toasts and status lines (fixed text). The meeting views use none of
/// the name caches here (`meeting_views_look_up_no_cached_names`).
const NO_PEOPLE: &[&str] = &[
    "agent_search_json",
    "agent_store_json",
    "app_about_json",
    "app_added_json",
    "app_details_json",
    "app_links_json",
    "app_permissions_json",
    "app_request_json",
    "app_reviews_json",
    "app_similar_json",
    "attach_uploads_json",
    "attendance_json",
    "audio_test_json",
    "buildings_json",
    "calendar_action_from",
    "calendar_json",
    "calendar_windows_json",
    "call_accessibility_json",
    "call_answered_by",
    "call_breakout_all_json",
    "call_breakout_json",
    "call_breakout_room_json",
    "call_breakout_rooms_json",
    "call_captions_language",
    "call_chat_url",
    "call_consult_json",
    "call_controls_json",
    "call_e2ee_numbers",
    "call_end_reason",
    "call_event_json",
    "call_health_json",
    "call_held_call_json",
    "call_held_calls_json",
    "call_held_meeting_json",
    "call_interpreter_json",
    "call_invite_url",
    "call_invites_json",
    "call_language_mismatch",
    "call_lobby_thread",
    "call_meeting_info_json",
    "call_network_strength",
    "call_notes_url",
    "call_options_url",
    "call_park_code",
    "call_peer",
    "call_phone_json",
    "call_privacy_url",
    "call_recap_json",
    "call_recording_state",
    "call_recording_waiting",
    "call_remote_frame",
    "call_share_meeting",
    "call_state",
    "call_stream_json",
    "call_test_report",
    "call_thread_id",
    "call_timer_json",
    "call_toast_json",
    "call_transfer",
    "call_waiting_json",
    "camera",
    "channel_files_json",
    "channel_tab_result",
    "channel_tabs_json",
    "chat_meeting_json",
    "chat_member_counts_json",
    "chat_notes_json",
    "chat_read_to",
    "communities_json",
    "compose_copilot_json",
    "contacts_json",
    "current_chat_id",
    "current_chat_name",
    "custom_emoji_json",
    "custom_emoji_result",
    "ddv_json",
    "device_sign_in_json",
    "downloads_json",
    "drafts_json",
    "drive_filter_people_json",
    "drive_filter_values_json",
    "drive_json",
    "esp_actions_json",
    "find_people_json",
    "folder_limit",
    "folders_json",
    "fun_results_json",
    "global_shortcuts_bound",
    "global_shortcuts_json",
    "goto_affinity_json",
    "goto_people_json",
    "live_meetings_json",
    "meeting_breakout_json",
    "meeting_tabs_json",
    "message_action_usage_json",
    "messages_error",
    "mic_device",
    // Posts' and channels' ids (TASK-1335).
    "missed_channels_json",
    "my_note_json",
    "my_presence_json",
    "my_status_ends",
    "my_work_location",
    "my_work_location_detail",
    "new_chat_people_json",
    "note_people_json",
    "org_name",
    "other_device_call_json",
    "page_link_json",
    // A PDF preview's picture address (PdfPages): a number OST counts up.
    "pages",
    "people_json",
    "people_names_json",
    "people_presence_json",
    "permission_apps_json",
    "personal_refused",
    "prejoin_captcha_json",
    "prejoin_event_json",
    "prejoin_phone_json",
    "premium_json",
    "quick_reactions_json",
    "reaction_prefs_result",
    "recent_reactions_json",
    "recognition_json",
    "renew_page",
    "report_result",
    "restart_status",
    "room_meeting_end",
    "room_name",
    "room_qr",
    "room_remote_json",
    "room_remote_layout",
    "rsvp_flags_json",
    "scheduled_json",
    "search_in_json",
    "settings_error",
    "settings_json",
    "share_state",
    "sign_in_page",
    "source",
    "status_note_result",
    "status_text",
    "status_title",
    "status_title_for",
    "store_json",
    "store_page_json",
    "store_search_json",
    "suggest_json",
    "team_tags_json",
    "teams_json",
    "theme_mode",
    "toast_json",
    "transfer_people_json",
    "typing_chats_json",
    "update_json",
    "user_mail",
    "user_mri",
    "user_name",
    "user_oid",
    "voice_isolation_json",
    "voicemail_json",
    "window_scheduled_json",
    "work_location_policy_json",
];

/// Signals that can name a meeting's people: masked where they're emitted.
const PEOPLE_SIGNALS: &[&str] = &[
    // Suggested replies (one can name someone the meeting hides).
    "smart_replies_ready",
    // An avatar's name looked up by its id (person_name refuses a hidden
    // person's).
    "person_name_ready",
    "chat_bubble",
    // A chat's Shared tab (who shared each item; the name fields' audit).
    "drive_action_done",
    "reaction_users_loaded",
    "screen_control_notice",
    "banner_requested",
    "events_reply",
    "card_invoke_done",
    // A message that couldn't go, back in its box with its quote (0.6.1;
    // shown_quote).
    "compose_returned",
];

/// Signals that name nobody (requests, results, ids, progress).
const NO_PEOPLE_SIGNALS: &[&str] = &[
    // Another account's load: the account before's windows close (#976).
    "account_gone",
    // A refused sign-in: the boxes save before the seal (#976).
    "boxes_save_due",
    "drafts_due",
    "activate_requested",
    "activity_item_requested",
    "app_host_reply",
    "app_link_card_fetched",
    "avatars_app_ready",
    "better_together_changed",
    "better_together_pair_request",
    "bot_messaging_known",
    "breakout_action_done",
    "breakout_return_waiting",
    "breakout_returned",
    "calendar_action_done",
    "call_action_done",
    "call_notes_reply",
    "call_switched",
    "camera_off_for_call_limit",
    // A chat's new name you typed, or that its people changed, or why not:
    // its id, no person.
    "chat_changed_here",
    "chat_left",
    "chat_opened",
    "chat_removed",
    "chat_request_answered",
    "clip_rendered",
    "compose_app_reply",
    "compose_copilot_update",
    "content_inking",
    "ctrl_pressed",
    "delete_failed",
    "draft_arrived",
    "drive_upload_progress",
    // An edit that wasn't saved: its chat's and message's ids (its draft,
    // with its quote, is read through edit_draft_json, masked there).
    "edit_not_saved",
    "editor_critiques",
    "editor_settings_changed",
    "face_capture_result",
    "failed",
    "feedback_requested",
    "flash_requested",
    "global_shortcut",
    "group_call_failed",
    "group_chat_created",
    "group_picture_saved",
    "headset_prejoin_mute",
    "headset_teams_button",
    "headset_transfer_prompt",
    "height_changed",
    // A held message's own id, and "box", "draft" or "" (TASK-1083).
    "held_files_back",
    "held_files_sent",
    "hubble_results",
    // The meeting that asks something first: its link and title.
    "join_checks_asked",
    "loop_host_reply",
    "meeting_action_failed",
    "meeting_copilot_ready",
    "meeting_move_failed",
    // A meeting options save that failed after the call moved on: the
    // meeting's title (TASK-1134).
    "meeting_options_not_saved",
    "meeting_private_chat_created",
    "meeting_reaction",
    // A meeting title that wasn't saved: its thread's id and the title
    // you typed.
    "meeting_topic_not_saved",
    "music_ready",
    "new_chat_answered",
    "new_chat_refused",
    "open_chat_requested",
    "open_chat_window_requested",
    "open_in_teams_requested",
    "photo_ready",
    "prejoin_requested",
    "profile_requested",
    "quick_message_done",
    // Who reacted couldn't be listed in full: a message's id and a
    // reaction's key (the people loaded came in reaction_users_loaded).
    "reaction_users_incomplete",
    "recorded",
    "recording_consent_asked",
    "recording_consent_failed",
    "reminders_requested",
    // The name you typed for a chat and why it wasn't saved.
    "rename_failed",
    "room_add_result",
    "room_join_refused",
    "room_remote_layout_requested",
    "rtt_input_cleared",
    "save_as_requested",
    "setting_failed",
    "setting_saved",
    "share_done",
    "share_point_signed_in",
    "shared_window_moved",
    "stopped",
    "store_reply",
    "suggested_invoke_done",
    "teams_link_requested",
    "tenant_rooms_ready",
    "thumbnail_ready",
    "translation_languages_ready",
    "tray_quit",
    "tray_show",
    "url_preview_fetched",
    "video_backgrounds_ready",
    "video_clip_ready",
    "video_clip_uploaded",
    "video_filters_ready",
    "video_tenant_backgrounds_ready",
    "visible_changed",
    "voice_capture_result",
    "voice_capture_started",
    "web_engine_preloaded",
    "width_changed",
    "work_location_banner",
];

#[test]
fn every_published_string_is_classified() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let (mut props, mut signals) = (Vec::new(), Vec::new());
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        if !name.ends_with(".rs") || name.ends_with("_tests.rs") {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        for part in text.split("#[qproperty(QString, ").skip(1) {
            props.push(part.split([')', ',']).next().unwrap().trim().to_string());
        }
        let lines: Vec<&str> = text.lines().collect();
        for (i, line) in lines.iter().enumerate() {
            if line.trim() != "#[qsignal]" {
                continue;
            }
            let decl = lines[i + 1..].iter().find(|l| l.contains("fn ")).unwrap();
            let f = decl.split("fn ").nth(1).unwrap();
            signals.push(f.split('(').next().unwrap().trim().to_string());
        }
    }
    let classed = |p: &str| {
        PEOPLE.iter().any(|(q, _)| *q == p)
            || MASKED_BY_ITS_DATA.contains(&p)
            || IDS_ONLY.contains(&p)
            || NO_PEOPLE.contains(&p)
    };
    let unclassed: Vec<&String> = props.iter().filter(|p| !classed(p)).collect();
    assert!(
        unclassed.is_empty(),
        "class these properties (PEOPLE or NO_PEOPLE): {unclassed:?}"
    );
    let unclassed: Vec<&String> = signals
        .iter()
        .filter(|s| {
            !PEOPLE_SIGNALS.contains(&s.as_str()) && !NO_PEOPLE_SIGNALS.contains(&s.as_str())
        })
        .collect();
    assert!(unclassed.is_empty(), "class these signals: {unclassed:?}");
    // (And nothing classed that is gone.)
    for &(p, _) in PEOPLE {
        assert!(props.iter().any(|q| q == p), "{p} is gone");
    }
}

/// The body of the function starting at `start` in `src` (up to its
/// closing brace at the start of a line).
fn body(src: &str, start: &str) -> String {
    let s = &src[src.find(start).unwrap_or_else(|| panic!("no {start}"))..];
    s[..s.find("\n}\n").unwrap()].to_string()
}

/// Every property that names people is published again when the masking
/// changes: its publisher is reached from crate::backend::
/// republish_people_views (its own body, the call's and the chats').
#[test]
fn every_people_view_is_republished_from_the_one_list() {
    let backend = include_str!("backend.rs");
    let calling = include_str!("backend_calling.rs");
    let chat = include_str!("backend_chat.rs");
    let top = body(backend, "pub(crate) fn republish_people_views()");
    assert!(
        top.contains("calling::republish_call_views()")
            && top.contains("chat::remask_chat_views()")
    );
    let all = top
        + &body(calling, "pub(crate) fn republish_call_views()")
        + &body(chat, "pub(crate) fn remask_chat_views()");
    for &(p, publisher) in PEOPLE {
        assert!(
            all.contains(publisher),
            "{p}: {publisher} isn't reached from republish_people_views"
        );
    }
    // The masking's only trigger for it.
    assert!(
        body(calling, "pub(crate) fn remask_call_views()")
            .contains("crate::backend::republish_people_views()")
    );
}

/// The meeting views look up no name or photo in a cache by MRI that the
/// masking doesn't reach: the people name caches (peopleNamesJson,
/// resolveNames) and the directory and contact lists aren't read there;
/// their photos and cards go through photo_for, request_profile and
/// load_profile_card, which refuse a hidden person.
#[test]
fn meeting_views_look_up_no_cached_names() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("qml");
    let views = [
        "CallWindow.qml",
        "MeetingTile.qml",
        "PeoplePane.qml",
        "CaptionsWindow.qml",
        "TranscriptPane.qml",
        "VideoTileMenu.qml",
        "PreJoin.qml",
        "BreakoutRoomsPane.qml",
        "ChatBubble.qml",
        "Conversation.qml",
        "MessageHost.qml",
    ];
    for v in views {
        let text = std::fs::read_to_string(dir.join(v)).unwrap();
        for cache in [
            "peopleNamesJson",
            "resolveNames(",
            "contactsJson",
            "findPeopleJson",
            "gotoPeopleJson",
            "newChatPeopleJson",
            "notePeopleJson",
        ] {
            assert!(
                !text.contains(cache),
                "{v} reads {cache}: a hidden person could be named through it"
            );
        }
    }
}

/// What is sent or saved about a message is built in the backend from the
/// stored message, by its id, never from what a masked view hands back
/// (Codex): no invokable takes a message, a quote, an author or a sender
/// as QML has it, but copy_message_link, whose label goes only to your
/// clipboard (as the view shows it, masked). Reply with quote and removing
/// a link preview take the message's id.
#[test]
fn nothing_sent_or_saved_takes_a_masked_view() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut offending = Vec::new();
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        if !name.ends_with(".rs") || name.ends_with("_tests.rs") {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        for (i, line) in lines.iter().enumerate() {
            if line.trim() != "#[qinvokable]" {
                continue;
            }
            // The declaration, up to its closing parenthesis.
            let decl: String = lines[i + 1..]
                .iter()
                .take_while(|l| !l.trim_start().starts_with("#["))
                .copied()
                .collect::<Vec<_>>()
                .join(" ");
            let decl = decl.split(';').next().unwrap_or_default();
            let Some(fname) = decl.split("fn ").nth(1).and_then(|f| f.split('(').next()) else {
                continue;
            };
            let params = decl.split_once('(').map(|(_, p)| p).unwrap_or_default();
            let names: Vec<&str> = params
                .split(',')
                .filter_map(|p| p.split(':').next())
                .map(str::trim)
                .collect();
            // (A compose box's quote_json is only ever read through
            // quote_from_view, below.)
            let shaped = |p: &str| {
                matches!(p, "message_json" | "msg_json" | "messages_json")
                    || p.starts_with("sender")
                    || p.starts_with("author")
            };
            if names.iter().any(|p| shaped(p)) && fname.trim() != "copy_message_link" {
                offending.push(format!("{name}: {}", fname.trim()));
            }
        }
    }
    assert!(
        offending.is_empty(),
        "these take a message as the view shows it; take its id and build from stored_message: {offending:?}"
    );
    let chat = include_str!("backend_chat.rs");
    assert!(
        chat.contains("fn set_reply_quote(self: Pin<&mut ChatBackend>, message_id: &QString);")
    );
    assert!(
        chat.contains("fn remove_url_preview(self: Pin<&mut ChatBackend>, message_id: &QString);")
    );
    let quote = &chat[chat.find("pub fn set_reply_quote(").unwrap()..];
    assert!(
        quote[..quote.find("\n    }\n").unwrap()]
            .contains("self.stored_message(&self.rust().current_chat_id.to_string(), &id)")
    );
    // Every quote a compose box hands back is rebuilt from the stored
    // message by its id: read in one place only.
    assert_eq!(
        chat.matches("serde_json::from_str(&quote_json.to_string())")
            .count(),
        1
    );
    let rebuild = &chat[chat.find("pub(super) fn quote_from_view(").unwrap()..];
    let rebuild = &rebuild[..rebuild.find("\n    }\n").unwrap()];
    assert!(rebuild.contains("serde_json::from_str(&quote_json.to_string())"));
    assert!(rebuild.contains("self.stored_message(chat, &view.message_id)"));
    assert!(!chat.contains("quote: quote_json.to_string()"));
}

/// Your own message's edit source isn't masked: an edit starts from it
/// and is saved for everyone (Codex); what is shown of it is.
#[test]
fn your_own_messages_edit_source_stays_as_you_wrote_it() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    set(mask(true, "attendee"));
    let mut v = json!([{ "sender_mri": ME, "sender_name": "Me Self", "mine": true,
        "html": "<p>Thanks Ann Lee</p>", "edit_html": "Thanks Ann Lee" },
        { "sender_mri": PRESENTER, "sender_name": "Pat Presenter",
        "html": "<p>Hi Ann Lee</p>", "edit_html": "Hi Ann Lee" }]);
    current().scrub(&mut v, false);
    assert_eq!(v[0]["html"], "<p>Thanks Attendee</p>");
    assert_eq!(v[0]["edit_html"], "Thanks Ann Lee");
    // (Someone else's isn't yours to edit: masked like the rest.)
    assert_eq!(v[1]["edit_html"], "Hi Attendee");
    forget();
}

/// A hidden name split by markup or written with entities is masked in
/// the text as shown: "Ann&nbsp;Lee", and a mention per word (Codex).
#[test]
fn a_hidden_name_across_tags_and_entities_is_masked() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    set(mask(true, "attendee"));
    let mut v = json!([{ "sender_mri": PRESENTER, "sender_name": "Pat Presenter",
        "html": "<p>Thanks Ann&nbsp;Lee and <span itemtype=\"http://schema.skype.com/Mention\">Ann</span>&nbsp;<span itemtype=\"http://schema.skype.com/Mention\">Lee</span>, see <a href=\"https://contoso.com/ann-lee\">this</a></p>" }]);
    current().scrub(&mut v, false);
    let html = v[0]["html"].as_str().unwrap();
    // (The shown text: tags left out; the link's address keeps its name.)
    let shown: String = html
        .split('<')
        .map(|p| p.split_once('>').map_or(p, |(_, t)| t))
        .collect();
    assert!(!shown.contains("Ann") && !shown.contains("Lee"), "{html}");
    assert!(html.contains("Thanks Attendee and "), "{html}");
    assert!(
        html.contains("href=\"https://contoso.com/ann-lee\""),
        "{html}"
    );
    // Any character reference, numeric or named, and a character drawn as
    // nothing inside the name (Codex).
    for written in [
        "A&#110;n Lee",
        "&#x41;nn&#32;Lee",
        "&#65nn L&#101;e",
        "An&shy;n Lee",
        "Ann\u{200b} Lee",
        "<b>A</b>&#x6e;&#X6E;&nbsp;Lee",
    ] {
        let mut v = json!([{ "sender_mri": PRESENTER, "sender_name": "Pat Presenter",
            "html": format!("<p>Thanks {written}!</p>") }]);
        current().scrub(&mut v, false);
        let html = v[0]["html"].as_str().unwrap();
        let shown: String = html
            .split('<')
            .map(|p| p.split_once('>').map_or(p, |(_, t)| t))
            .collect();
        assert!(shown.starts_with("Thanks Attendee"), "{written}: {html}");
        assert!(
            !shown.contains("Lee") && !shown.contains("&#"),
            "{written}: {html}"
        );
    }
    forget();
}

/// A move between meetings that falls back to the meeting it left shows
/// that meeting's compliance recorders again (reset_meeting_view cleared
/// them; Codex): the undo keeps them and both ways back restore them.
#[test]
fn a_failed_room_move_keeps_the_meetings_recorders() {
    let calling = include_str!("backend_calling.rs");
    assert!(calling.contains("compliance_json: calling::call_compliance_json().clone(),"));
    assert_eq!(
        calling
            .matches("calling::set_call_compliance_json(back.compliance_json.clone());")
            .count(),
        2
    );
}

/// A profile card open or loading for someone a meeting then hides shows
/// only that their identity is hidden, and so does its answer when it
/// comes in after (Codex).
#[test]
fn a_profile_card_goes_when_its_person_becomes_hidden() {
    use crate::backend::{PROFILE_CARD_GENERATION, profile_card_answer, profile_card_shown};
    use std::sync::atomic::Ordering;
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    let open =
        json!({ "id": "a1", "for": ANN, "displayName": "Ann Lee", "mail": "ann@contoso.com" })
            .to_string();
    assert_eq!(profile_card_shown(&open), None);
    set(mask(true, "attendee"));
    let shown: Value = serde_json::from_str(&profile_card_shown(&open).unwrap()).unwrap();
    assert_eq!(shown, json!({ "id": "", "for": ANN, "masked": true }));
    let loading = json!({ "id": "a1", "for": ANN, "loading": true }).to_string();
    assert!(profile_card_shown(&loading).is_some());
    // Already the hidden card, or someone not hidden: as it is.
    assert_eq!(profile_card_shown(&shown.to_string()), None);
    let pat = json!({ "id": "c3", "for": PRESENTER, "displayName": "Pat Presenter" }).to_string();
    assert_eq!(profile_card_shown(&pat), None);
    // The answer to a card asked for before the masking began (other
    // tests move the shared generation: asked again until it's current).
    let answer = (0..100)
        .find_map(|_| {
            let g = PROFILE_CARD_GENERATION.load(Ordering::SeqCst);
            profile_card_answer(Ok(json!({ "displayName": "Ann Lee" })), "a1", ANN, g)
        })
        .unwrap();
    assert_eq!(answer, json!({ "id": "", "for": ANN, "masked": true }));
    forget();
}

/// The activity feed and Read by are kept as fetched and published from
/// that, masked as their meeting allows when shown: a masking change
/// republishes them either way (someone promoted sees them unmasked), and
/// a Read by fetched before the masking began is masked when it arrives
/// (Codex).
#[test]
fn activity_and_readers_are_published_from_what_was_fetched() {
    let src = include_str!("backend_chat.rs");
    assert!(
        !src.contains("rust().activity_json"),
        "the activity is edited from activity_raw, never from its masked view"
    );
    let start = src.find("pub(crate) fn remask_chat_views()").unwrap();
    let body = &src[start..];
    let body = &body[..body.find("\n}\n").unwrap()];
    assert!(body.contains("rust().activity_raw") && body.contains("rust().readers_raw"));
    // Read by is masked in the Qt thread, through show_readers only.
    assert_eq!(src.matches("set_message_readers_json(").count(), 1);
    assert!(src.contains("qt.queue(move |mut this| this.as_mut().show_readers("));
}

/// A recording notice still showing names whom the policy records as the
/// roster names them now, so a masking change renames them there too
/// (Codex): the started notice keeps no text of its own.
#[test]
fn the_recording_notice_names_people_as_the_roster_does_now() {
    let qml = include_str!("../qml/CallWindow.qml");
    assert!(qml.contains("text: win.complianceAlertText"));
    assert!(qml.contains("complianceAlert.started ? (compliance ? complianceText(compliance)"));
    assert!(!qml.contains("text: complianceText(compliance) }"));
}

/// A card's action and input values go to the bot as the bot sent them,
/// not as the masked view shows them (Codex). The values a card sends but
/// never draws (an action's data, choice values, a toggle's values) aren't
/// masked, so two hidden people's choices stay distinct; the action QML
/// hands back is matched whole to the stored message's own; an input's
/// shown default maps back only through that input, and free text that
/// reads like the mask is left as typed.
#[test]
fn card_actions_go_as_the_bot_sent_them() {
    use crate::backend::chat::{card_pairs, card_restored};
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    set(mask(true, "attendee"));
    let raw = json!([{ "id": "1", "sender_mri": "28:bot", "cards": [{ "content": {
        "type": "AdaptiveCard",
        "body": [{ "type": "Input.ChoiceSet", "id": "who", "isMultiSelect": true, "choices": [
            { "title": "Ann Lee", "value": ANN }, { "title": "Pat Presenter", "value": PRESENTER },
            { "title": "Bob Ray", "value": BOB } ] },
            { "type": "Input.ChoiceSet", "id": "byname", "choices": [
            { "title": "Ann Lee", "value": "Ann Lee" }, { "title": "Bob Ray", "value": "Bob Ray" } ] },
            { "type": "Input.Toggle", "id": "tell", "title": "Tell Ann Lee", "value": "Ann Lee", "valueOn": "Ann Lee", "valueOff": BOB },
            { "type": "Input.Text", "id": "note", "value": "for Ann Lee" }],
        "actions": [{ "type": "Action.Submit", "title": "Assign to Ann Lee",
            "data": { "assignee": ANN, "note": "for Ann Lee" } }] } }] }]);
    let masked: Value = serde_json::from_str(&scrub_chat_json(THREAD, &raw.to_string())).unwrap();
    let shown = &masked[0]["cards"][0]["content"];
    // What is drawn is masked; what is only sent is as the bot sent it.
    assert_eq!(shown["actions"][0]["title"], "Assign to Attendee");
    assert_eq!(shown["body"][0]["choices"][0]["title"], "Attendee");
    assert_eq!(shown["body"][2]["title"], "Tell Attendee");
    assert_eq!(shown["body"][3]["value"], "for Attendee");
    assert_eq!(
        shown["actions"][0]["data"],
        raw[0]["cards"][0]["content"]["actions"][0]["data"]
    );
    assert_eq!(shown["body"][0]["choices"][0]["value"], ANN);
    assert_eq!(shown["body"][1]["choices"][1]["value"], "Bob Ray");
    assert_eq!(shown["body"][2]["valueOn"], "Ann Lee");
    // (A toggle's own value too: its checked state compares it to valueOn.)
    assert_eq!(shown["body"][2]["value"], shown["body"][2]["valueOn"]);
    let pairs = card_pairs(&raw[0], &masked[0]);
    let (action, inputs) = card_restored(
        &pairs,
        shown["actions"][0].clone(),
        json!({ "who": format!("{ANN},{PRESENTER}"), "byname": "Bob Ray",
                "note": "for Attendee", "typed": "Attendee" }),
    );
    assert_eq!(action, raw[0]["cards"][0]["content"]["actions"][0]);
    assert_eq!(inputs["who"], format!("{ANN},{PRESENTER}"));
    // The second hidden person's choice stays theirs.
    assert_eq!(inputs["byname"], "Bob Ray");
    // The default left as shown maps back; free text stays as typed.
    assert_eq!(inputs["note"], "for Ann Lee");
    assert_eq!(inputs["typed"], "Attendee");
    // An action that isn't in the stored card goes as given.
    let other = json!({ "type": "Action.Execute", "verb": "refresh" });
    assert_eq!(card_restored(&pairs, other.clone(), json!({})).0, other);
    // A suggested action's value, kept as its JSON text, is matched as
    // that text (suggested_invoke reads it after; Codex).
    let raw = json!([{ "id": "2", "sender_mri": "28:bot", "suggested": [{ "title": "Assign", "kind": "invoke", "name": "assign",
        "value": "{\"assignee\":\"Ann Lee\"}" }] }]);
    let masked: Value = serde_json::from_str(&scrub_chat_json(THREAD, &raw.to_string())).unwrap();
    let shown = masked[0]["suggested"][0]["value"].clone();
    assert!(!shown.as_str().unwrap().contains("Ann Lee"));
    let pairs = card_pairs(&raw[0], &masked[0]);
    assert_eq!(
        card_restored(&pairs, shown, json!({})).0,
        raw[0]["suggested"][0]["value"]
    );
    forget();
}

/// Every invokable that sends a card action or a suggested action's value
/// rebuilds it from the stored message first (Codex).
#[test]
fn card_invokes_send_what_the_bot_sent() {
    let src = include_str!("backend_chat.rs");
    for f in ["pub fn card_invoke(", "pub fn suggested_invoke("] {
        let at = src.find(f).unwrap();
        let body = &src[at..];
        let body = &body[..body.find("\n    }\n").unwrap()];
        assert!(
            body.contains("self.card_from_store("),
            "{f} sends the view's card"
        );
    }
}

/// The Live meetings dialog's people are masked as they are published, in
/// the Qt thread, by the masking in force then: a roster queued before a
/// masking change can't show the people it hides now (Codex).
#[test]
fn live_meeting_rosters_are_masked_as_published() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    let raw = json!({ THREAD: [{ "id": ANN, "name": "Ann Lee" }, { "id": PRESENTER, "name": "Pat Presenter" }] })
        .to_string();
    // Queued before the meeting hid names, published after.
    set(mask(true, "attendee"));
    let shown = crate::backend::meeting_rosters_shown(&raw);
    assert!(
        !shown.contains("Ann Lee") && !shown.contains(ANN),
        "{shown}"
    );
    assert!(shown.contains("Pat Presenter"));
    forget();
    assert!(crate::backend::meeting_rosters_shown(&raw).contains("Ann Lee"));
    assert_eq!(crate::backend::meeting_rosters_shown("nonsense"), "{}");
    // Every publisher masks in its Qt callback, never before queuing.
    for (file, src) in [
        ("backend.rs", include_str!("backend.rs")),
        ("backend_calendar.rs", include_str!("backend_calendar.rs")),
    ] {
        for (at, _) in src.match_indices("set_live_meeting_rosters_json(") {
            let before = &src[at.saturating_sub(260)..at];
            if before.contains("fn ")
                || before.ends_with("#[qproperty(QString, live_meeting_rosters_json)]")
            {
                continue;
            }
            let queued = before.rfind(".queue(move |").expect(file);
            let call = &src[at..at + 120];
            assert!(
                before[queued..].contains("meeting_rosters_shown(&out)")
                    || call.contains("meeting_rosters_shown(&out)"),
                "{file}: {call}"
            );
        }
    }
    let src = include_str!("backend.rs");
    let at = src.find("fn meeting_rosters_json(").unwrap();
    let body = &src[at..];
    let body = &body[..body.find("\n}\n").unwrap()];
    assert!(
        !body.contains("identity_mask::"),
        "masked before it's queued"
    );
}

/// A card the bot replaced is restored from the version the view shows:
/// an input both versions have maps back to the shown one's value, not to
/// an earlier version's (two hidden names both drawn "Attendee"; Codex).
#[test]
fn card_inputs_come_back_from_the_version_shown() {
    use crate::backend::chat::{card_pairs, card_restored};
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    let mut people = roster("attendee");
    people.push(
        json!({ "id": GONE, "name": "Bo Smith", "role": "attendee", "identity_masked": true }),
    );
    set(mask_of(
        true,
        &people,
        ME,
        THREAD,
        "Attendee",
        "Attendee (%1)",
    ));
    let card = |who: &str| {
        json!({ "kind": "card", "card": { "type": "AdaptiveCard",
            "body": [{ "type": "Input.Text", "id": "assignee", "value": who }],
            "actions": [{ "type": "Action.Submit", "title": "Save" }] } })
    };
    let (first, second) = (card("Ann Lee"), card("Bo Smith"));
    let masked = |v: &Value| -> Value {
        serde_json::from_str(&scrub_chat_json(THREAD, &v.to_string())).unwrap()
    };
    assert_eq!(masked(&first), masked(&second), "both drawn the same");
    let untouched = json!({ "assignee": "Attendee" });
    let action = masked(&second)["card"]["actions"][0].clone();
    // The shown version alone: its own hidden name.
    let shown = card_pairs(&second, &masked(&second));
    assert_eq!(
        card_restored(&shown, action.clone(), untouched.clone()).1["assignee"],
        "Bo Smith"
    );
    // (Every version, the first first, would send the first one's.)
    let mut all = card_pairs(&first, &masked(&first));
    all.extend(shown);
    assert_eq!(
        card_restored(&all, action, untouched).1["assignee"],
        "Ann Lee"
    );
    forget();
    // The backend keeps the version each view shows, takes inputs from it
    // alone, and lets it go when the masking changes (as QML does).
    let src = include_str!("backend_chat.rs");
    let at = src.find("pub fn card_invoke(").unwrap();
    let invoke = &src[at..at + 9000];
    assert!(invoke.contains("let shown_key = card_shown_key(&op);"));
    assert!(invoke.contains("self.card_from_store(&target, Some(&shown_key), action, inputs)"));
    assert!(
        invoke.contains(".card_shown\n                        .insert(shown_key, value.clone())")
    );
    let at = src.find("    fn card_from_store(").unwrap();
    let body = &src[at..at + 2500];
    assert!(body.contains("return card_restored(&reply_pairs(reply), action, inputs);"));
    let at = src.find("pub(crate) fn remask_chat_views()").unwrap();
    let remask = &src[at..];
    let remask = &remask[..remask.find("\n}\n").unwrap()];
    assert!(remask.contains("card_shown.clear()"));
    // (The cards' actions live in BotCardActions, every view's: Conversation,
    // posts, Discover.)
    let qml = include_str!("../qml/BotCardActions.qml");
    let at = qml.find("function onMaskingGenerationChanged()").unwrap();
    assert!(qml[at..at + 300].contains("root.cardOverrides = ({})"));
    assert!(qml.contains("if (req && req.seq <= root.maskedBefore) return"));
}

/// The main meeting a breakout room returns to through its lobby keeps the
/// recorders' changes sent while we wait, as a preheated call does, so the
/// call let in shows them (Codex): every event of the waiting call goes
/// through note_compliance before admission.
#[test]
fn a_lobby_return_keeps_the_recorders_changes() {
    assert!(
        include_str!("backend.rs")
            .contains("tagged_call_logic::lobby_return_event(&mut slot, &tag, json)")
    );
    let src = include_str!("tagged_call_logic.rs");
    let at = src.find("let (pending, _, _) = slot").unwrap();
    let branch = &src[at..];
    let branch = &branch[..branch.find("lobby_admission(json)").unwrap()];
    assert!(branch.contains("pending.note_compliance(&v)"));
}

/// What is rebuilt from a stored message is looked up in its own chat only
/// (the open chat's messages when it is the open one, else that chat's
/// timeline): ids are arrival times, not unique across chats (Codex).
#[test]
fn stored_messages_are_looked_up_in_their_own_chat() {
    let src = include_str!("backend_chat.rs");
    let at = src.find("fn chat_messages(").unwrap();
    let body = &src[at..];
    let body = &body[..body.find("\n    }\n").unwrap()];
    assert!(body.contains("current_chat_id.to_string() == chat"));
    assert!(body.contains("self.chat_timeline_keys(chat)"));
    assert!(
        !body.contains(".values()"),
        "chat_messages searches every chat"
    );
    let at = src.find("fn chat_timeline_keys(").unwrap();
    let keys = &src[at..];
    let keys = &keys[..keys.find("\n    }\n").unwrap()];
    assert!(
        keys.contains("format!(\"win:{chat}\")"),
        "a pop-out's timeline"
    );
    // A card's own inputs are found in the same timelines, a pop-out's
    // included (Codex).
    let at = src.find("    fn card_from_store(").unwrap();
    let body = &src[at..];
    let body = &body[..body.find("\n    }\n").unwrap()];
    assert!(body.contains("self.chat_timeline_keys(chat)"));
    assert!(!body.contains("timelines.get(chat)"));
    let at = src.find("pub(super) fn stored_message(").unwrap();
    assert!(src[at..at + 300].contains("self.chat_messages(chat)"));
    // Every quote rebuild names its chat.
    assert!(!src.contains("quote_from_view(quote_json)"));
}

/// Immersive Reader copies a message's sender and text: a masking change
/// closes it and drops a launch still waiting for its token, so it never
/// shows or opens names from before (Codex).
#[test]
fn immersive_reader_lets_go_when_the_masking_changes() {
    let host = include_str!("../qml/MessageHost.qml");
    let at = host.find("onMaskingGenerationChanged: {").unwrap();
    let handler = &host[at..];
    let handler = &handler[..handler.find("\n    }\n").unwrap()];
    assert!(handler.contains("immersiveReaderObj.invalidate()"));
    let reader = include_str!("../qml/ImmersiveReader.qml");
    assert!(reader.contains("function invalidate()"));
    assert!(reader.contains("root.state_ !== \"token\") return"));
}

/// More views rebuilt from what was fetched, or let go, when the masking
/// changes or begins mid-request (Codex): Find and search pages append to
/// the results as fetched; a group banner is masked as it is shown (its
/// sender's short name is looked up first); Remove preview finds the
/// message in the chat it shows in; a quote whose source isn't loaded is
/// kept as the stored reply quotes it; a pending quote and an open recap
/// follow the masking.
#[test]
fn more_views_follow_the_masking() {
    let src = include_str!("backend_chat.rs");
    assert!(!src.contains("rust().find_json") && !src.contains("rust().search_page_json"));
    let at = src
        .find("let short = sender_short_name(&mri, &display).await;")
        .unwrap();
    assert!(
        src[at..at + 1200]
            .contains("identity_mask::person_in_chat(&conv, &raw_mri, &display, &preview)")
    );
    let at = src.find("pub fn remove_url_preview(").unwrap();
    assert!(src[at..at + 900].contains("self.chat_of(&id)"));
    let at = src.find("pub(super) fn quote_from_view(").unwrap();
    assert!(
        src[at..at + 1600]
            .contains(".find_map(|m| m.quote.filter(|q| q.message_id == view.message_id))")
    );
    let qml = include_str!("../qml/Conversation.qml");
    let at = qml.find("function onMaskingGenerationChanged()").unwrap();
    let handler = &qml[at..at + 900];
    assert!(handler.contains("root.quoting") && handler.contains("reloadForMasking()"));
    // Every recap window open, not only the last one (Codex).
    assert!(handler.contains("for (const w of root.recapWindows)"));
    let at = qml.find("function keepRecapWindow(w)").unwrap();
    assert!(qml[at..at + 400].contains("w.closing.connect("));
    assert_eq!(qml.matches("root.keepRecapWindow(w)").count(), 2);
    assert_eq!(qml.matches("recapWindow().createObject(").count(), 2);
    let recap = include_str!("../qml/RecapWindow.qml");
    let at = recap.find("function reloadForMasking()").unwrap();
    let reload = &recap[at..];
    let reload = &reload[..reload.find("\n    }\n").unwrap()];
    // Its custom summary too (Codex).
    assert!(reload.contains("win.summarize(win.summaryKey, win.summaryOdb)"));
}

/// A body without tags is matched as it is drawn too: a no-break space, a
/// character reference, a character drawn as nothing or white space drawn
/// as one space inside a hidden name (Codex).
#[test]
fn a_hidden_name_in_a_body_without_tags_is_masked() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    set(mask(true, "attendee"));
    for written in [
        "Thanks Ann\u{a0}Lee",
        "Thanks Ann&nbsp;Lee",
        "Thanks An\u{ad}n Lee",
        "Thanks A&#110;n Lee",
        // White space drawn as one space (Codex security review), and a
        // lone "<" that is text, not a tag.
        "Thanks Ann  Lee",
        "Thanks Ann\tLee",
        "Thanks Ann\nLee",
        "Thanks Ann \r\n Lee",
        "Thanks Ann\u{2003}Lee",
        "Thanks Ann  Lee <3",
        "Thanks Ann&nbsp;Lee <3",
    ] {
        let mut v =
            json!([{ "sender_mri": PRESENTER, "sender_name": "Pat Presenter", "text": written }]);
        current().scrub(&mut v, false);
        let text = v[0]["text"].as_str().unwrap();
        assert!(text.starts_with("Thanks Attendee"), "{written:?}: {text:?}");
        assert!(!text.contains("Lee"), "{written:?}: {text:?}");
    }
    forget();
}

/// Four more from Codex: a bot's answers shown under its cards go when the
/// masking changes; an edit resolves its quote in the chat the edited
/// message shows in; a participant-list answer is published only into the
/// call it was asked for.
#[test]
fn edits_card_answers_and_late_recorder_answers_follow_their_own_view() {
    let qml = include_str!("../qml/BotCardActions.qml");
    let at = qml.find("function onMaskingGenerationChanged()").unwrap();
    assert!(qml[at..at + 300].contains("root.cardFooters = ({})"));
    let chat = include_str!("backend_chat.rs");
    assert_eq!(
        chat.matches("self.quote_from_view(&self.chat_of(&message_id.to_string()), quote_json)")
            .count(),
        2
    );
    let backend = include_str!("backend.rs");
    assert!(backend.contains("publish_compliance_then(&qt, found, Some(generation), move || {"));
    let at = backend.find("fn publish_compliance_then(").unwrap();
    assert!(backend[at..at + 900].contains("g != call_generation()"));
}

/// Forwarding checks a meeting chat's messages wherever they show, a
/// pop-out's included, so a permitted message still forwards (Codex).
#[test]
fn forwarding_reads_the_chat_where_it_shows() {
    let src = include_str!("backend_chat.rs");
    let at = src.find("pub(super) fn forward_ids(").unwrap();
    let body = &src[at..at + 1500];
    assert!(body.contains("let kept = self.chat_messages(&source);"));
}

/// The masking generation is bumped last, after every view (the windows'
/// too) is published again, so QML's handlers rebuild from masked views
/// (Codex).
#[test]
fn the_masking_generation_changes_after_every_view() {
    let src = include_str!("backend_chat.rs");
    let at = src.find("pub(crate) fn remask_chat_views()").unwrap();
    let body = &src[at..];
    let body = &body[..body.find("\n}\n").unwrap()];
    let bump = body.find("set_masking_generation(").unwrap();
    for later_than in [
        "refresh_thread_windows()",
        "refresh_typing()",
        "show_messages(",
        "publish_chats()",
    ] {
        assert!(
            body.find(later_than).unwrap() < bump,
            "{later_than} after the bump"
        );
    }
}

/// A recorder named in reduced form is asked about in an answered call too,
/// not only in a placed one (Codex).
#[test]
fn an_answered_call_asks_about_a_reduced_recorder_too() {
    let src = include_str!("backend.rs");
    let at = src.find("async fn fetch_compliance_of(").unwrap();
    let body = &src[at..];
    let body = &body[..body.find("\n}\n").unwrap()];
    assert!(body.contains("match compliance_lookup_logic::list_request(&slot, &auth) {"));
    let logic = include_str!("compliance_lookup_logic.rs");
    let request = &logic[logic.find("fn list_request(").unwrap()..];
    let request = &request[..request.find("\n}\n").unwrap()];
    assert!(request.contains("a.participants_reply_request(auth)"));
}

/// A bot's message sent for a hidden person (Polls, Workflows: "Ann Lee via
/// Polls") names them by their MRI, so the masking hides them; one with no
/// MRI is shown to an attendee only when the roster shows that name (Codex).
#[test]
fn the_person_a_bot_message_was_sent_for_is_masked() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    set(mask(true, "attendee"));
    let raw = json!([
        { "id": "1", "sender_mri": "28:polls", "sender": "Polls", "on_behalf_of": "Ann Lee", "on_behalf_of_mri": ANN },
        { "id": "2", "sender_mri": "28:polls", "sender": "Polls", "on_behalf_of": "Ann Lee", "on_behalf_of_mri": "" },
        { "id": "3", "sender_mri": "28:polls", "sender": "Polls", "on_behalf_of": "Pat Presenter", "on_behalf_of_mri": "" },
        { "id": "4", "sender_mri": "28:polls", "sender": "Polls", "on_behalf_of": "Zed Stranger" }
    ]);
    let shown: Value = serde_json::from_str(&scrub_chat_json(THREAD, &raw.to_string())).unwrap();
    assert_eq!(shown[0]["on_behalf_of"], "Attendee");
    assert_ne!(shown[0]["on_behalf_of_mri"], ANN);
    assert_eq!(shown[0]["sender"], "Polls");
    assert_eq!(shown[1]["on_behalf_of"], "Attendee");
    assert_eq!(shown[2]["on_behalf_of"], "Pat Presenter");
    assert_eq!(shown[3]["on_behalf_of"], "Attendee");
    // A presenter sees the names the roster gives them (no bare-name rule).
    set(mask(true, "presenter"));
    let shown: Value = serde_json::from_str(&scrub_chat_json(THREAD, &raw.to_string())).unwrap();
    assert_eq!(shown[3]["on_behalf_of"], "Zed Stranger");
    forget();
    // The message carries the MRI from the service's onbehalfof.
    let msg = include_str!("../../src/api/messages.rs");
    assert!(
        msg.contains("on_behalf_of_mri: on_behalf_of_mri(m.pointer(\"/properties/onbehalfof\")),")
    );
}

/// A name whose lower case is longer than its upper case ("İ" lower-cases
/// to two characters) is found across tags too: both sides fold the same
/// way (Codex).
#[test]
fn a_name_with_a_multi_character_lower_case_is_masked_across_tags() {
    let names = vec!["İpek Kaya".to_string()];
    let out = across_html(
        "<p>İ<b>pek</b> Kaya said hi</p>",
        &names,
        &[],
        "Attendee",
        true,
        &[],
    );
    assert!(!out.contains("pek") && !out.contains("Kaya"), "{out}");
    assert!(out.contains("Attendee") && out.contains("said hi"), "{out}");
    // An "İ" without its dot is an "i" (TASK-0928).
    let names = vec!["i".to_string()];
    assert_eq!(
        across_html("<p>İ</p>", &names, &[], "Attendee", true, &[]),
        "<p>Attendee</p>"
    );
    // A name that ends inside a character's lower case isn't taken.
    let names = vec!["s".to_string()];
    assert_eq!(
        across_html("<p>\u{1e9e}</p>", &names, &[], "Attendee", true, &[]),
        "<p>\u{1e9e}</p>"
    );
}

/// Meeting Recaps' list masks each meeting by its own masking: its speakers
/// (named by object id) and its mentions (Codex).
#[test]
fn meeting_recaps_list_masks_each_meeting_by_its_own() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    set(mask(true, "attendee"));
    let ann_oid = ANN.trim_start_matches("8:orgid:");
    let pat_oid = PRESENTER.trim_start_matches("8:orgid:");
    let list = json!({ "days": [{ "day": "2026-12-16", "meetings": [
        { "threadId": THREAD, "subject": "Sync with Ann Lee",
          "speakers": [ { "displayName": "Ann Lee", "objectId": ann_oid, "tenantId": "t" },
                        { "displayName": "Pat Presenter", "objectId": pat_oid, "tenantId": "t" } ],
          "mentions": [ { "speaker": "Ann Lee", "speaker_mri": ANN, "text": "ask Pat" } ] },
        { "threadId": "19:meeting_other@thread.v2", "subject": "Other",
          "speakers": [ { "displayName": "Ann Lee", "objectId": ann_oid, "tenantId": "t" } ] }
    ] }], "next": 14 });
    let out: Value = serde_json::from_str(&recap_meetings(&list.to_string())).unwrap();
    let m = &out["days"][0]["meetings"][0];
    assert_eq!(m["speakers"][0]["displayName"], "Attendee");
    assert_eq!(m["speakers"][0]["objectId"], "");
    assert_eq!(m["speakers"][1]["displayName"], "Pat Presenter");
    assert_eq!(m["speakers"][1]["objectId"], pat_oid);
    assert_eq!(m["mentions"][0]["speaker"], "Attendee");
    assert!(!m["subject"].as_str().unwrap().contains("Ann Lee"));
    // Another meeting, with no masking of its own, as it is.
    assert_eq!(
        out["days"][0]["meetings"][1]["speakers"][0]["displayName"],
        "Ann Lee"
    );
    forget();
    let qobject = include_str!("backend_qobject.rs");
    assert!(qobject.contains("identity_mask::recap_meetings(&answer)"));
}

/// Meeting Recaps Home keeps its list after it's shown: a masking change
/// closes its popovers and reads the list again through the masking, an
/// answer asked for before it dropped (Codex).
#[test]
fn meeting_recaps_home_reloads_when_the_masking_changes() {
    let view = include_str!("../qml/MeetingRecapsView.qml");
    assert!(view.contains("function onMaskingGenerationChanged() { root.reloadForMasking() }"));
    let at = view.find("function reloadForMasking() {").unwrap();
    let f = &view[at..];
    let f = &f[..f.find("\n    }\n").unwrap()];
    for step in [
        "root.closeHomePopups()",
        "root.listGeneration++",
        "root.days = []",
        "root.loadMore()",
    ] {
        assert!(f.contains(step), "reloadForMasking() lacks {step}");
    }
    let at = view.find("function loadMore() {").unwrap();
    assert!(view[at..at + 600].contains("if (generation !== root.listGeneration) return"));
}

/// A hero or thumbnail card's sending button (messageBack, imBack, invoke,
/// postBack) goes back to its bot as the bot sent it, not masked (Codex).
#[test]
fn a_hero_card_button_goes_as_the_bot_sent_it() {
    use crate::backend::chat::{card_pairs, card_restored};
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    set(mask(true, "attendee"));
    let raw = json!([{ "id": "1", "sender_mri": "28:bot", "cards": [{ "content": {
        "title": "Assign",
        "buttons": [{ "type": "messageBack", "title": "Assign Ann Lee", "text": "assign",
            "displayText": "Assign Ann Lee", "value": { "assignee": "Ann Lee" } }] } }] }]);
    let masked: Value = serde_json::from_str(&scrub_chat_json(THREAD, &raw.to_string())).unwrap();
    let shown = masked[0]["cards"][0]["content"]["buttons"][0].clone();
    assert!(!shown.to_string().contains("Ann Lee"), "{shown}");
    let pairs = card_pairs(&raw[0], &masked[0]);
    let (action, _) = card_restored(&pairs, shown, json!({}));
    assert_eq!(action, raw[0]["cards"][0]["content"]["buttons"][0]);
    forget();
}

/// A preheat's events that come while its call is still being placed are
/// kept and noted on the call once it is: the recorder the preheat brings
/// in is answered and recording within about a second, and its full roster
/// entry came then and went unnoted (AC #6, measured live 2026-12-17:
/// OST's own join bringing the recorder in showed no notice in 4 of 5).
#[test]
fn a_preheat_keeps_the_recorders_entry_from_while_it_is_placed() {
    let src = include_str!("backend.rs");
    let at = src.find("async fn on_call_event(").unwrap();
    let event = &src[at..];
    let event = &event[..event.find("\n}\n").unwrap()];
    assert!(event.contains("if tagged_call_logic::preheat_event(&mut slot, &tag, json) {"));
    let logic = include_str!("tagged_call_logic.rs");
    let pre = logic.find("pub(super) fn preheat_event(").unwrap();
    let branch = &logic[pre..];
    let branch = &branch[..branch.find("\n}\n").unwrap()];
    assert!(branch.contains("slot.preheat.as_mut().filter(|p| p.tag == tag)"));
    assert!(branch.contains("call.note_compliance(&v);"));
    assert!(branch.contains(".push((teams_cli::calling::after_loss::losses(), v));"));
    assert!(branch.contains("PREHEAT_EARLY_KEPT"));
    let at = src
        .find("let early = std::mem::take(&mut p.early);")
        .unwrap();
    let store = &src[at..at + 700];
    assert!(store.contains("tagged_call_logic::note_early(&mut call, early);"));
    assert!(store.contains("p.call = Some(call);"));
}

/// A recorder named in reduced form by an event that comes as the call is
/// joined, before the joined call is in the slot, is asked about once that
/// call is (AC #6, measured live 2026-12-16: the entry came 0.14 s after
/// the join's answer and went unasked), off the event path, by the event's
/// own call tag.
#[test]
fn a_reduced_recorder_seen_while_joining_is_asked_about_once_the_call_is_stored() {
    let src = include_str!("backend.rs");
    let at = src.find("async fn on_call_event(").unwrap();
    let event = &src[at..];
    let event = &event[..event.find("\n}\n").unwrap()];
    assert!(event.contains("let (qt, tag) = (qt.clone(), call_tag.clone());"));
    assert!(event.contains(
        "runtime().spawn(async move { fetch_compliance_of_call(&qt, reduced, tag).await });"
    ));
    assert!(!event.contains("fetch_compliance_of(qt, reduced).await"));
    let at = src.find("async fn fetch_compliance_of_call(").unwrap();
    let wait = &src[at..];
    let wait = &wait[..wait.find("\n}\n").unwrap()];
    assert!(wait.contains("(Some(c), _, Some(t)) => c.call_tag() == t,"));
    assert!(wait.contains("(None, Some(a), Some(t)) => a.call_tag() == Some(t),"));
    assert!(wait.contains("COMPLIANCE_CALL_WAIT"));
    // Asked again while the call is out of the slot for a request of its
    // own (measured live 2026-12-17: the lookup went silent), never dropped.
    assert!(wait.contains("stored && fetch_compliance_of(&qt, bots, 0).await"));
    assert!(wait.contains("until_asked(COMPLIANCE_CALL_WAIT, COMPLIANCE_CALL_POLL,"));
    let at = src.find("async fn fetch_compliance_of(").unwrap();
    let fetch = &src[at..];
    let fetch = &fetch[..fetch.find("\n}\n").unwrap()];
    assert!(fetch.contains(") -> bool {"));
    assert!(
        fetch.contains(
            "let Some(call) = compliance_call_key(&slot) else {\n            return false;"
        )
    );
    // Every lookup goes through the waiting one (seed_roster's, a held
    // call's and a held main meeting's included), but the bounded retry
    // after a failed one (retry_compliance_of, for the same call).
    assert_eq!(
        src.matches("fetch_compliance_of(").count(),
        3,
        "only its definition, fetch_compliance_of_call and retry_compliance_of"
    );
    let at = src.find("fn retry_compliance_of(").unwrap();
    assert!(src[at..at + 1400].contains("fetch_compliance_of(&qt, bots, attempt + 1).await;"));
}

/// The recorder lookup's call out of its slot for a moment (a request of its
/// own under way, as measured live 2026-12-17): the lookup tries again and
/// asks once the call is back, never dropping the recorder; a call that
/// never comes back ends it after the wait.
#[tokio::test(start_paused = true)]
async fn compliance_lookup_retries_while_its_call_is_out_of_the_slot() {
    use crate::backend::until_asked;
    use std::sync::{Arc, Mutex};
    use std::time::Duration;
    // The slot: the call (its tag) is out of it for the first two looks,
    // then back.
    let slot: Arc<Mutex<Option<&str>>> = Arc::new(Mutex::new(None));
    let looks = Arc::new(Mutex::new(0));
    let asked: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let (s, l, a) = (slot.clone(), looks.clone(), asked.clone());
    let done = until_asked(
        Duration::from_secs(15),
        Duration::from_millis(250),
        move || {
            let (s, l, a) = (s.clone(), l.clone(), a.clone());
            async move {
                let mut n = l.lock().unwrap();
                *n += 1;
                if *n == 3 {
                    *s.lock().unwrap() = Some("tag-1");
                }
                // As fetch_compliance_of: no call in the slot, nothing asked.
                let Some(call) = *s.lock().unwrap() else {
                    return false;
                };
                a.lock().unwrap().push(format!("{call}:28:rec"));
                true
            }
        },
    )
    .await;
    assert!(done);
    assert_eq!(
        *looks.lock().unwrap(),
        3,
        "asked again until the call was back"
    );
    assert_eq!(
        *asked.lock().unwrap(),
        ["tag-1:28:rec"],
        "asked once, not dropped"
    );
    // A call that never comes back: the lookup ends after its wait.
    let start = tokio::time::Instant::now();
    let tries = Arc::new(Mutex::new(0));
    let t = tries.clone();
    let done = until_asked(
        Duration::from_secs(15),
        Duration::from_millis(250),
        move || {
            let t = t.clone();
            async move {
                *t.lock().unwrap() += 1;
                false
            }
        },
    )
    .await;
    assert!(!done);
    assert!(start.elapsed() >= Duration::from_secs(15));
    assert!(*tries.lock().unwrap() > 50);
}

/// A recorder that leaves is asked about anew when it comes back in reduced
/// form (its departure's state let go first), and an answer asked for
/// before a departure is dropped (Codex).
#[test]
fn a_recorder_back_after_leaving_is_asked_about_anew() {
    use crate::backend::{
        compliance_departures_of, compliance_returns, note_compliance_departures,
    };
    let bot = "28:orgid:7e57b07a-0000-4000-8000-00000000b0b1".to_string();
    let (call, held) = ("tag-shown-7e57", "tag-held-7e57");
    let one = std::slice::from_ref(&bot);
    assert_eq!(compliance_departures_of(call, &bot), 0);
    assert!(compliance_returns(call, one).is_empty());
    note_compliance_departures(call, one);
    assert_eq!(compliance_departures_of(call, &bot), 1);
    assert_eq!(compliance_returns(call, one), one);
    // Back once: not again until it leaves again.
    assert!(compliance_returns(call, one).is_empty());
    note_compliance_departures(call, one);
    assert_eq!(compliance_departures_of(call, &bot), 2);
    // The same recorder leaving a held call is that call's alone: the call
    // shown's count and its pending answers are untouched (Codex).
    note_compliance_departures(held, one);
    assert_eq!(compliance_departures_of(call, &bot), 2);
    assert_eq!(compliance_departures_of(held, &bot), 1);
    // Each call's return is its own.
    assert_eq!(compliance_returns(held, one), one);
    assert!(compliance_returns(held, one).is_empty());
    assert_eq!(compliance_returns(call, one), one);
    assert!(compliance_returns(call, one).is_empty());
    let src = include_str!("backend.rs");
    let at = src.find("async fn on_call_event(").unwrap();
    let event = &src[at..];
    let event = &event[..event.find("\n}\n").unwrap()];
    assert!(event.contains("note_compliance_departures(&compliance_key, &left);"));
    assert!(event.contains("let back = compliance_returns(&compliance_key, &reduced);"));
    assert!(event.contains("compliance::rejoined("));
    let at = src.find("async fn fetch_compliance_of(").unwrap();
    let fetch = &src[at..];
    let fetch = &fetch[..fetch.find("\n}\n").unwrap()];
    assert!(fetch.contains("let Some(call) = compliance_call_key(&slot) else {"));
    // (The answer is judged by the departures of its own call.)
    assert!(fetch.contains(
        "compliance_lookup_logic::answer(&reply, &bots, &departed, |b| {\n                        compliance_departures_of(&call, b)\n"
    ));
    let logic = include_str!("compliance_lookup_logic.rs");
    let answer = &logic[logic.find("pub(super) fn answer(").unwrap()..];
    let answer = &answer[..answer.find("\n}\n").unwrap()];
    assert!(answer.contains(".is_none_or(|(b, n)| departures(b) == *n)"));
    let at = src.find("fn note_compliance_departures(").unwrap();
    let note = &src[at..];
    let note = &note[..note.find("\n}\n").unwrap()];
    assert!(note.contains("if asked.0 == call {"));
    // A held call's events (call waiting's hold, a main meeting held during
    // a breakout room) get the same, by their own call (Codex).
    let waiting = include_str!("call_waiting.rs");
    let at = waiting.find("pub(super) async fn held_event(").unwrap();
    let heldev = &waiting[at..];
    let heldev = &heldev[..heldev.find("\n}\n").unwrap()];
    assert!(heldev.contains("tag.unwrap_or_default(),"));
    assert!(heldev.contains("held_compliance_rejoins("));
    assert!(event.contains("tagged_call_logic::note_held_main(&mut slot, event);"));
    assert!(event.contains("tagged_call_logic::held_main_recorders("));
    let main = include_str!("tagged_call_logic.rs");
    let at = main.find("c.note_reduced_bots(event);").unwrap();
    assert!(
        main[at..at + 2000].contains("held_compliance_rejoins(tag, &recorders, &reduced, &held)")
    );
    let at = src.find("fn held_compliance_rejoins(").unwrap();
    let f = &src[at..];
    let f = &f[..f.find("\n}\n").unwrap()];
    assert!(f.contains("note_compliance_departures(call, &left);"));
    assert!(f.contains("compliance_returns(call, reduced)"));
    assert!(f.contains("compliance::rejoined("));
}

/// The hover card copies the hovered item's name and presence (shown until
/// its card loads, and again when a masked card has no name) and shows its
/// photo: a masking change closes it and lets them go (Codex).
#[test]
fn the_hover_card_lets_go_when_the_masking_changes() {
    let card = include_str!("../qml/HoverCard.qml");
    let at = card.find("function invalidate() {").unwrap();
    let f = &card[at..];
    let f = &f[..f.find("\n    }\n").unwrap()];
    for kept in [
        "root.fallbackName = \"\"",
        "root.fallbackPresence = \"\"",
        "root.pendingName = \"\"",
        "root.who = \"\"",
        "root.close()",
    ] {
        assert!(f.contains(kept), "invalidate() keeps {kept}");
    }
    let main = include_str!("../qml/Main.qml");
    let at = main
        .find("function onMaskingGenerationChanged() {")
        .unwrap();
    assert!(main[at..at + 200].contains("hoverCard.invalidate()"));
}

/// A recorder lookup still out when its call goes on hold: the held call
/// takes the recorder with it (its answer would be for a call no longer
/// shown and goes) and asks again on its way back; one whose state came
/// is no longer outstanding. Named before the joined call was stored, its
/// bookkeeping is filed under that call once it is (Codex).
#[test]
fn an_unresolved_recorder_goes_with_its_call_on_hold() {
    use crate::backend::{
        compliance_departures_of, compliance_resolved, note_compliance_departures,
        note_compliance_unresolved, rekey_compliance, take_unresolved,
    };
    let (call, other) = ("tag-unres-1", "tag-unres-2");
    let (a, b) = (
        "28:orgid:unres-a".to_string(),
        "28:orgid:unres-b".to_string(),
    );
    note_compliance_unresolved(call, &[a.clone(), b.clone()]);
    note_compliance_unresolved(other, std::slice::from_ref(&a));
    // b's state came; a's is still out.
    compliance_resolved(call, std::slice::from_ref(&b));
    assert_eq!(take_unresolved(call), std::slice::from_ref(&a));
    // Taken with the held call: not again, and the other call's untouched.
    assert!(take_unresolved(call).is_empty());
    assert_eq!(take_unresolved(other), std::slice::from_ref(&a));
    // Named under "" before the call was stored: filed under it now.
    note_compliance_unresolved("", std::slice::from_ref(&b));
    note_compliance_departures("", std::slice::from_ref(&b));
    rekey_compliance("", call, std::slice::from_ref(&b));
    assert_eq!(compliance_departures_of(call, &b), 1);
    assert_eq!(compliance_departures_of("", &b), 0);
    assert_eq!(take_unresolved(call), std::slice::from_ref(&b));
    assert!(!take_unresolved("").contains(&b));
    // Wired: the hold takes them, the answer resolves them only once
    // published into its call, and the event's key is the call shown's.
    let waiting = include_str!("call_waiting.rs");
    let at = waiting.find("fn hold_shown(").unwrap();
    assert!(waiting[at..at + 900].contains("for b in unresolved_of_shown(slot) {"));
    let src = include_str!("backend.rs");
    let at = src.find("async fn fetch_compliance_of(").unwrap();
    let fetch = &src[at..];
    let fetch = &fetch[..fetch.find("\n}\n").unwrap()];
    assert!(fetch.contains("route_compliance_answer(&qt, found, generation, &call).await;"));
    assert!(fetch.contains("rekey_compliance(\"\", &call, &bots);"));
    // The answer goes to its own call wherever it is (Codex): the call
    // shown (generation checked too), the held main meeting (a breakout
    // join changes no generation), a call-waiting held call, or nowhere.
    let at = src.find("async fn route_compliance_answer(").unwrap();
    let route = &src[at..];
    let route = &route[..route.find("\n}\n").unwrap()];
    assert!(route.contains("match compliance_lookup_logic::goes_to(&mut slot, &call, &found) {"));
    let logic = include_str!("compliance_lookup_logic.rs");
    let to = &logic[logic.find("pub(super) fn goes_to(").unwrap()..];
    let to = &to[..to.find("\n}\n").unwrap()];
    assert!(to.contains("if compliance_call_key(slot).as_deref() == Some(call) {"));
    assert!(route.contains("publish_compliance_then(&qt, found, Some(generation), move || {"));
    assert!(route.contains("compliance_resolved(&call, &said)"));
    assert!(to.contains(".is_some_and(|(c, _, _)| c.call_tag() == call)"));
    assert!(route.contains("calling::held_main_compliance()"));
    assert!(to.contains("call_waiting::compliance_answer_for_held(slot, call, found)"));
    assert!(to.contains("slot.outgoing.is_some() || slot.active.is_some()"));
    let at = src.find("fn publish_compliance_then(").unwrap();
    let publish = &src[at..];
    let publish = &publish[..publish.find("\n}\n").unwrap()];
    assert!(publish.contains("published();"));
    let at = src.find("async fn on_call_event(").unwrap();
    let event = &src[at..];
    let event = &event[..event.find("\n}\n").unwrap()];
    assert!(event.contains("note_compliance_unresolved(&compliance_key, &reduced);"));
    assert!(event.contains("compliance_resolved(&compliance_key, &said);"));
}

/// A recorder named only in reduced form while its call is held (call
/// waiting's hold, or a main meeting held during a breakout room) is asked
/// about when the call comes back, from the Qt thread after its generation
/// changes (Codex).
#[test]
fn a_held_call_asks_about_its_reduced_recorders_when_back() {
    let waiting = include_str!("call_waiting.rs");
    let at = waiting.find("pub(super) async fn held_event(").unwrap();
    let held = &waiting[at..];
    let held = &held[..held.find("\n}\n").unwrap()];
    assert!(held.contains("compliance::reduced_bots(&v)"));
    assert!(held.contains("held.ui.reduced_bots.push(b)"));
    let at = waiting
        .find("let reduced = std::mem::take(&mut ui.reduced_bots);")
        .unwrap();
    let back = &waiting[at..at + 500];
    let restore = back.find("this.restore_held_call(ui)").unwrap();
    assert!(back[restore..].contains("fetch_compliance_of_call(&qt, reduced, None)"));
    let backend = include_str!("backend.rs");
    assert!(backend.contains("tagged_call_logic::note_held_main(&mut slot, event);"));
    let main = include_str!("tagged_call_logic.rs");
    assert!(main.contains("c.note_reduced_bots(event);"));
    let calling = include_str!("backend_calling.rs");
    let at = calling.find("let reduced = main.reduced_bots();").unwrap();
    let back = &calling[at..];
    let back = &back[..back.find("\n    }\n").unwrap()];
    let shown = back.find("show_joined(view, false)").unwrap();
    assert!(back[shown..].contains("fetch_compliance_of_call(&qt, reduced, None)"));
}

/// A recap's mentions name their speakers by MRI (from the object id the
/// service gives), so the masking hides a hidden speaker's name and photo
/// id even when the roster never carried their real name (Codex).
#[test]
fn recap_mention_speakers_are_masked_by_identity() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    set(mask(true, "attendee"));
    let reply = json!({ "mentions": { "count": 1, "items": [
        { "speaker": "Annie Leigh", "speaker_mri": ANN, "text": "ask Pat" } ] },
        "recapMentions": [{ "mentionedByUserId": ANN, "mentionedByUserDisplayName": "Annie Leigh" }] });
    let shown: Value = serde_json::from_str(&scrub_chat_json(THREAD, &reply.to_string())).unwrap();
    let item = &shown["mentions"]["items"][0];
    assert_eq!(item["speaker"], "Attendee");
    assert_ne!(item["speaker_mri"], ANN);
    let m = &shown["recapMentions"][0];
    assert_eq!(m["mentionedByUserDisplayName"], "Attendee");
    assert_ne!(m["mentionedByUserId"], ANN);
    forget();
}

/// A name split by a line break or a block's edge (drawn as a break) is
/// found and masked too (Codex security review).
#[test]
fn a_hidden_name_split_by_a_break_is_masked() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    set(mask(true, "attendee"));
    for written in [
        "<p>Thanks Ann<br>Lee</p>",
        "<p>Thanks Ann<br/>Lee</p>",
        "<div>Ann</div><div>Lee</div>",
    ] {
        let mut v =
            json!([{ "sender_mri": PRESENTER, "sender_name": "Pat Presenter", "html": written }]);
        current().scrub(&mut v, false);
        let html = v[0]["html"].as_str().unwrap();
        let shown: String = html
            .split('<')
            .map(|p| p.split_once('>').map_or(p, |(_, t)| t))
            .collect();
        assert!(
            !shown.contains("Lee") && shown.contains("Attendee"),
            "{written}: {html}"
        );
    }
    forget();
}

/// Demoted, the real names given you go for people who have left too: the
/// one who left while you presented is hidden like anyone masked, and the
/// name is taken out of the text (Codex). Not demoted, they stay as given.
#[test]
fn a_demotion_hides_the_people_who_left_too() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    let without_bob = |role: &str| -> Vec<Value> {
        roster(role)
            .into_iter()
            .filter(|p| p["id"] != BOB)
            .collect()
    };
    let make = |people: &[Value]| mask_of(true, people, ME, THREAD, "Attendee", "Attendee (%1)");
    // Presenting, Bob's real name given; he leaves; still presenting.
    set(make(&roster("presenter")));
    assert_eq!(
        current().revealed.get(&canon(BOB)).map(String::as_str),
        Some("Bob Ray")
    );
    set(make(&without_bob("presenter")));
    assert_eq!(current().hide(BOB).map(|m| m.identity_shown), Some(true));
    // Then made an attendee.
    set(make(&without_bob("attendee")));
    let m = current();
    assert_eq!(m.hide(BOB), Some(hidden()));
    assert!(m.identity_hidden(BOB));
    assert!(m.hidden_names.contains(&"Bob Ray".to_string()));
    let text = scrub_chat_json(
        THREAD,
        &json!([{ "id": "1", "text": "ask Bob Ray" }]).to_string(),
    );
    assert!(!text.contains("Bob Ray"), "{text}");
    forget();
    // Still in the meeting when demoted, the roster now naming him only
    // "Attendee" (his real name dropped): the name given before is still
    // taken out of the text (Codex).
    set(make(&roster("presenter")));
    let demoted: Vec<Value> = roster("attendee")
        .into_iter()
        .map(|p| {
            if p["id"] == BOB {
                json!({ "id": BOB, "name": "Attendee", "role": "attendee", "identity_masked": true })
            } else {
                p
            }
        })
        .collect();
    set(make(&demoted));
    let m = current();
    assert!(m.identity_hidden(BOB));
    assert!(
        m.hidden_names.contains(&"Bob Ray".to_string()),
        "{:?}",
        m.hidden_names
    );
    let text = scrub_chat_json(
        THREAD,
        &json!([{ "id": "1", "text": "ask Bob Ray" }]).to_string(),
    );
    assert!(!text.contains("Bob Ray"), "{text}");
    forget();
}

/// A held call's roster drops the real names when the viewer is demoted
/// while it is held, as the live roster does (Codex).
#[test]
fn a_held_call_drops_the_real_names_on_demotion() {
    let src = include_str!("call_waiting.rs");
    let at = src
        .find("teams_cli::calling::roster::apply(&mut held.ui.roster, delta);")
        .unwrap();
    assert!(
        src[at..at + 600]
            .contains("drop_unmasked_if_demoted(&before, &mut held.ui.roster, &viewer)")
    );
    let live = include_str!("backend_calling.rs");
    assert!(live.contains("drop_unmasked_if_demoted(&before, &mut roster, &viewer)"));
}

/// A recap's transcript speakers are masked again as the answer is
/// published (the masking can begin while it loads), and a rule or any
/// block edge reads as a break (Codex).
#[test]
fn recap_speakers_at_publication_and_every_break() {
    let src = include_str!("backend_qobject.rs");
    assert!(src.contains("Some(thread) if kind.starts_with(\"recap\") => identity_mask::recap_bare_names(thread, &answer)"));
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    set(mask(true, "attendee"));
    for written in [
        "<p>Ann<hr>Lee</p>",
        "<pre>Ann</pre><pre>Lee</pre>",
        "<table><tr><td>Ann</td><td>Lee</td></tr></table>",
    ] {
        let mut v =
            json!([{ "sender_mri": PRESENTER, "sender_name": "Pat Presenter", "html": written }]);
        current().scrub(&mut v, false);
        let html = v[0]["html"].as_str().unwrap();
        let shown: String = html
            .split('<')
            .map(|p| p.split_once('>').map_or(p, |(_, t)| t))
            .collect();
        assert!(
            !shown.contains("Lee") && shown.contains("Attendee"),
            "{written}: {html}"
        );
    }
    forget();
}

/// Compose's Everyone counts the chat's members, the ones a meeting hides
/// from you included (an identity-free count), not the masked member list
/// (Codex).
#[test]
fn everyone_counts_every_member() {
    let m = mask(true, "attendee");
    let json = format!(
        r#"[{{"mri":"{ANN}","name":"Ann Lee"}},{{"mri":"{BOB}","name":"Bob Ray"}},{{"mri":"{ME}","name":"Me Self"}},{{"mri":"{PRESENTER}","name":"Pat Presenter"}}]"#
    );
    let out = members_json(Some(&m), &json);
    assert!(!out.contains("Ann Lee") && !out.contains(ANN), "{out}");
    let v: Value = serde_json::from_str(&out).unwrap();
    let shown = v.as_array().unwrap();
    assert_eq!(shown.len(), 3);
    assert!(shown.iter().all(|p| p["chat_size"] == 4), "{out}");
    let open = members_json(None, &json);
    let v: Value = serde_json::from_str(&open).unwrap();
    assert!(v.as_array().unwrap().iter().all(|p| p["chat_size"] == 4));
    assert_eq!(members_json(None, "not json"), "not json");
    let chat = include_str!("backend_chat.rs");
    let at = chat.find("pub(super) fn show_chat_members(").unwrap();
    assert!(chat[at..at + 500].contains("identity_mask::members_json("));
    let qml = include_str!("../qml/Conversation.qml");
    assert!(qml.contains("roster[0].chat_size"));
}

/// A hidden name written in another canonical form than the roster's ("é"
/// as one character or as "e" and a combining accent), in any case, plain
/// or across tags, is masked: names and text are compared in one form
/// (fold; Codex security review).
#[test]
fn a_hidden_name_in_another_canonical_form_is_masked() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    let nfc = "Jos\u{e9} \u{c1}lvarez";
    let nfd = "Jose\u{301} A\u{301}lvarez";
    for (roster_name, written) in [(nfc, nfd), (nfd, nfc)] {
        forget();
        let mut r = roster("attendee");
        r[1]["name"] = json!(roster_name);
        set(mask_of(true, &r, ME, THREAD, "Attendee", "Attendee (%1)"));
        for body in [
            format!("Thanks {written}"),
            format!("Thanks {}", written.to_uppercase()),
            format!("<p>Thanks {written}!</p>"),
            format!("<p>Thanks <b>{written}</b>!</p>"),
        ] {
            let mut v =
                json!([{ "sender_mri": PRESENTER, "sender_name": "Pat Presenter", "text": body }]);
            current().scrub(&mut v, false);
            let text = v[0]["text"].as_str().unwrap();
            assert!(text.contains("Attendee"), "{body:?}: {text:?}");
            assert!(!fold(text).contains("lvarez"), "{body:?}: {text:?}");
        }
    }
    // Names compared with names the same way: the roster showing the name
    // in the other form leaves it shown (bare_name).
    forget();
    let mut r = roster("attendee");
    r[3]["name"] = json!(nfc);
    let m = mask_of(true, &r, ME, THREAD, "Attendee", "Attendee (%1)");
    let mut e = json!({ "speaker": nfd });
    m.bare_name(&mut e, "speaker");
    assert_eq!(e["speaker"], nfd);
    forget();
}

/// Marks that a canonical form reorders (a dot below written after an
/// acute) are matched in that form, a mark drawn after a hidden name
/// doesn't keep it, a Greek final sigma is a sigma, and a name ending
/// inside a character's decomposition isn't taken (Codex security review).
#[test]
fn canonical_forms_marks_and_final_sigma_are_matched_as_drawn() {
    let names = vec!["Ta\u{323}\u{301}m Vo".to_string()];
    let out = across_html(
        "<p>Hi Ta\u{301}\u{323}m Vo!</p>",
        &names,
        &[],
        "Attendee",
        true,
        &[],
    );
    assert_eq!(out, "<p>Hi Attendee!</p>");
    let out = across_html(
        "<p>Hi T<b>a\u{301}</b>\u{323}m Vo!</p>",
        &names,
        &[],
        "Attendee",
        true,
        &[],
    );
    assert!(out.contains("Attendee") && !out.contains("Vo"), "{out}");
    let names = vec!["Ann Lee".to_string()];
    for html in [
        "<p>Hi Ann Lee\u{332}</p>",
        "<p>Hi <b>Ann</b> Lee\u{332}</p>",
    ] {
        let out = across_html(html, &names, &[], "Attendee", true, &[]);
        assert!(!out.contains("Lee"), "{html:?}: {out}");
    }
    let names = vec!["Ν\u{3af}κος Παππ\u{3ac}ς".to_string()];
    let out = across_html("ΝΊΚΟΣ ΠΑΠΠΆΣ said", &names, &[], "Attendee", false, &[]);
    assert_eq!(out, "Attendee said");
    // An accent is left out (TASK-0928), but a name ending inside the letters
    // of one character ("ﬁ" is "fi", "ß" "ss") isn't taken.
    let names = vec!["Jose".to_string()];
    assert_eq!(
        across_html("<p>Jos\u{e9}</p>", &names, &[], "Attendee", true, &[]),
        "<p>Attendee</p>"
    );
    let names = vec!["f".to_string()];
    assert_eq!(
        across_html("<p>\u{fb01}</p>", &names, &[], "Attendee", true, &[]),
        "<p>\u{fb01}</p>"
    );
    let names = vec!["Gros".to_string()];
    assert_eq!(
        across_html("<p>Gro\u{df}</p>", &names, &[], "Attendee", true, &[]),
        "<p>Gro\u{df}</p>"
    );
}

/// Calls history rows of a meeting that hides its attendees show them as
/// it does: no hidden person's id, name, given name or photo (Codex
/// security review); another chat's rows are as they were.
#[test]
fn calls_history_rows_are_masked_by_their_meeting() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    set(mask(true, "attendee"));
    let calls = json!([
        { "message_id": "1", "thread_id": THREAD, "is_group": true, "title": "",
          "peer_mri": ANN, "peer_name": "Ann Lee",
          "originator_mri": ANN, "originator_name": "Ann Lee",
          "participants": [ { "mri": ANN, "name": "Ann Lee", "given": "Ann" },
                            { "mri": PRESENTER, "name": "Pat Presenter", "given": "Pat" } ] },
        { "message_id": "2", "thread_id": "19:other@thread.v2", "is_group": false,
          "peer_mri": ANN, "peer_name": "Ann Lee", "participants": [] }
    ])
    .to_string();
    let out: Value = serde_json::from_str(&scrub_rows_by_chat(&calls, "thread_id")).unwrap();
    let row = out[0].to_string();
    assert!(!row.contains("Ann") && !row.contains(ANN), "{row}");
    assert_eq!(out[0]["participants"][1]["given"], "Pat");
    assert_eq!(out[1]["peer_name"], "Ann Lee");
    // Published masked, from the raw copy, again when the masking changes.
    let calling = include_str!("backend_calling.rs");
    assert!(calling.contains("scrub_rows_by_chat(raw, \"thread_id\")"));
    assert!(!calling.contains("calls_json.to_string()"));
    forget();
}

/// A recap's task owners are named with no identity, as its transcript's
/// speakers are: one the masking hides is the attendee label, in the AI
/// notes' tasks and in Meeting Recaps' action items alike; a presenter the
/// roster shows keeps their name (Codex).
#[test]
fn recap_task_owners_with_no_identity_are_masked() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    set(mask(true, "attendee"));
    let notes = json!({ "notes": [], "tasks": [
        { "title": "Budget", "text": "Check the numbers.", "owner": "Ann Lee" },
        { "title": "Room", "text": "Book the room.", "owner": "Pat Presenter" } ] });
    let out: Value = serde_json::from_str(&recap_bare_names(THREAD, &notes.to_string())).unwrap();
    assert_eq!(out["tasks"][0]["owner"], "Attendee");
    assert_eq!(out["tasks"][1]["owner"], "Pat Presenter");
    let list = json!({ "days": [{ "day": "2026-12-17", "meetings": [
        { "threadId": THREAD, "subject": "Sync", "speakers": [],
          "actionItems": [ { "actionItemTitle": "Budget", "displayCleanContent": "Check.", "ownerName": "Ann Lee" },
                           { "actionItemTitle": "Room", "displayCleanContent": "Book.", "ownerName": "Pat Presenter" } ] } ] }] });
    let out: Value = serde_json::from_str(&recap_meetings(&list.to_string())).unwrap();
    let items = &out["days"][0]["meetings"][0]["actionItems"];
    assert_eq!(items[0]["ownerName"], "Attendee");
    assert_eq!(items[1]["ownerName"], "Pat Presenter");
    // Every recap answer about a meeting gets the pass, not only recapOpen.
    let qobject = include_str!("backend_qobject.rs");
    assert!(qobject.contains("Some(thread) if kind.starts_with(\"recap\") => identity_mask::recap_bare_names(thread, &answer)"));
    forget();
}

/// How a key that looks like it holds a person's name is shown in a
/// meeting that hides attendees' names (the name fields' audit, Codex: it
/// found a leak one surface per round).
#[derive(Debug)]
enum Name {
    /// A name beside an identity (this key, in the same object): masked
    /// with it (`name_keys`, or emptied as a DETAIL_KEYS detail).
    Paired(&'static str),
    /// It holds people's identities (an MRI, or objects with one): a token
    /// when hidden, and the names beside them paired.
    Identity(&'static str),
    /// A name with no identity: the bare-name rule (shown only when the
    /// roster shows that name as it is).
    Bare(&'static str),
    /// Shown as it is by design, as Teams shows it.
    Shown(&'static str),
    /// Not a meeting's people (why).
    NotPeople(&'static str),
}
use Name::*;

/// Words that look like they name someone (besides keys ending in "name"
/// or "names").
const NAME_WORDS: &[&str] = &[
    "owner",
    "speaker",
    "from",
    "author",
    "organizer",
    "createdby",
    "created_by",
    "lastmodifiedby",
    "last_modified_by",
    "given",
    "surname",
    "sender",
    "user",
    "who",
    "typing",
    "reader",
    "readers",
    "by",
    "first",
    "last",
    "initials",
    "alias",
    "caller",
    "callee",
    "peer",
    "attendee",
    "participant",
    "mentioned",
    "assignee",
    "actor",
    "creator",
    "inviter",
    "initiator",
    "presenter",
    "transferor",
    "originator",
];

fn name_like(k: &str) -> bool {
    let l = k.to_ascii_lowercase();
    l.ends_with("name") || l.ends_with("names") || NAME_WORDS.contains(&l.as_str())
}

/// The name-like keys `src` (a source file, its tests cut off) puts in the
/// JSON it builds: a JSON key (`"k": …`), an index set (`["k"] = …`), an
/// insert (`.insert("k".…`), and a serialized struct's fields.
fn name_like_keys(src: &str) -> Vec<String> {
    let b = src.as_bytes();
    let ident = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(off) = src[i..].find('"') {
        let q = i + off;
        let mut j = q + 1;
        while j < b.len() && ident(b[j]) {
            j += 1;
        }
        if j == q + 1 || j >= b.len() || b[j] != b'"' {
            i = q + 1;
            continue;
        }
        let k = &src[q + 1..j];
        let mut t = j + 1;
        while t < b.len() && matches!(b[t], b' ' | b'\t' | b'\r' | b'\n') {
            t += 1;
        }
        let colon = b.get(t) == Some(&b':') && b.get(t + 1) != Some(&b':');
        let index = !colon && b.get(t) == Some(&b']') && q > 0 && b[q - 1] == b'[' && {
            let mut u = t + 1;
            while u < b.len() && matches!(b[u], b' ' | b'\t') {
                u += 1;
            }
            b.get(u) == Some(&b'=') && b.get(u + 1) != Some(&b'=')
        };
        let insert = !colon
            && !index
            && q >= 8
            && &b[q - 8..q] == b".insert("
            && b.get(j + 1) == Some(&b'.');
        if (colon || index || insert) && name_like(k) {
            out.push(k.to_string());
        }
        i = j + 1;
    }
    // Serialized structs' fields.
    let mut p = 0;
    while let Some(d) = src[p..].find("#[derive(").map(|d| p + d) {
        let Some(e) = src[d..].find(")]").map(|e| d + e) else {
            break;
        };
        p = e + 2;
        if !src[d..e].contains("Serialize") {
            continue;
        }
        let Some(st) = src[p..].find("struct ").map(|s| p + s) else {
            continue;
        };
        let Some(br) = src[st..].find('{').map(|x| st + x) else {
            continue;
        };
        if src[p..br].contains(';') {
            continue;
        }
        let mut depth = 1;
        let mut q = br + 1;
        while q < b.len() && depth > 0 {
            match b[q] {
                b'{' => depth += 1,
                b'}' => depth -= 1,
                _ => {}
            }
            q += 1;
        }
        for line in src[br + 1..q.saturating_sub(1)].split('\n') {
            let l = line.trim();
            let Some(rest) = l
                .strip_prefix("pub(crate) ")
                .or_else(|| l.strip_prefix("pub "))
            else {
                continue;
            };
            let name = rest.split(':').next().unwrap_or_default().trim();
            if !name.is_empty() && name.bytes().all(ident) && name_like(name) {
                out.push(name.to_string());
            }
        }
    }
    out
}

/// Every key that looks like it holds a person's name, in the JSON the app
/// builds from what it reads (src/, src/api, src/calling, desktop/src),
/// is classified once (NAME_FIELDS): masked beside an identity, an
/// identity itself, the bare-name rule, shown by design, or not a
/// meeting's people. A new one fails here until it is classified (Codex
/// found the unclassified ones one surface per round).
#[test]
fn every_name_like_field_is_classified() {
    let desktop = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let root = desktop.parent().unwrap();
    let mut found = std::collections::BTreeSet::new();
    for dir in [
        root.join("src"),
        root.join("src/api"),
        root.join("src/calling"),
        desktop.join("src"),
    ] {
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            let file = path.file_name().unwrap().to_string_lossy().to_string();
            if !file.ends_with(".rs") || file.ends_with("_tests.rs") {
                continue;
            }
            let text = std::fs::read_to_string(&path).unwrap();
            let text = text
                .find("\n#[cfg(test)]\nmod ")
                .map_or(text.as_str(), |c| &text[..c]);
            found.extend(name_like_keys(text));
        }
    }
    let listed: std::collections::BTreeSet<String> =
        NAME_FIELDS.iter().map(|(k, _)| k.to_string()).collect();
    let new: Vec<_> = found.difference(&listed).collect();
    assert!(
        new.is_empty(),
        "name-like fields not classified in NAME_FIELDS: {new:?}"
    );
    let gone: Vec<_> = listed.difference(&found).collect();
    assert!(
        gone.is_empty(),
        "NAME_FIELDS lists fields no longer built: {gone:?}"
    );
    // Each class holds: a paired name is one its identity's masking
    // overwrites (or empties); a bare one is under the bare-name rule.
    let mask = include_str!("backend_identity_mask.rs");
    for &(k, ref class) in NAME_FIELDS {
        match class {
            Paired(id) => assert!(
                name_keys(id, true)
                    .iter()
                    .chain(&name_keys(id, false))
                    .any(|n| n == k)
                    || DETAIL_KEYS.contains(&k),
                "{k}: not masked beside {id}"
            ),
            Bare(why) => assert!(
                !why.is_empty() && mask.contains(&format!("\"{k}\"")),
                "{k}: no bare-name rule names it"
            ),
            Identity(why) | Shown(why) | NotPeople(why) => assert!(!why.is_empty()),
        }
    }
}

/// Every name-like field the app builds, and how a meeting that hides
/// attendees' names shows it (every_name_like_field_is_classified).
const NAME_FIELDS: &[(&str, Name)] = &[
    ("__typename", NotPeople("a GraphQL type tag")),
    (
        "actor",
        Identity(
            "a chat event's or an activity's actor (an MRI): a token when hidden; a file activity's actor is SharePoint data",
        ),
    ),
    ("actor_name", Paired("actor_mri")),
    (
        "agentName",
        NotPeople("an app, agent, bot or service's name"),
    ),
    (
        "alias",
        NotPeople("your contacts' and a channel's aliases: not a meeting's"),
    ),
    (
        "app_name",
        NotPeople("an app, agent, bot or service's name"),
    ),
    ("appName", NotPeople("an app, agent, bot or service's name")),
    (
        "AppName",
        NotPeople(
            "a service field the app reads or asks for; what it holds goes out under the app's own keys",
        ),
    ),
    (
        "assignee",
        Identity("the harness's stand-in card's person (an MRI)"),
    ),
    (
        "attendantName",
        NotPeople("a call's attendant type (\"PersonalAttendant\")"),
    ),
    (
        "attendee",
        NotPeople("the masking's attendee label, and a share gate's role"),
    ),
    (
        "author",
        NotPeople("app reviews, Discover posts and file comments; a Copilot request's role"),
    ),
    (
        "Author",
        NotPeople(
            "a service field the app reads or asks for; what it holds goes out under the app's own keys",
        ),
    ),
    (
        "author_name",
        NotPeople("a Discover post's author: not a meeting's"),
    ),
    (
        "by",
        NotPeople(
            "files, versions and file search: SharePoint data, not a meeting's view; an event card's",
        ),
    ),
    ("by_name", Paired("by_mri")),
    (
        "by_names",
        Shown("an event's presenters: shown as Teams shows them"),
    ),
    (
        "CalendarName",
        NotPeople("a team, channel, chat, calendar, tag or folder's name"),
    ),
    (
        "calleeName",
        NotPeople("your call assistant's greeting and instructions, in your own settings"),
    ),
    ("categoryName", NotPeople("a category")),
    (
        "channel_name",
        NotPeople("a team, channel, chat, calendar, tag or folder's name"),
    ),
    (
        "channelDisplayName",
        NotPeople("a team, channel, chat, calendar, tag or folder's name"),
    ),
    (
        "channelName",
        NotPeople("a team, channel, chat, calendar, tag or folder's name"),
    ),
    (
        "ChannelName",
        NotPeople(
            "a service field the app reads or asks for; what it holds goes out under the app's own keys",
        ),
    ),
    ("channelOrganizationName", NotPeople("an organization")),
    (
        "chat_name",
        NotPeople(
            "a waiting change's chat as the chat list names it, kept on this device for the next start's notice; never in a meeting's views (TASK-1179)",
        ),
    ),
    (
        "chatName",
        NotPeople("a chat's name (its topic: text, scrubbed)"),
    ),
    (
        "clientAppName",
        NotPeople("an app, agent, bot or service's name"),
    ),
    ("commandName", NotPeople("a room remote's command")),
    (
        "created_by",
        NotPeople("files, versions and file search: SharePoint data, not a meeting's view"),
    ),
    (
        "createdBy",
        NotPeople("files, versions and file search: SharePoint data, not a meeting's view"),
    ),
    (
        "CreatedBy",
        NotPeople("files, versions and file search: SharePoint data, not a meeting's view"),
    ),
    (
        "creator",
        Identity("a chat note's, custom emoji's or tab's creator (an MRI): a token when hidden"),
    ),
    ("creator_name", Paired("creator")),
    ("CustomizedItemName", NotPeople("a copied item")),
    ("developerName", NotPeople("an app's developer")),
    ("device_name", NotPeople("a device")),
    ("deviceName", NotPeople("a device")),
    (
        "DimensionName",
        NotPeople(
            "a service field the app reads or asks for; what it holds goes out under the app's own keys",
        ),
    ),
    ("display_name", Paired("mri")),
    ("displayName", Paired("id")),
    (
        "DisplayName",
        NotPeople(
            "a service field the app reads or asks for; what it holds goes out under the app's own keys",
        ),
    ),
    ("eventTemplateName", NotPeople("an email template")),
    ("fieldName", NotPeople("a form field")),
    ("FieldName", NotPeople("a form field")),
    ("file_name", NotPeople("a file")),
    ("fileName", NotPeople("a file")),
    ("FileName", NotPeople("a file")),
    ("filename", NotPeople("a file")),
    ("first", NotPeople("your contacts: not a meeting's")),
    (
        "firstChannelName",
        NotPeople("a team, channel, chat, calendar, tag or folder's name"),
    ),
    (
        "firstName",
        NotPeople("an event's registration form and your own profile"),
    ),
    (
        "folderName",
        NotPeople("a team, channel, chat, calendar, tag or folder's name"),
    ),
    ("foreign_language_name", NotPeople("a language")),
    (
        "friendlyname",
        NotPeople("read into ChatEvent.names, which isn't serialized"),
    ),
    (
        "from",
        NotPeople(
            "a request's or raw message's sender address; the views carry sender / sender_mri",
        ),
    ),
    (
        "From",
        NotPeople(
            "a service field the app reads or asks for; what it holds goes out under the app's own keys",
        ),
    ),
    (
        "from_name",
        NotPeople("a voicemail's caller: a call, not a meeting"),
    ),
    ("given", Paired("mri")),
    ("givenName", Paired("mri")),
    (
        "groupCallInitiatorDisplayName",
        NotPeople("an incoming group call's caller (its toast; not a meeting view)"),
    ),
    (
        "GroupName",
        NotPeople("a team, channel, chat, calendar, tag or folder's name"),
    ),
    ("headerName", NotPeople("a 1:1 call toast's header")),
    (
        "hidden_names",
        NotPeople("the masking's own kept state, not a view"),
    ),
    ("hostName", NotPeople("an app host")),
    (
        "imdisplayname",
        NotPeople("the service's raw sender name, read into sender beside sender_mri"),
    ),
    (
        "initiator",
        Identity("a live call's or call log's initiator (an MRI): a token when hidden"),
    ),
    ("initiator_name", Paired("initiator")),
    ("initiatorName", Paired("initiator")),
    (
        "inviter",
        Identity("a chat request's inviter (an MRI): a token when hidden"),
    ),
    ("inviterName", Paired("inviter")),
    ("last", NotPeople("your contacts: not a meeting's")),
    (
        "lastModifiedBy",
        NotPeople("files, versions and file search: SharePoint data, not a meeting's view"),
    ),
    (
        "lastName",
        NotPeople("an event's registration form and your own profile"),
    ),
    (
        "LastSharedWithMailboxOwnerByDisplayName",
        NotPeople(
            "a service field the app reads or asks for; what it holds goes out under the app's own keys",
        ),
    ),
    (
        "listed_names",
        NotPeople("the masking's own kept state, not a view"),
    ),
    ("loginName", NotPeople("a sharing link's login")),
    ("manufacturerName", NotPeople("a device")),
    (
        "memberNames",
        Bare("a chat row's members' names (go-to search): only those the roster shows (row_names)"),
    ),
    (
        "mentioned",
        Identity("a card mention's person ({id, name}): its name paired by its id"),
    ),
    ("mentionedByUserDisplayName", Paired("mentionedByUserId")),
    (
        "ModifiedByDisplayName",
        NotPeople(
            "a service field the app reads or asks for; what it holds goes out under the app's own keys",
        ),
    ),
    ("name", Paired("id")),
    (
        "Name",
        NotPeople(
            "a service field the app reads or asks for; what it holds goes out under the app's own keys",
        ),
    ),
    (
        "names",
        NotPeople("ChatEvent.names (not serialized), contacts and request fields"),
    ),
    ("native_name", NotPeople("a language")),
    (
        "newGroupName",
        NotPeople("a team, channel, chat, calendar, tag or folder's name"),
    ),
    ("nickname", NotPeople("your contacts: not a meeting's")),
    (
        "nonMaskedDisplayName",
        NotPeople("the roster's raw field, read into unmasked_name"),
    ),
    ("oldName", NotPeople("a file's")),
    ("operationName", NotPeople("a GraphQL operation")),
    (
        "organizer",
        Shown("a meeting's organizer: shown as is (Teams hides attendees, not organizers)"),
    ),
    (
        "Organizer",
        Shown("a meeting's organizer: shown as is (Teams hides attendees, not organizers)"),
    ),
    (
        "organizer_name",
        Shown("a meeting's organizer: shown as is (Teams hides attendees, not organizers)"),
    ),
    (
        "OrganizerName",
        Shown("a meeting's organizer: shown as is (Teams hides attendees, not organizers)"),
    ),
    (
        "organizerName",
        Shown("a meeting's organizer: shown as is (Teams hides attendees, not organizers)"),
    ),
    (
        "originator",
        Identity("a call log's originator (an MRI): a token when hidden"),
    ),
    ("originator_name", Paired("originator_mri")),
    (
        "owner",
        Bare(
            "a recap's task owner (RECAP_BARE_NAMES); a team's, channel's or file's owner elsewhere",
        ),
    ),
    (
        "OwnerDisplayName",
        NotPeople(
            "a service field the app reads or asks for; what it holds goes out under the app's own keys",
        ),
    ),
    (
        "ownerName",
        Bare("a Meeting Recaps action item's owner (RECAP_BARE_NAMES)"),
    ),
    ("parent_name", NotPeople("a folder")),
    (
        "participant",
        Identity("a call's participant object ({id})"),
    ),
    (
        "peer",
        NotPeople("whether live transcript rows came from a 1:1 call's other side: a yes or no"),
    ),
    ("peer_name", Paired("peer_mri")),
    (
        "plain_name",
        NotPeople("a people search's name without highlights: the directory, not a meeting"),
    ),
    ("platformName", NotPeople("a platform")),
    ("Playlist_listName", NotPeople("a playlist")),
    ("preferred_username", NotPeople("your own sign-in")),
    (
        "presenter",
        Identity("a share's presenter (an MRI): a token when hidden"),
    ),
    ("presenter_name", Paired("presenter")),
    ("presenterName", Paired("presenter")),
    (
        "PropertyName",
        NotPeople(
            "a service field the app reads or asks for; what it holds goes out under the app's own keys",
        ),
    ),
    (
        "providerDisplayName",
        NotPeople("an app, agent, bot or service's name"),
    ),
    (
        "ProviderDisplayName",
        NotPeople("an app, agent, bot or service's name"),
    ),
    (
        "ProviderName",
        NotPeople("an app, agent, bot or service's name"),
    ),
    (
        "readers",
        Identity("a message's readers, each {mri, name}: their names paired"),
    ),
    ("rename", NotPeople("an action")),
    ("roomName", NotPeople("a room")),
    ("scenarioName", NotPeople("a Copilot scenario")),
    ("sender", Paired("sender_mri")),
    (
        "Sender",
        NotPeople(
            "a service field the app reads or asks for; what it holds goes out under the app's own keys",
        ),
    ),
    ("sender_name", Paired("sender_mri")),
    (
        "SenderDisplayName",
        NotPeople("files, versions and file search: SharePoint data, not a meeting's view"),
    ),
    ("senderName", Paired("sender_mri")),
    (
        "serviceName",
        NotPeople("an app, agent, bot or service's name"),
    ),
    ("settingNames", NotPeople("settings")),
    (
        "SharedByDisplayName",
        NotPeople(
            "a service field the app reads or asks for; what it holds goes out under the app's own keys",
        ),
    ),
    ("sharePointAssetName", NotPeople("a site asset")),
    (
        "sourceAppDisplayName",
        NotPeople("an app, agent, bot or service's name"),
    ),
    (
        "sourceChannelName",
        NotPeople("a team, channel, chat, calendar, tag or folder's name"),
    ),
    ("SourceFileName", NotPeople("a file")),
    (
        "sourceTeamName",
        NotPeople("a team, channel, chat, calendar, tag or folder's name"),
    ),
    (
        "sourceUserImDisplayName",
        NotPeople(
            "a service field the app reads or asks for; what it holds goes out under the app's own keys",
        ),
    ),
    (
        "speaker",
        Bare("a recap transcript's speaker (RECAP_BARE_NAMES); an audio device elsewhere"),
    ),
    (
        "SpeakerName",
        NotPeople(
            "a service field the app reads or asks for; what it holds goes out under the app's own keys",
        ),
    ),
    ("studioName", NotPeople("an avatar studio")),
    ("suggest_translation_name", NotPeople("a language")),
    ("suggestedDisplayName", NotPeople("a tab")),
    ("surname", Paired("mri")),
    (
        "tag_name",
        NotPeople("a team, channel, chat, calendar, tag or folder's name"),
    ),
    (
        "tagname",
        NotPeople("a team, channel, chat, calendar, tag or folder's name"),
    ),
    (
        "tagName",
        NotPeople("a team, channel, chat, calendar, tag or folder's name"),
    ),
    (
        "tagNames",
        NotPeople("a team, channel, chat, calendar, tag or folder's name"),
    ),
    (
        "team_name",
        NotPeople("a team, channel, chat, calendar, tag or folder's name"),
    ),
    (
        "teamName",
        NotPeople("a team, channel, chat, calendar, tag or folder's name"),
    ),
    (
        "TeamName",
        NotPeople(
            "a service field the app reads or asks for; what it holds goes out under the app's own keys",
        ),
    ),
    (
        "teams_channel_name",
        NotPeople("a team, channel, chat, calendar, tag or folder's name"),
    ),
    (
        "teams_name",
        NotPeople("a team, channel, chat, calendar, tag or folder's name"),
    ),
    ("tenantDisplayName", NotPeople("an organization")),
    ("tenantName", NotPeople("an organization")),
    (
        "threadName",
        NotPeople("a team, channel, chat, calendar, tag or folder's name"),
    ),
    (
        "transferor",
        Identity("a call's transferor (an MRI): a token when hidden"),
    ),
    ("transferor_name", Paired("transferor_mri")),
    ("unique_name", NotPeople("your own sign-in")),
    (
        "unmasked_name",
        Shown(
            "the real name the service gives organizers and presenters only: \"Attendee (name)\"",
        ),
    ),
    ("user", NotPeople("a request's or a file's user")),
    (
        "User",
        NotPeople(
            "a service field the app reads or asks for; what it holds goes out under the app's own keys",
        ),
    ),
    (
        "userDisplayName",
        NotPeople("your own name, to an app or a room"),
    ),
    (
        "userName",
        Shown(
            "a quote's author in Teams' draft card (api::draft_quote), not a view: read into the draft's quote, which its box gets through shown_quote",
        ),
    ),
    ("username", NotPeople("your own sign-in")),
    ("userPrincipalName", Paired("id")),
    (
        "UserPrincipalName",
        NotPeople(
            "a service field the app reads or asks for; what it holds goes out under the app's own keys",
        ),
    ),
    (
        "who",
        NotPeople(
            "a service field the app reads or asks for; what it holds goes out under the app's own keys",
        ),
    ),
];

/// A roster that gives a hidden attendee only as "Attendee" (the service
/// masked them for you): the masking doesn't know their real name, so it
/// must come from an identity beside it, or the bare-name rule.
fn masked_by_service() -> Mask {
    let mut r = roster("attendee");
    r[1]["name"] = json!("Attendee");
    mask_of(true, &r, ME, THREAD, "Attendee", "Attendee (%1)")
}

/// The name fields' audit's leaks (Codex), each masked though the roster
/// never gave the real name: a mention, a renamed member's new name, a chat
/// row named by its sender and its members' names, an activity whose actor
/// is an object id, a search hit's chat members, a live call's initiator.
#[test]
fn names_the_roster_never_gave_are_masked_by_their_identity() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    set(masked_by_service());
    let m = current();
    // A mention: its person rides beside the message (mentioned_people).
    let mut v = json!([{ "sender_mri": PRESENTER, "sender": "Pat Presenter",
        "html": "<p>ask <span class=\"mention\">Ann Lee</span></p>", "text": "ask Ann Lee",
        "mentioned_people": [{ "mri": ANN, "name": "Ann Lee" }] }]);
    m.scrub(&mut v, false);
    assert!(!v.to_string().contains("Ann Lee"), "{v}");
    assert_eq!(v[0]["sender"], "Pat Presenter");
    // A renamed member: the new name is theirs too.
    let mut v = json!({ "event": { "kind": "MemberRenamed", "actor": ANN, "value": "Annie Q",
        "people": [{ "mri": ANN, "name": "Ann Lee" }] },
        "text": "Ann Lee changed their display name to Annie Q." });
    m.scrub(&mut v, false);
    assert!(
        !v.to_string().contains("Annie Q") && !v.to_string().contains("Ann Lee"),
        "{v}"
    );
    // A live call's initiator (an MRI under a key that isn't an id key).
    let mut v = json!({ "liveCall": { "initiator": ANN, "initiator_name": "Ann Lee" } });
    m.scrub(&mut v, false);
    assert_eq!(v["liveCall"]["initiator_name"], "Attendee");
    assert!(
        v["liveCall"]["initiator"]
            .as_str()
            .unwrap()
            .starts_with(TOKEN)
    );
    // The chat list: a meeting chat with no topic named by its last sender,
    // and its members' names (go-to search) only those shown.
    let rows = json!([{ "id": THREAD, "topic": "", "name": "Ann Lee", "sender": "Ann Lee",
        "memberNames": ["Ann Lee", "Pat Presenter"] }]);
    let out: Value =
        serde_json::from_str(&scrub_by_chat(&rows.to_string(), "id", Some("sender"))).unwrap();
    assert_eq!(out[0]["name"], "Attendee");
    assert_eq!(out[0]["memberNames"], json!(["Pat Presenter"]));
    // An activity attributed to an object id (msGraph), not an MRI.
    let oid = ANN.trim_start_matches("8:orgid:");
    let feed = json!([{ "thread_id": THREAD, "actor_mri": oid, "actor_name": "Ann Lee",
        "title": "Ann Lee replied" }]);
    let out = scrub_by_chat(&feed.to_string(), "thread_id", None);
    assert!(!out.contains("Ann Lee") && !out.contains(oid), "{out}");
    // A search page's chat hit: its members beside their MRIs.
    let hits = json!({ "chats": [{ "thread": THREAD, "members": ["Ann Lee", "Pat Presenter"],
        "member_mris": [ANN, PRESENTER] }] });
    let out: Value = serde_json::from_str(&scrub_hits(&hits.to_string())).unwrap();
    assert_eq!(
        out["chats"][0]["members"],
        json!(["Attendee", "Pat Presenter"])
    );
    forget();
}

/// A chat's Shared tab: who shared each item is masked beside its MRI (or
/// by the bare-name rule without one), their address goes, and the item's
/// own name (a file's) stays; another chat's tab is as it was.
#[test]
fn a_meeting_chats_shared_tab_masks_who_shared() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    set(masked_by_service());
    let items = json!([
        { "kind": "file", "name": "Ann Lee notes.docx", "by_name": "Ann Lee", "by_mri": ANN, "by_smtp": "ann@contoso.com" },
        { "kind": "link", "name": "https://x", "by_name": "Ann Lee", "by_mri": "", "by_smtp": "ann@contoso.com" },
        { "kind": "file", "name": "plan.docx", "by_name": "Pat Presenter", "by_mri": PRESENTER, "by_smtp": "pat@contoso.com" }
    ]);
    let out = shared_items(THREAD, items.clone());
    assert_eq!(out[0]["by_name"], "Attendee");
    assert_eq!(out[0]["by_smtp"], "");
    assert!(out[0]["by_mri"].as_str().unwrap().starts_with(TOKEN));
    assert_eq!(out[0]["name"], "Ann Lee notes.docx");
    assert_eq!(out[1]["by_name"], "Attendee");
    assert_eq!(out[1]["by_smtp"], "");
    assert_eq!(out[2]["by_name"], "Pat Presenter");
    assert_eq!(out[2]["by_smtp"], "pat@contoso.com");
    assert_eq!(shared_items("19:other@thread.v2", items.clone()), items);
    // Published through it, and read again on a masking change.
    let files = include_str!("backend_files.rs");
    assert!(files.contains("identity_mask::shared_items(&s(\"chat\"), json!(items))"));
    let tab = include_str!("../qml/ChatSharedTab.qml");
    assert!(tab.contains(
        "function onMaskingGenerationChanged() { root.req++; root.loading = false; root.items = []"
    ));
    forget();
}

/// A file's search hit has no chat: the hidden names the session's masks
/// know are taken out of who changed or shared it.
#[test]
fn a_files_search_hit_drops_known_hidden_names() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    set(mask(true, "attendee"));
    let hits = json!({ "hits": [{ "file_name": "a.docx", "sender_name": "Ann Lee",
        "file_by": "Shared by Ann Lee", "thread": "" }] });
    let out: Value = serde_json::from_str(&scrub_hits(&hits.to_string())).unwrap();
    assert_eq!(out["hits"][0]["sender_name"], "Attendee");
    assert!(
        !out["hits"][0]["file_by"]
            .as_str()
            .unwrap()
            .contains("Ann Lee")
    );
    assert_eq!(out["hits"][0]["file_name"], "a.docx");
    forget();
}

/// Every character Unicode draws as nothing (Default_Ignorable_Code_Point:
/// an invisible separator, a bidi mark, a variation selector, a tag) inside
/// a hidden name doesn't keep it, plain or across tags; and a name written
/// with one is the same name (Codex security review).
#[test]
fn default_ignorable_characters_inside_a_name_dont_hide_it() {
    let names = vec!["Ann Lee".to_string()];
    for c in [
        '\u{2063}',
        '\u{200e}',
        '\u{202a}',
        '\u{fe0f}',
        '\u{e0041}',
        '\u{180e}',
        '\u{34f}',
    ] {
        let html = format!("<p>Hi An{c}n Lee</p>");
        let out = across_html(&html, &names, &[], "Attendee", true, &[]);
        // (The character itself may stay: it's drawn as nothing.)
        let drawn: String = out.chars().filter(|c| !invisible(*c)).collect();
        assert_eq!(drawn, "<p>Hi Attendee</p>", "U+{:04X}", c as u32);
    }
    let out = across_html(
        "<p>Hi An&#8291;n Lee</p>",
        &names,
        &[],
        "Attendee",
        true,
        &[],
    );
    assert!(
        out.starts_with("<p>Hi Attendee") && !out.contains("Ann") && !out.contains("Lee"),
        "{out}"
    );
    assert_eq!(fold("Ann\u{2063} Lee"), fold("ann lee"));
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    set(mask(true, "attendee"));
    let mut v = json!([{ "sender_mri": PRESENTER, "text": "Thanks An\u{2063}n Lee" }]);
    current().scrub(&mut v, false);
    assert!(
        v[0]["text"]
            .as_str()
            .unwrap()
            .starts_with("Thanks Attendee"),
        "{v}"
    );
    forget();
}

/// A who-reacted list about to open from a hover doesn't open after a
/// masking change with the users it copied (Codex).
#[test]
fn a_pending_who_reacted_list_goes_on_a_masking_change() {
    let host = include_str!("../qml/MessageHost.qml");
    let at = host.find("onMaskingGenerationChanged: {").unwrap();
    assert!(host[at..at + 600].contains("whoOpenTimer.stop(); whoPending = null"));
}

/// A one-character name that isn't ASCII (a CJK name) is looked for in the
/// text, and a hidden person's mention is masked whatever its length and
/// the text around it (no word edges in CJK); Codex.
#[test]
fn one_character_names_and_mentions_are_masked() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    let mut r = roster("attendee");
    r[1]["name"] = json!("Attendee");
    set(mask_of(true, &r, ME, THREAD, "Attendee", "Attendee (%1)"));
    let mut v = json!([{ "sender_mri": PRESENTER, "sender": "Pat Presenter",
        "html": "<p><span class=\"mention\">李</span>说你好</p>", "text": "李 joined",
        "mentioned_people": [{ "mri": ANN, "name": "李" }] }]);
    current().scrub(&mut v, false);
    assert!(!v[0]["html"].as_str().unwrap().contains('李'), "{v}");
    assert!(!v[0]["text"].as_str().unwrap().contains('李'), "{v}");
    assert!(
        v[0]["html"]
            .as_str()
            .unwrap()
            .contains("<span class=\"mention\">Attendee</span>"),
        "{v}"
    );
    forget();
}

/// The fixes from Codex's review of aa0ab1e74 that live outside this
/// module: Saved, Followed, Mentions and Reminders published again from
/// what was read (a masked copy can't be unmasked); a held call's events
/// read the account from its copy for any thread; the call window lets go
/// of what it copied from the roster.
#[test]
fn copies_of_people_are_republished_or_let_go() {
    let chat = include_str!("backend_chat.rs");
    let at = chat.find("pub(crate) fn remask_chat_views()").unwrap();
    let body = &chat[at..at + 4000];
    assert!(body.contains("o.rust().channel_result_raw.clone()"));
    assert!(body.contains("o.rust().reminders_raw.clone()"));
    assert!(
        chat.contains("this.as_mut().rust_mut().channel_result_raw = (channel.clone(), outcome);")
    );
    let waiting = include_str!("call_waiting.rs");
    assert!(waiting.contains("let viewer = crate::backend::user_mri_any_thread();"));
    let qobject = include_str!("backend_qobject.rs");
    assert!(qobject.contains("*crate::backend::USER_MRI_ANY_THREAD"));
    let window = include_str!("../qml/CallWindow.qml");
    let at = window
        .find("function onMaskingGenerationChanged() {")
        .unwrap();
    assert!(window[at..at + 400].contains("meetingReport.close()"));
    assert!(window[at..at + 400].contains("win.breakoutNames = n"));
    // A private chat tab with someone now hidden closes; one being made
    // doesn't open (Codex security review).
    assert!(
        window[at..at + 1200]
            .contains("if (t.members.some(m => hidden(m.id))) win.closePrivateTab(t.threadId)")
    );
    assert!(window[at..at + 1200].contains("win.pendingPrivateChat = null"));
}

/// Every view that names people is published again, on a masking change,
/// from what was read (a raw copy) or rebuilt, never from its own masked
/// property: a masked copy can't be unmasked when the masking loosens
/// (Codex: the quick views and Reminders were).
#[test]
fn every_people_view_is_republished_from_what_was_read() {
    let backend = include_str!("backend.rs");
    let calling = include_str!("backend_calling.rs");
    let chat = include_str!("backend_chat.rs");
    let all = body(backend, "pub(crate) fn republish_people_views()")
        + &body(calling, "pub(crate) fn republish_call_views()")
        + &body(chat, "pub(crate) fn remask_chat_views()");
    for &(p, _) in PEOPLE {
        // (A profile card is never unmasked: one for someone now hidden
        // becomes the hidden one, and a card is opened again to show more.)
        if p == "profile_card_json" {
            continue;
        }
        assert!(
            !all.contains(&format!(".{p}().to_string()")) && !all.contains(&format!("rust().{p}.")),
            "{p} is published again from its own masked copy"
        );
    }
}

/// The QML that keeps what a signal naming people brought (an answer, a
/// bubble) and doesn't let go of it on a masking change: none of a
/// meeting's people, by why.
const SIGNAL_RECEIVERS: &[(&str, &str)] = &[
    (
        "Avatar.qml",
        "a name looked up by the avatar's id: person_name refuses a hidden person's, and a hidden person's id is a token",
    ),
    ("AttachMenu.qml", "the attach menu's files"),
    ("AudioRecapPlayer.qml", "a recap's audio stream"),
    ("CloudAttach.qml", "files"),
    ("CloudPicker.qml", "files and the directory"),
    (
        "ComposeBox.qml",
        "mention suggestions, masked when answered, asked again as you type, in a popup the masking's one path closes",
    ),
    ("ContactSyncQrDialog.qml", "your contact sync code"),
    ("ContextlessDialog.qml", "an app's places"),
    ("CopilotPane.qml", "Copilot's chat"),
    ("CreateFiles.qml", "new files"),
    ("DetailsPane.qml", "a file's details"),
    (
        "EventPeoplePicker.qml",
        "the directory, for an event you organize",
    ),
    ("EventsView.qml", "the Teams events you organize"),
    ("FileActions.qml", "files"),
    ("FileCardMenu.qml", "a file card"),
    ("FilePreview.qml", "a file"),
    ("FileViewer.qml", "a file"),
    ("LoopAccessPopover.qml", "a Loop page's access"),
    ("LoopChromeBar.qml", "Loop places"),
    ("OdspCopilotPane.qml", "a file's Copilot"),
    (
        "PeoplePane.qml",
        "the invite search (the directory) and a number's person",
    ),
    ("PeopleView.qml", "your contacts"),
    ("PersonalCloudPicker.qml", "your files"),
    ("PersonalFilesTab.qml", "your files"),
    ("PersonalPhotosTab.qml", "your photos"),
    ("ProfilePictureDialog.qml", "your own picture"),
    ("RecapShareDialog.qml", "the directory, to share a recap"),
    ("RecapTemplateEditor.qml", "your summary templates"),
    (
        "RecapWindow.qml",
        "a recap, loaded again through the masking by its chat window (reloadForMasking)",
    ),
    ("ReportUserDialog.qml", "your report's answer"),
    ("SearchView.qml", "Copilot search"),
    ("ShareFileDialog.qml", "a file's sharing"),
    (
        "StyleMyRoomView.qml",
        "Style my room's own answers: generated pictures and a saved background's id",
    ),
    ("ThumbFeed.qml", "file thumbnails"),
    ("VideoEffectsState.qml", "video effects"),
];

/// Every QML file that receives a signal naming people (PEOPLE_SIGNALS)
/// lets go of what it kept on a masking change (a maskingGeneration
/// handler), or is listed in SIGNAL_RECEIVERS with why it keeps none of a
/// meeting's people. A new receiver fails here until it does either.
#[test]
fn every_people_signals_receiver_lets_go_on_a_masking_change() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("qml");
    let mut receivers = std::collections::BTreeSet::new();
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        let file = path.file_name().unwrap().to_string_lossy().to_string();
        if !file.ends_with(".qml") || file.starts_with("Harness") {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        for &s in PEOPLE_SIGNALS {
            let camel: String = s
                .split('_')
                .map(|w| w[..1].to_ascii_uppercase() + &w[1..])
                .collect();
            if text.contains(&format!("function on{camel}("))
                && !text.contains("MaskingGenerationChanged")
            {
                receivers.insert(file.clone());
            }
        }
    }
    let listed: std::collections::BTreeSet<String> = SIGNAL_RECEIVERS
        .iter()
        .map(|(f, _)| f.to_string())
        .collect();
    let new: Vec<_> = receivers.difference(&listed).collect();
    assert!(
        new.is_empty(),
        "receivers of people signals that keep what they got: {new:?}"
    );
    let gone: Vec<_> = listed.difference(&receivers).collect();
    assert!(
        gone.is_empty(),
        "SIGNAL_RECEIVERS lists files that no longer need it: {gone:?}"
    );
    assert!(SIGNAL_RECEIVERS.iter().all(|(_, why)| !why.is_empty()));
}

/// How a QML copy of a person (a property or a field a file assigns, not a
/// binding) stays as the meeting allows (TASK-0898: by file and property).
#[derive(Debug)]
enum QmlCopy {
    /// The file's masking handler (a maskingGeneration handler, or a
    /// function it calls) lets go of it: the handler holds this code.
    LetGo(&'static str, &'static str),
    /// Another file's masking handler does: that file, and the code there.
    LetGoBy(&'static str, &'static str, &'static str),
    /// It lives in a popup the masking's one path closes when it hides more
    /// (ost_close_popups_for_masking): each copy of it is made inside one,
    /// or into one by its id.
    InPopup(&'static str),
    /// It is copied into an instance of this popup type the file has (one
    /// reached through a property or a function, not an id).
    InPopupOf(&'static str, &'static str),
    /// It is copied again from a view published through the masking.
    Reloaded(&'static str),
    /// Not a meeting's people.
    NotMeeting(&'static str),
}
use QmlCopy::*;

/// Whether a property or field named `k` looks like it holds a person's
/// name.
fn qml_name_like(k: &str) -> bool {
    const WORDS: &[&str] = &[
        "owner",
        "speaker",
        "from",
        "author",
        "organizer",
        "sender",
        "user",
        "users",
        "who",
        "typing",
        "reader",
        "readers",
        "by",
        "attendee",
        "attendees",
        "participant",
        "participants",
        "people",
        "person",
        "persons",
        "member",
        "members",
        "mentioned",
        "assignee",
        "actor",
        "creator",
        "inviter",
        "initiator",
        "presenter",
        "presenters",
        "transferor",
        "originator",
        "caller",
        "callee",
        "peer",
        "roster",
        "invitees",
        "contacts",
        "contact",
        "speakers",
        "fetched",
    ];
    const ENDS: &[&str] = &[
        "people",
        "members",
        "users",
        "person",
        "readers",
        "speakers",
        "attendees",
        "participants",
        "invitees",
        "roster",
    ];
    let l = k.to_ascii_lowercase();
    l.ends_with("name")
        || l.ends_with("names")
        || WORDS.contains(&l.as_str())
        || ENDS.iter().any(|e| l.ends_with(e))
}

/// `src` (a QML file) with its comments out and its strings emptied (their
/// quotes kept), each line where it was: a quote or apostrophe string ends
/// at its line's end (one in a regular expression takes no more). A
/// template literal keeps its `${…}` expressions, which are code (a
/// person's field can be copied there: Codex).
fn qml_code(src: &str) -> String {
    let b = src.as_bytes();
    let lines = |from: usize, to: usize| b[from..to].iter().filter(|&&c| c == b'\n').count();
    let mut out = String::with_capacity(src.len());
    let mut i = 0;
    while i < b.len() {
        if src[i..].starts_with("//") {
            while i < b.len() && b[i] != b'\n' {
                i += 1;
            }
        } else if src[i..].starts_with("/*") {
            let end = src[i + 2..].find("*/").map_or(b.len(), |e| i + 2 + e + 2);
            out.extend(std::iter::repeat_n('\n', lines(i, end)));
            i = end;
        } else if b[i] == b'`' {
            out.push('`');
            let mut j = i + 1;
            while j < b.len() && b[j] != b'`' {
                if b[j] == b'\\' {
                    j += 2;
                } else if b[j] == b'\n' {
                    out.push('\n');
                    j += 1;
                } else if b[j] == b'$' && b.get(j + 1) == Some(&b'{') {
                    let start = j + 2;
                    let mut depth = 0;
                    let mut k = start;
                    while k < b.len() {
                        match b[k] {
                            b'{' => depth += 1,
                            b'}' if depth == 0 => break,
                            b'}' => depth -= 1,
                            _ => {}
                        }
                        k += 1;
                    }
                    out.push_str("${");
                    out.push_str(&src[start..k]);
                    out.push('}');
                    j = k + 1;
                } else {
                    j += 1;
                }
            }
            out.push('`');
            i = (j + 1).min(b.len());
        } else if matches!(b[i], b'"' | b'\'') {
            let q = b[i];
            let mut j = i + 1;
            while j < b.len() && b[j] != q && (q == b'`' || b[j] != b'\n') {
                j += if b[j] == b'\\' { 2 } else { 1 };
            }
            let j = j.min(b.len());
            out.push(q as char);
            out.extend(std::iter::repeat_n('\n', lines(i, j)));
            out.push(q as char);
            i = if j < b.len() && b[j] == q { j + 1 } else { j };
        } else {
            let c = src[i..].chars().next().unwrap_or(' ');
            out.push(c);
            i += c.len_utf8();
        }
    }
    out
}

/// `v` up to the end of its statement: a `;` outside brackets, the bracket
/// that closes around it, or a line end where the expression doesn't go on
/// (before anything, after a line ending in an operator, or before a line
/// starting with one, it does: `x =\n    p.name`; Codex).
fn qml_statement(v: &str) -> &str {
    const ENDS: [char; 17] = [
        '=', '+', '-', '*', '/', '%', '?', ':', '|', '&', ',', '(', '[', '{', '!', '<', '>',
    ];
    const STARTS: [&str; 11] = [".", "?", ":", "||", "&&", "+", "-", "*", "/", "%", ","];
    let mut depth = 0i32;
    for (i, c) in v.char_indices() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' if depth == 0 => return &v[..i],
            ')' | ']' | '}' => depth -= 1,
            ';' if depth == 0 => return &v[..i],
            '\n' if depth == 0 => {
                let so_far = v[..i].trim();
                let next = v[i + 1..].trim_start_matches([' ', '\t']);
                if !so_far.is_empty()
                    && !so_far.ends_with(ENDS)
                    && !STARTS.iter().any(|s| next.starts_with(s))
                {
                    return &v[..i];
                }
            }
            _ => {}
        }
    }
    v
}

/// The first identifier of the member chain that ends at byte `end` of
/// `code` (`rooms` for `.participants` in `rooms[i].participants`).
fn qml_chain_root(code: &str, end: usize) -> &str {
    let b = code.as_bytes();
    let mut i = end;
    while i > 0 {
        let c = b[i - 1];
        if c == b']' {
            let mut depth = 0;
            while i > 0 {
                i -= 1;
                if b[i] == b']' {
                    depth += 1;
                } else if b[i] == b'[' {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
            }
        } else if c.is_ascii_alphanumeric() || c == b'_' || c == b'.' {
            i -= 1;
        } else {
            break;
        }
    }
    let rest = &code[i..];
    let len = rest
        .find(|c: char| !c.is_ascii_alphanumeric() && c != '_')
        .unwrap_or(rest.len());
    &rest[..len]
}

/// One QML copy of a person: the property or field (`a.b` as written,
/// without `root.` or `parent.`), its line, and whether it is made inside a
/// popup.
#[derive(Debug)]
struct QmlSite {
    key: String,
    line: usize,
    in_popup: bool,
}

/// The patterns QML copies are found with.
struct QmlScan {
    decl: regex::Regex,
    func: regex::Regex,
    arrow: regex::Regex,
    assign: regex::Regex,
    push: regex::Regex,
    keyed: regex::Regex,
    id: regex::Regex,
    object: regex::Regex,
    person: regex::Regex,
    model: regex::Regex,
    constant: regex::Regex,
    ident: regex::Regex,
    declared_too: regex::Regex,
}

impl QmlScan {
    fn new() -> Self {
        let re = |p: &str| regex::Regex::new(p).unwrap();
        QmlScan {
            decl: re(r"^(?:const|let|var)\s+(\{[^}]*\}|\[[^\]]*\]|[A-Za-z_]\w*)"),
            func: re(r"^function\s*\w*\s*\(([^)]*)\)"),
            arrow: re(r"^(?:\(([\w\s,]*)\)|([A-Za-z_]\w*))\s*=>\s*(\{?)"),
            assign: re(r"^([A-Za-z_][\w.]*)(\[[^\]\n]*\])?\s*="),
            push: re(r"^([A-Za-z_][\w.]*)\.push\("),
            keyed: re(r"^KeyedRows\.sync\(\s*[\w.]+\s*,\s*([A-Za-z_][\w.]*)"),
            id: re(r"^id\s*:\s*([A-Za-z_]\w*)"),
            object: re(r"(?:^|[^\w.])([A-Z]\w*(?:\.[A-Z]\w*)*)\s*$"),
            // A person's own fields, and the models that list people
            // (value-based: whatever the property is called).
            person: re(
                r"\.(name|displayName|display_name|sender_name|senderName|mri|email|upn|user_mri|sender_mri|imageUrl|image_url|photo|photo_url|avatar)\b",
            ),
            model: re(
                r"(?i)\b(roster|rosterJson|roster_json|participants|members|attendees|invitees|people)\b",
            ),
            constant: re(
                r#"^\s*(""|null|undefined|true|false|-?\d[\d.]*|\[\s*\]|\(?\{\s*\}\)?)\s*\)?\s*$"#,
            ),
            ident: re(r"[A-Za-z_]\w*"),
            declared_too: re(r"^\s*([A-Za-z_]\w*)\s*=([^=]|$)"),
        }
    }

    /// Every copy of a person `src` (a QML file) makes: an assignment (not
    /// a binding, a declaration or a comparison) or a `push` into a
    /// property or field (not a function's own variable) whose name looks
    /// like a person's, or of a value that reads a person's fields or a
    /// model of people; and every list of rows kept in place (keyed_rows.js
    /// copies each row into its store). `popups`: the popup types.
    fn sites(&self, src: &str, popups: &std::collections::BTreeSet<String>) -> Vec<QmlSite> {
        let code = qml_code(src);
        let b = code.as_bytes();
        let names = |s: &str| -> Vec<String> {
            self.ident
                .find_iter(s)
                .map(|m| m.as_str().to_string())
                .collect()
        };
        // Each open block's own variables and, for a QML object, its type.
        let mut scopes: Vec<(std::collections::BTreeSet<String>, Option<String>)> =
            vec![Default::default()];
        let mut pending: std::collections::BTreeSet<String> = Default::default();
        let mut line_locals: std::collections::BTreeSet<String> = Default::default();
        let mut ids: std::collections::BTreeMap<String, String> = Default::default();
        let mut found: Vec<(String, usize, bool)> = Vec::new();
        let breaks: Vec<usize> = code.match_indices('\n').map(|(at, _)| at).collect();
        let line_of = |at: usize| breaks.partition_point(|&n| n < at) + 1;
        let mut i = 0;
        while i < b.len() {
            let c = b[i];
            let starts_word = i == 0 || !(b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_');
            let rest = &code[i..];
            if c == b'\n' {
                line_locals.clear();
                i += 1;
                continue;
            }
            if c == b'{' {
                let line_start = code[..i].rfind('\n').map_or(0, |n| n + 1);
                let object = self
                    .object
                    .captures(&code[line_start..i])
                    .map(|m| m[1].rsplit('.').next().unwrap_or_default().to_string());
                scopes.push((std::mem::take(&mut pending), object));
                i += 1;
                continue;
            }
            if c == b'}' {
                if scopes.len() > 1 {
                    scopes.pop();
                }
                i += 1;
                continue;
            }
            if !starts_word || !(c.is_ascii_alphabetic() || c == b'_' || c == b'(') {
                i += rest.chars().next().map_or(1, char::len_utf8);
                continue;
            }
            let local =
                |root: &str, scopes: &[(std::collections::BTreeSet<String>, Option<String>)]| {
                    scopes.iter().any(|(s, _)| s.contains(root)) || line_locals.contains(root)
                };
            if let Some(m) = self.decl.captures(rest)
                && !code[..i].trim_end().ends_with("property")
            {
                let mut declared = names(&m[1]);
                // (And the names after it in the same declaration: `a = 1, b = 2`.)
                let tail = qml_statement(&rest[m[0].len()..]);
                let mut depth = 0;
                for (j, ch) in tail.char_indices() {
                    match ch {
                        '(' | '[' | '{' => depth += 1,
                        ')' | ']' | '}' => depth -= 1,
                        ',' if depth == 0 => {
                            if let Some(n) = self.declared_too.captures(&tail[j + 1..]) {
                                declared.push(n[1].to_string());
                            }
                        }
                        _ => {}
                    }
                }
                if let Some(top) = scopes.last_mut() {
                    top.0.extend(declared);
                }
                i += m[0].len();
                continue;
            }
            if let Some(m) = self.func.captures(rest) {
                pending = names(&m[1]).into_iter().collect();
                i += m[0].len();
                continue;
            }
            if let Some(m) = self.arrow.captures(rest) {
                let params = names(m.get(1).or(m.get(2)).map_or("", |p| p.as_str()));
                if m[3].is_empty() {
                    line_locals.extend(params);
                    i += m[0].len();
                } else {
                    pending = params.into_iter().collect();
                    i += m[0].len() - 1;
                }
                continue;
            }
            if let Some(m) = self.id.captures(rest)
                && let Some((_, Some(object))) = scopes.last()
                && (i == 0 || b[i - 1] != b'.')
            {
                ids.insert(m[1].to_string(), object.clone());
                i += m[0].len();
                continue;
            }
            let prev = if i > 0 { b[i - 1] } else { b' ' };
            let in_popup = scopes
                .iter()
                .any(|(_, o)| o.as_ref().is_some_and(|o| popups.contains(o)));
            let key = |target: &str| {
                target
                    .strip_prefix("root.")
                    .or_else(|| target.strip_prefix("parent."))
                    .unwrap_or(target)
                    .to_string()
            };
            let root_of = |target: &str| -> String {
                if matches!(prev, b'.' | b']') {
                    qml_chain_root(&code, i).to_string()
                } else {
                    target.split('.').next().unwrap_or_default().to_string()
                }
            };
            if let Some(m) = self.keyed.captures(rest) {
                found.push((key(&m[1]), line_of(i), in_popup));
                i += m[0].len();
                continue;
            }
            if let Some(m) = self.assign.captures(rest)
                && !matches!(code.as_bytes().get(i + m[0].len()), Some(b'=' | b'>'))
            {
                let target = &m[1];
                let before = &code[code[..i].rfind('\n').map_or(0, |n| n + 1)..i];
                let declared = {
                    let t: Vec<&str> = before.split_whitespace().collect();
                    t.last() == Some(&"property") || (t.len() >= 2 && t[t.len() - 2] == "property")
                };
                let last = target.rsplit('.').next().unwrap_or_default();
                if !matches!(prev, b'=' | b'!' | b'<' | b'>')
                    && !declared
                    && !local(&root_of(target), &scopes)
                    && !last.is_empty()
                    && !last.as_bytes()[0].is_ascii_digit()
                {
                    let value = qml_statement(&rest[m[0].len()..]);
                    if !self.constant.is_match(value)
                        && (qml_name_like(last)
                            || self.person.is_match(value)
                            || self.model.is_match(value))
                    {
                        found.push((key(target), line_of(i), in_popup));
                    }
                }
                i += m[0].len();
                continue;
            }
            if let Some(m) = self.push.captures(rest) {
                let target = &m[1];
                if !local(&root_of(target), &scopes) {
                    let arg = qml_statement(&rest[m[0].len() - 1..]);
                    if self.person.is_match(arg)
                        || self.model.is_match(arg)
                        || qml_name_like(target.rsplit('.').next().unwrap_or_default())
                    {
                        found.push((key(target), line_of(i), in_popup));
                    }
                }
                i += m[0].len();
                continue;
            }
            let len = rest
                .find(|ch: char| !ch.is_ascii_alphanumeric() && ch != '_')
                .unwrap_or(rest.len());
            i += len.max(1);
        }
        // (A copy into a popup by its id: the id may be declared further
        // down.)
        found
            .into_iter()
            .map(|(key, line, in_popup)| {
                let head = key.split('.').next().unwrap_or_default();
                let by_id = key.contains('.') && ids.get(head).is_some_and(|t| popups.contains(t));
                QmlSite {
                    key,
                    line,
                    in_popup: in_popup || by_id,
                }
            })
            .collect()
    }
}

/// The QML types that are popups: Qt's, and every file whose root object
/// is one (`files`: each file's type and its source).
fn qml_popup_types(files: &[(String, String)]) -> std::collections::BTreeSet<String> {
    let root = regex::Regex::new(r"(?m)^([A-Z][\w.]*)\s*\{").unwrap();
    let mut roots: Vec<(String, String)> = files
        .iter()
        .filter_map(|(t, src)| {
            let code = qml_code(src);
            let r = root.captures(&code)?;
            Some((
                t.clone(),
                r[1].rsplit('.').next().unwrap_or_default().to_string(),
            ))
        })
        .collect();
    // (And a file's own components: `component KeyedMenu: Popup {`.)
    let inline =
        regex::Regex::new(r"(?m)^\s*component\s+([A-Z]\w*)\s*:\s*([A-Z][\w.]*)\s*\{").unwrap();
    for (_, src) in files {
        for c in inline.captures_iter(&qml_code(src)) {
            roots.push((
                c[1].to_string(),
                c[2].rsplit('.').next().unwrap_or_default().to_string(),
            ));
        }
    }
    let mut popups: std::collections::BTreeSet<String> =
        ["Popup", "Menu", "Dialog", "Drawer", "ToolTip"]
            .into_iter()
            .map(String::from)
            .collect();
    loop {
        let more: Vec<String> = roots
            .iter()
            .filter(|(t, r)| !popups.contains(t) && popups.contains(r))
            .map(|(t, _)| t.clone())
            .collect();
        if more.is_empty() {
            return popups;
        }
        popups.extend(more);
    }
}

/// The code a QML file runs on a masking change (comments out): its
/// maskingGeneration handlers' bodies and the bodies of the functions they
/// call.
fn qml_masking_handlers(src: &str) -> String {
    let code = qml_code(src);
    let body_at = |open: usize| -> &str {
        let mut depth = 0;
        for (j, c) in code[open..].char_indices() {
            match c {
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        return &code[open..open + j + 1];
                    }
                }
                _ => {}
            }
        }
        &code[open..]
    };
    let mut out = String::new();
    for (at, _) in code.match_indices("MaskingGenerationChanged") {
        if let Some(open) = code[at..].find('{') {
            out.push_str(body_at(at + open));
        }
    }
    let called = regex::Regex::new(r"(\w+)\(").unwrap();
    let mut more = String::new();
    for m in called.captures_iter(&out) {
        let head = format!("function {}(", &m[1]);
        if let Some(at) = code.find(&head)
            && let Some(open) = code[at..].find('{')
        {
            more.push_str(body_at(at + open));
        }
    }
    out + &more
}

/// Every QML copy of a person (a property or field it assigns a name, an
/// MRI, an email or a photo, or a model of people, whatever it's called)
/// is classified by file and property (QML_NAME_COPIES): it lets go on a
/// masking change, lives in a popup the one path closes, is copied again
/// from a masked view, or holds none of a meeting's people. A new one fails
/// here until classified (TASK-0898).
#[test]
fn every_qml_copy_of_names_is_classified() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("qml");
    let mut files: Vec<(String, String)> = Vec::new();
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        let file = path.file_name().unwrap().to_string_lossy().to_string();
        if let Some(t) = file.strip_suffix(".qml") {
            files.push((t.to_string(), std::fs::read_to_string(&path).unwrap()));
        }
    }
    let popups = qml_popup_types(&files);
    let scan = QmlScan::new();
    let mut found: std::collections::BTreeMap<(String, String), Vec<QmlSite>> = Default::default();
    for (t, src) in &files {
        if t.starts_with("Harness") {
            continue;
        }
        for site in scan.sites(src, &popups) {
            found
                .entry((format!("{t}.qml"), site.key.clone()))
                .or_default()
                .push(site);
        }
    }
    let mut listed: std::collections::BTreeMap<(String, String), &QmlCopy> = Default::default();
    let source = |f: &str| {
        &files
            .iter()
            .find(|(t, _)| format!("{t}.qml") == f)
            .unwrap()
            .1
    };
    for (f, keys, class) in QML_OPAQUE_COPIES {
        let code = qml_code(source(f));
        for k in *keys {
            let assigned =
                regex::Regex::new(&format!(r"(?:^|[^\w.])(?:\w+\.)?{k}\s*=[^=>]")).unwrap();
            assert!(
                assigned.is_match(&code),
                "{f}: {k} is no longer assigned there"
            );
            assert!(
                !found.contains_key(&(f.to_string(), k.to_string())),
                "{f}: {k}: the scanner finds it now; move it to QML_NAME_COPIES"
            );
            listed.insert((f.to_string(), k.to_string()), class);
        }
    }
    for (f, keys, class) in QML_NAME_COPIES {
        for k in *keys {
            assert!(
                listed
                    .insert((f.to_string(), k.to_string()), class)
                    .is_none(),
                "{f}: {k} listed twice"
            );
        }
    }
    let new: Vec<_> = found
        .iter()
        .filter(|(k, _)| !listed.contains_key(*k))
        .map(|((f, k), sites)| format!("{f}:{} {k}", sites[0].line))
        .collect();
    assert!(
        new.is_empty(),
        "QML copies of people not classified in QML_NAME_COPIES: {new:?}"
    );
    let opaque: std::collections::BTreeSet<(String, String)> = QML_OPAQUE_COPIES
        .iter()
        .flat_map(|(f, keys, _)| keys.iter().map(|k| (f.to_string(), k.to_string())))
        .collect();
    let gone: Vec<_> = listed
        .keys()
        .filter(|k| !found.contains_key(*k) && !opaque.contains(*k))
        .collect();
    assert!(
        gone.is_empty(),
        "QML_NAME_COPIES lists copies no longer made: {gone:?}"
    );
    for ((f, k), class) in &listed {
        match class {
            LetGo(code, why) => assert!(
                !why.is_empty() && qml_masking_handlers(source(f)).contains(code),
                "{f}: {k}: its masking handler doesn't hold {code:?}"
            ),
            LetGoBy(other, code, why) => assert!(
                !why.is_empty() && qml_masking_handlers(source(other)).contains(code),
                "{f}: {k}: {other}'s masking handler doesn't hold {code:?}"
            ),
            InPopup(why) => {
                let outside: Vec<usize> = found[&(f.clone(), k.clone())]
                    .iter()
                    .filter(|s| !s.in_popup)
                    .map(|s| s.line)
                    .collect();
                assert!(
                    !why.is_empty() && outside.is_empty(),
                    "{f}: {k} is copied outside a popup at lines {outside:?}"
                );
            }
            InPopupOf(popup, why) => assert!(
                !why.is_empty()
                    && popups.contains(*popup)
                    && qml_code(source(f)).contains(&format!("{popup} {{")),
                "{f}: {k}: no {popup} popup there"
            ),
            Reloaded(why) | NotMeeting(why) => assert!(!why.is_empty()),
        }
    }
}

/// The QML copy audit's scanner, red-drilled: a copy made under any name
/// from a person's fields is found, a function's own variable and a
/// binding aren't, and a copy inside a popup is known as one (TASK-0898).
#[test]
fn the_qml_copy_scanner_finds_copies_by_value_and_scope() {
    let popups: std::collections::BTreeSet<String> =
        ["Popup".to_string(), "MenuPopup".to_string()].into();
    let scan = QmlScan::new();
    let src = r#"
Item {
    id: root
    property var stash: null
    property var label: ""
    // stash = p.name (a comment)
    function keep(p) {
        root.stash = { who: p.displayName }
        const mine = p.name; let a = 1, other = p.mri
        other = p.name
        label = "x = p.name"
        tally.push({ id: p.mri })
        root.held2 =
            p.displayName
        root.joined = others
            .map(o => o.name)
        root.labelled = `${p.displayName} (${p.email})`
    }
    readonly property string bound: someone.name
    onPicked: p => box.title = p.name
    MenuPopup {
        id: menu
        property var held: null
        function show(p) { held = p.email }
    }
    function open(p) { menu.who = p }
    function sync() { KeyedRows.sync(rowModel, root.rowStore, rowState, rows, "") }
}
"#;
    let sites: Vec<(String, bool)> = scan
        .sites(src, &popups)
        .into_iter()
        .map(|s| (s.key, s.in_popup))
        .collect();
    assert_eq!(
        sites,
        [
            ("stash".to_string(), false),
            ("tally".to_string(), false),
            ("held2".to_string(), false),
            ("joined".to_string(), false),
            ("labelled".to_string(), false),
            ("box.title".to_string(), false),
            ("held".to_string(), true),
            ("menu.who".to_string(), true),
            ("rowStore".to_string(), false),
        ]
    );
    assert!(qml_name_like("organizerName") && qml_name_like("who") && !qml_name_like("count"));
    let handler = "Item {\n    Connections { function onMaskingGenerationChanged() { root.reset() } }\n    function reset() { cache = [] }\n    function other() { kept = 1 }\n}\n";
    let code = qml_masking_handlers(handler);
    assert!(code.contains("cache = []") && !code.contains("kept = 1"));
}

/// A masking that hides more than before closes every open popup in every
/// window through one native path (but those that keep: keepOnMasking);
/// one that only learns a new attendee's name doesn't.
#[test]
fn a_tightening_closes_every_popup_through_one_path() {
    let r = roster("attendee");
    let attendee = mask_of(true, &r, ME, THREAD, "Attendee", "Attendee (%1)");
    let presenter = mask_of(
        true,
        &roster("presenter"),
        ME,
        THREAD,
        "Attendee",
        "Attendee (%1)",
    );
    assert!(tightens(None, &attendee));
    assert!(tightens(Some(&presenter), &attendee), "a demotion");
    assert!(!tightens(Some(&attendee), &presenter), "a promotion");
    assert!(!tightens(Some(&attendee), &attendee));
    // Someone shown as they are, now hidden.
    let mut r2 = roster("attendee");
    r2[3]["identity_masked"] = json!(true);
    let hidden = mask_of(true, &r2, ME, THREAD, "Attendee", "Attendee (%1)");
    assert!(tightens(Some(&attendee), &hidden));
    // The one path: taken where every view is published again.
    let backend = include_str!("backend.rs");
    let republish = body(backend, "pub(crate) fn republish_people_views()");
    assert!(republish.contains("if identity_mask::take_tightened() {"));
    assert!(republish.contains("ost_close_popups_for_masking()"));
    let native = include_str!("native.cpp");
    assert!(native.contains("extern \"C\" int ost_close_popups_for_masking() noexcept"));
    assert!(native.contains("o->property(\"keepOnMasking\").toBool()"));
}

/// Every QML copy of a person, by file and property, and how it stays as
/// the meeting allows (every_qml_copy_of_names_is_classified; TASK-0898).
const QML_NAME_COPIES: &[(&str, &[&str], QmlCopy)] = &[
    (
        "AddMembersDialog.qml",
        &["channelName", "teamName"],
        NotMeeting("the team or channel you add to"),
    ),
    (
        "AddMembersDialog.qml",
        &["staged", "dlg.members", "dlg.results", "dlg.staged"],
        NotMeeting("a team's or channel's members and the directory's people you add"),
    ),
    (
        "AdmitSuspectedDialog.qml",
        &["personName"],
        InPopup("a lobby person to admit"),
    ),
    (
        "AttendanceView.qml",
        &["minAttendees"],
        NotMeeting("an attendance filter's number"),
    ),
    (
        "AudioFlyout.qml",
        &["speaker"],
        NotMeeting("an audio device"),
    ),
    (
        "AudioSettingsPane.qml",
        &["speaker"],
        NotMeeting("an audio device"),
    ),
    (
        "AudioTestDialog.qml",
        &["speaker", "testedSpeakers"],
        NotMeeting("an audio device"),
    ),
    (
        "Avatar.qml",
        &["lookedUpName"],
        Reloaded(
            "looked up by the avatar's id from the session's names, again when they change (personNameReady); a hidden person's id is a token, so none is found",
        ),
    ),
    (
        "AvatarHost.qml",
        &["host.items"],
        NotMeeting("the Avatars app's avatars"),
    ),
    (
        "BreakoutRoomsPane.qml",
        &["settingsForm.managers"],
        Reloaded(
            "the room managers' ids only; their names are read from the masked roster (nameOf)",
        ),
    ),
    (
        "BreakoutSettingsDialog.qml",
        &["managers"],
        InPopup("the room managers an organizer picks (ids)"),
    ),
    (
        "BreakoutTab.qml",
        &["roomText.title", "roomText.initial", "deleteRoomAsk.title"],
        NotMeeting("a breakout room's name"),
    ),
    (
        "CalendarView.qml",
        &[
            "form.targetCalendars",
            "groupEdit",
            "from",
            "oofDialog.from",
            "meetNameRef.text",
        ],
        NotMeeting("calendars, groups, dates and a meeting's title"),
    ),
    (
        "CallHealthPane.qml",
        &["page"],
        NotMeeting("a call health page"),
    ),
    (
        "CallWindow.qml",
        &["breakoutNames", "win.breakoutNames"],
        LetGo(
            "win.breakoutNames = n",
            "the breakout rooms' names for people, made again from the masked roster",
        ),
    ),
    (
        "CallWindow.qml",
        &["privateTabs"],
        LetGo(
            "win.closePrivateTab(t.threadId)",
            "a private chat naming someone now hidden closes",
        ),
    ),
    (
        "CallWindow.qml",
        &["pendingPrivateChat"],
        LetGo(
            "win.pendingPrivateChat = null",
            "a private chat still being made with someone now hidden doesn't open",
        ),
    ),
    (
        "CallWindow.qml",
        &[
            "meetingReport.people",
            "meetingReport.organizer",
            "meetingReport.person",
        ],
        LetGo(
            "meetingReport.people = []; meetingReport.person = null; meetingReport.organizer = \"\"",
            "Report a concern closes and lets go of its people",
        ),
    ),
    (
        "CallWindow.qml",
        &[
            "spotlightAsk.who",
            "tileMenu.who",
            "roleAsk.who",
            "roleAsk.whoName",
        ],
        InPopup("the person a spotlight ask, a tile's menu or a role change is about"),
    ),
    (
        "CallWindow.qml",
        &["roomText.title", "roomText.initial", "deleteRoomAsk.title"],
        NotMeeting("a breakout room's name"),
    ),
    (
        "CallWindow.qml",
        &["sharedFrom"],
        NotMeeting("the monitor a share began on"),
    ),
    (
        "CallWindow.qml",
        &["win.transferringTo", "transferringTo"],
        NotMeeting("a 1:1 call's consulted person (a call, not a meeting)"),
    ),
    (
        "CallsView.qml",
        &["sending"],
        NotMeeting("your own quick message to a call history row's person or chat (0.6.1)"),
    ),
    (
        "CameraSettingsDialog.qml",
        &["cameraName"],
        NotMeeting("a camera"),
    ),
    (
        "CaptionsSettingsMenu.qml",
        &["languageMenu.items"],
        NotMeeting("caption languages"),
    ),
    (
        "CastWindow.qml",
        &["room"],
        NotMeeting("a room device to cast to"),
    ),
    ("ChannelAgentToast.qml", &["teamName"], NotMeeting("a team")),
    (
        "ChannelAudiencePopover.qml",
        &["people"],
        NotMeeting("a channel's audience"),
    ),
    (
        "ChannelEditDialog.qml",
        &["name", "dlg.name"],
        NotMeeting("a channel"),
    ),
    (
        "ChannelEmailDialog.qml",
        &["dlg.allowed", "dlg.domains"],
        NotMeeting("a channel's email settings"),
    ),
    (
        "ChannelFiles.qml",
        &["trail", "uploadNames"],
        NotMeeting("a folder trail, and the folders uploaded to"),
    ),
    (
        "ChannelMeetingsPane.qml",
        &["pane.roster", "pane.organizer", "marked"],
        NotMeeting(
            "a channel's meeting organizers (a filter you choose), and the one the arrows went to",
        ),
    ),
    (
        "ChannelMenu.qml",
        &["leaveDialog.lastOwner"],
        NotMeeting("whether you're a team's last owner"),
    ),
    (
        "ChannelMenu.qml",
        &["teamName"],
        NotMeeting("the team whose channel a dialog was opened for"),
    ),
    ("ChannelPageTab.qml", &["pageName"], NotMeeting("a page")),
    (
        "ChannelPosts.qml",
        &["rattach.context"],
        Reloaded(
            "the chat's last three messages as it shows them (masked), read again each time the attach menu opens",
        ),
    ),
    (
        "ChannelPosts.qml",
        &["postStore", "card.shownStore"],
        Reloaded(
            "a channel's or a meeting chat's posts as published (masked), row by row: a changed one is read again",
        ),
    ),
    (
        "ChannelWindow.qml",
        &["compose.quote"],
        NotMeeting("a channel post's quote (a channel's posts, not a meeting chat)"),
    ),
    (
        "ChatKeysTest.qml",
        &["community"],
        NotMeeting("a test's community"),
    ),
    (
        "ChatList.qml",
        &["drag"],
        NotMeeting("a chat row being dragged, as the chat list shows it"),
    ),
    (
        "ChatList.qml",
        &["chatReport.people"],
        InPopupOf(
            "MeetingReportDialog",
            "a meeting chat's people for Report a concern, as the masking publishes them",
        ),
    ),
    (
        "ChatList.qml",
        &["channelMenu.teamName"],
        NotMeeting("a team"),
    ),
    (
        "ChatSharedTab.qml",
        &["by"],
        NotMeeting("your own id as a file dialog opens"),
    ),
    (
        "ChatWindow.qml",
        &["win.chatName"],
        NotMeeting("the new name you gave the chat in its window"),
    ),
    (
        "ClipEffectPanels.qml",
        &["fx.backdrop"],
        NotMeeting("a video clip's backdrop"),
    ),
    (
        "CloudPicker.qml",
        &[
            "trail",
            "dlg.trail",
            "dlg.rows",
            "dlg.people",
            "dlg.mediaNames",
            "dlg.openWhenListed",
        ],
        NotMeeting("files and the directory"),
    ),
    (
        "ComposeBox.qml",
        &["rosterFound"],
        NotMeeting(
            "a team's or channel's roster for @ suggestions (eventsRequest mentionPeople), not a meeting's",
        ),
    ),
    (
        "ComposeBox.qml",
        &["editFiles"],
        NotMeeting("your own message's files, being edited"),
    ),
    (
        "ComposeBox.qml",
        &["editLoop", "editLocalFiles"],
        NotMeeting("a Loop component or files"),
    ),
    (
        "ComposeBox.qml",
        &["input.cursorPosition", "marked", "mentionPicker.marked"],
        NotMeeting("a cursor position, and the @ suggestion the arrows went to"),
    ),
    (
        "ComposeBox.qml",
        &["botMenu"],
        NotMeeting("a bot's commands"),
    ),
    (
        "ConfirmDialog.qml",
        &["contentItem.Accessible.name"],
        InPopup("its own title and text, bound, for a screen reader"),
    ),
    (
        "ContextlessDialog.qml",
        &["fresh"],
        NotMeeting("the directory's people and your chats"),
    ),
    (
        "Conversation.qml",
        &["cloudAttach.context"],
        Reloaded(
            "the chat's last three messages as it shows them (masked), read again each time the attach menu opens",
        ),
    ),
    (
        "Conversation.qml",
        &["participants.visible"],
        NotMeeting("the participants pane's visibility"),
    ),
    (
        "Conversation.qml",
        &["windowMembers"],
        LetGo(
            "root.loadWindowChat()",
            "a chat window of its own asks for its members again, through the masking",
        ),
    ),
    (
        "Conversation.qml",
        &["quoting"],
        LetGo(
            "root.quoting = m ?",
            "a quote waiting in the compose box, as the message shows now",
        ),
    ),
    (
        "Conversation.qml",
        &["msgLoop.name", "embedLoop.name"],
        NotMeeting("a Loop component"),
    ),
    ("Conversation.qml", &["botConfig"], NotMeeting("a bot")),
    (
        "Conversation.qml",
        &["renameField.text", "renameDialog.failure"],
        NotMeeting("a tab"),
    ),
    (
        "Conversation.qml",
        &["addPeople.members", "member"],
        InPopup("the chat's members for Add people and the member being removed"),
    ),
    (
        "CoreAppWindow.qml",
        &["chatName", "tabConfig.placeName"],
        NotMeeting("an app's chat and place"),
    ),
    (
        "CreateChannelDialog.qml",
        &["teamName", "memberStep.pendingName", "dlg.name", "name"],
        NotMeeting("a new channel and its members"),
    ),
    ("CreateFiles.qml", &["lastMade"], NotMeeting("a file")),
    (
        "CreateTeamDialog.qml",
        &[
            "channelNames",
            "nameField.text",
            "lastName",
            "dlg.pickMembers",
            "dlg.channelNames",
            "customPage.names",
        ],
        NotMeeting("a new team and its members"),
    ),
    (
        "CustomEmojiAdd.qml",
        &["sourceName"],
        NotMeeting("an emoji's file"),
    ),
    (
        "DetailsPane.qml",
        &["feedStore"],
        NotMeeting("a file's activity and comments"),
    ),
    (
        "DiscoverView.qml",
        &["card.quote"],
        NotMeeting("a post's quote (Discover's posts, not a meeting chat)"),
    ),
    (
        "EditTeamDialog.qml",
        &["nameField.text"],
        NotMeeting("a team"),
    ),
    (
        "EventsView.qml",
        &[
            "uninstallDialog.title",
            "form.templateName",
            "allOptions.people",
            "collection",
            "collectionPeople",
            "collName.text",
            "collAdd.members",
            "person",
            "from",
            "presenters",
            "attendees",
            "form.presenters",
            "form.attendees",
            "edSender.text",
            "people",
        ],
        NotMeeting("the Teams events you organize (their people as you set them)"),
    ),
    (
        "FeedbackWindow.qml",
        &["contact"],
        NotMeeting("your own contact"),
    ),
    (
        "FileActions.qml",
        &[
            "pendingShortcut",
            "picker.peopleFound",
            "fileRequest.found",
            "ext",
            "nameInput.text",
            "suggNames",
            "people",
            "searchPeople",
            "shown",
            "trail",
            "pk.person",
            "pk.trail",
        ],
        NotMeeting("files and the directory"),
    ),
    (
        "FindPane.qml",
        &["pane.person", "marked"],
        NotMeeting("a filter you chose, and the person the arrows went to"),
    ),
    (
        "GroupPictureDialog.qml",
        &["chatName"],
        NotMeeting("a chat's name"),
    ),
    (
        "HoverCard.qml",
        &["pendingName", "who", "fallbackName"],
        InPopup("the hover card's person; Main.qml invalidates it on every masking change too"),
    ),
    (
        "ImageLightbox.qml",
        &["sender"],
        LetGoBy(
            "Main.qml",
            "imageLightbox.sender = m ?",
            "the picture viewer's sender, named again from the message as it shows now",
        ),
    ),
    (
        "KeptBoxes.qml",
        &["keptName"],
        NotMeeting("your own name, to see the sign-out (0.6.2, TASK-0978)"),
    ),
    (
        "LoopChromeBar.qml",
        &["title"],
        NotMeeting("a Loop component"),
    ),
    (
        "Main.qml",
        &["picked"],
        NotMeeting("the people you pick for a new chat"),
    ),
    (
        "Main.qml",
        &["chatBackend.currentChatName"],
        NotMeeting("a chat's name"),
    ),
    (
        "Main.qml",
        &[
            "btPairDialog.deviceName",
            "selectedFile",
            "window.tenantRoomOnJoin",
            "addedRoomName",
        ],
        NotMeeting("a device, a file or a room device"),
    ),
    (
        "Main.qml",
        &["imageLightbox.sender"],
        LetGo(
            "imageLightbox.sender = m ?",
            "the picture viewer's sender, named again from the message as it shows now",
        ),
    ),
    (
        "Main.qml",
        &[
            "window.manage",
            "tabConfig.placeName",
            "pendingUse",
            "conversation.tab",
        ],
        NotMeeting("a team, an app's place or a tab"),
    ),
    (
        "Main.qml",
        &["imageLightbox.from"],
        NotMeeting("a date formatter"),
    ),
    (
        "ManageAppsView.qml",
        &["title", "body"],
        NotMeeting("an app"),
    ),
    (
        "ManageChannel.qml",
        &["page.members"],
        NotMeeting("a channel's members"),
    ),
    (
        "MeetingForm.qml",
        &[
            "location",
            "hideAttendees",
            "required",
            "optional",
            "roomsKnown",
            "peopleKnown",
            "removedPlaces",
            "channel",
            "forwardDialog.people",
            "meetingOptions.people",
        ],
        NotMeeting("the meeting form you fill in (your invitees)"),
    ),
    (
        "MeetingPeoplePicker.qml",
        &["marked"],
        NotMeeting(
            "the invitee the arrows went to in the organizer's own options, whose masking never tightens",
        ),
    ),
    (
        "MeetingRecapsView.qml",
        &["people"],
        InPopup("a recap's people list"),
    ),
    (
        "MeetingTabDialog.qml",
        &["names", "field.text", "failure"],
        NotMeeting("tab names"),
    ),
    (
        "MembersView.qml",
        &["view.members"],
        NotMeeting("a team's members"),
    ),
    (
        "MessageHost.qml",
        &["items"],
        InPopup("the Read by list's readers; MessageHost's masking handler closes it too"),
    ),
    (
        "MessageHost.qml",
        &["overflowUsers"],
        InPopupOf(
            "WhoReacted",
            "who reacted; MessageHost's masking handler closes it and lets go of its list too",
        ),
    ),
    (
        "ModeratorsDialog.qml",
        &["local", "dlg.results", "dlg.local"],
        NotMeeting("the moderators you pick from the directory"),
    ),
    (
        "NewChat.qml",
        &["picked"],
        NotMeeting("the people you pick for a new chat"),
    ),
    ("OdspCopilotPane.qml", &["fileName"], NotMeeting("a file")),
    (
        "OdspCopilotWeb.qml",
        &["web.pane.commandsSeen"],
        NotMeeting("a page's commands"),
    ),
    (
        "OneDriveShare.qml",
        &["fileName", "suggestions", "person", "ask", "picked"],
        NotMeeting("a file's sharing"),
    ),
    (
        "OneDriveView.qml",
        &["details.folder", "person", "selectedIds"],
        NotMeeting("a file's people"),
    ),
    (
        "OutlookFormPane.qml",
        &["pane.query"],
        NotMeeting("a search"),
    ),
    (
        "PaPane.qml",
        &["pickedNames"],
        NotMeeting("Power Automate's picks"),
    ),
    (
        "PeoplePane.qml",
        &["picker.numberAsked", "picker.results", "markedMri"],
        NotMeeting("the add-people picker's directory search, and the option the arrows went to"),
    ),
    (
        "PeoplePane.qml",
        &["who", "participantMenu.who"],
        InPopup("the participant menu's person"),
    ),
    (
        "PeoplePane.qml",
        &["rosterStore"],
        Reloaded(
            "the roster as published (masked), row by row: a changed name is read again (tst_people_pane_keys.qml)",
        ),
    ),
    (
        "PeoplePane.qml",
        &["rowStore"],
        InPopup("the menus' rows: what they do, nobody's name"),
    ),
    (
        "PeopleTagPicker.qml",
        &["picked", "marked"],
        NotMeeting("the people you pick for a tag, and the match the arrows went to"),
    ),
    (
        "PeopleView.qml",
        &[
            "view",
            "catFlyout.contact",
            "addDialog.results",
            "person",
            "fFirst.text",
            "contact",
            "fEmail.text",
        ],
        NotMeeting("your contacts"),
    ),
    (
        "PendingRequestsView.qml",
        &["asked"],
        NotMeeting("the people who asked to join a team, by their ids"),
    ),
    (
        "PersonalCloudPicker.qml",
        &["path"],
        NotMeeting("a folder trail"),
    ),
    (
        "PersonalEventPage.qml",
        &["fPeople", "peopleKnown", "optionsDialog.people", "who"],
        NotMeeting("your own event's people"),
    ),
    (
        "PersonalFilesTab.qml",
        &["by", "conflictDialog.name"],
        NotMeeting("your own id as a file dialog opens, and a file"),
    ),
    (
        "PersonalPeopleView.qml",
        &["blockDialog.person", "deleteDialog.person"],
        NotMeeting("your contacts"),
    ),
    (
        "PostBody.qml",
        &["postLoop.name", "fluidLoop.name"],
        NotMeeting("a Loop component"),
    ),
    (
        "PostThread.qml",
        &["cloudAttach.context"],
        Reloaded(
            "the chat's last three messages as it shows them (masked), read again each time the attach menu opens",
        ),
    ),
    (
        "PostThread.qml",
        &["compose.quote"],
        NotMeeting("a channel post's quote (a channel's posts, not a meeting chat)"),
    ),
    (
        "PostThread.qml",
        &["win.replyStore"],
        Reloaded("a post's replies as published (masked), row by row: a changed one is read again"),
    ),
    (
        "PreJoin.qml",
        &["prejoinPeople", "win.prejoinPeople"],
        Reloaded(
            "the pre-join screen's people, masked as published (scrub_prejoin) and sent again with each update",
        ),
    ),
    ("PreJoin.qml", &["room"], NotMeeting("a room device nearby")),
    (
        "ProfileCard.qml",
        &["who"],
        InPopup(
            "the profile card's person (a hidden person's profile is refused: request_profile)",
        ),
    ),
    (
        "RecapShareDialog.qml",
        &["picked", "suggestions"],
        NotMeeting("the people you share a recap with, from the directory"),
    ),
    (
        "RecapWindow.qml",
        &["lastName"],
        NotMeeting("your summary templates' names (the recap itself reloads: reloadForMasking)"),
    ),
    (
        "SearchView.qml",
        &[
            "person",
            "query",
            "personKeywords",
            "inPlace",
            "from",
            "personPop.picked",
            "personPop.from",
        ],
        NotMeeting("filters you chose"),
    ),
    ("SectionDialog.qml", &["from"], NotMeeting("a section")),
    (
        "SettingsView.qml",
        &[
            "window.appBarNames",
            "chanNotifyDialog.teamName",
            "buildingField.text",
            "query",
            "cgPage.full",
        ],
        NotMeeting("settings"),
    ),
    (
        "ShareChannelDialog.qml",
        &["dlg.results"],
        NotMeeting("the directory's people you share a channel with"),
    ),
    (
        "ShareFileDialog.qml",
        &["fileName", "noAccess", "members", "grantLimit"],
        NotMeeting("a file, and who of the picked can't open it (ids, no names)"),
    ),
    (
        "StoreView.qml",
        &["yourApps", "teamsCart"],
        NotMeeting("apps"),
    ),
    (
        "TabConfigDialog.qml",
        &["nameField.text", "app", "failure"],
        NotMeeting("a tab"),
    ),
    (
        "TabWindow.qml",
        &["item.teamName", "item.myName"],
        NotMeeting("your own name and a team"),
    ),
    (
        "TagDialog.qml",
        &[
            "nameField.text",
            "picked",
            "existing",
            "dlg.picked",
            "dlg.results",
        ],
        NotMeeting("a tag's members"),
    ),
    (
        "TagsView.qml",
        &["view.people"],
        NotMeeting("a tag's members"),
    ),
    ("TeamActionDialog.qml", &["teamName"], NotMeeting("a team")),
    (
        "TeamAppsView.qml",
        &["from"],
        NotMeeting("the team or chat an app belongs to"),
    ),
    (
        "TeamSettingsView.qml",
        &["open"],
        NotMeeting("a team's settings sections"),
    ),
    (
        "TitleBar.qml",
        &[
            "slashCmd",
            "slashPerson",
            "topPeople",
            "field.text",
            "marked",
        ],
        NotMeeting(
            "go-to and search people (the directory), and the person the arrows went to in the status note's @ list",
        ),
    ),
    (
        "TransferDialog.qml",
        &["chosen"],
        NotMeeting("the person you transfer a call to"),
    ),
    (
        "VideoClipRecorder.qml",
        &["from"],
        NotMeeting("a clip's source"),
    ),
    (
        "VideoTileMenu.qml",
        &["who"],
        InPopup("a video tile's person"),
    ),
    (
        "VoicemailTransferPicker.qml",
        &["markedMri"],
        NotMeeting("the suggestion the arrows went to, from a search of the directory"),
    ),
    (
        "WebAuthDialog.qml",
        &["stateName"],
        NotMeeting("a sign-in state"),
    ),
    (
        "WhoReacted.qml",
        &["fetched", "metrics.text"],
        InPopup("who reacted, and the width of their names"),
    ),
    (
        "WorkflowsDialog.qml",
        &["chatName", "channelName", "teamName"],
        NotMeeting("a team, channel or chat"),
    ),
];

/// QML copies of people the scanner can't know by their name or value (a
/// backend answer kept whole: `smartReplies = JSON.parse(json)`): #425's
/// manual sweep found them, and each must still be assigned where it says
/// (every_qml_copy_of_names_is_classified; TASK-0898).
const QML_OPAQUE_COPIES: &[(&str, &[&str], QmlCopy)] = &[
    (
        "CallWindow.qml",
        &["controlAlert"],
        LetGo(
            "win.controlAlert = null",
            "a give or take control alert naming someone now hidden goes",
        ),
    ),
    (
        "CallWindow.qml",
        &["dropPeer"],
        NotMeeting("a 1:1 call's other person"),
    ),
    (
        "CallWindow.qml",
        &["reactions"],
        Reloaded("reactions by the reacting person's id (no names), sent again with each update"),
    ),
    (
        "CloudAttach.qml",
        &["pending"],
        NotMeeting("files being attached"),
    ),
    (
        "Conversation.qml",
        &["smartReplies"],
        LetGo(
            "root.smartReplies = null",
            "suggested replies, masked as published, go (the next message asks again)",
        ),
    ),
    (
        "Conversation.qml",
        &["recapWindows"],
        LetGo(
            "w.reloadForMasking()",
            "every open recap loads again through the masking",
        ),
    ),
    (
        "PeopleView.qml",
        &["markedKey"],
        NotMeeting("the directory's match the arrows went to, in Add to contacts"),
    ),
    (
        "MeetingRecapsView.qml",
        &["podcasts"],
        LetGo(
            "root.loadPodcasts()",
            "an audio recap's list, scrubbed as published (scrub_with_every_mask) and read again",
        ),
    ),
    (
        "MeetingRecapsView.qml",
        &["transcriptCues"],
        LetGo(
            "root.transcriptCues = []",
            "an audio recap's captions, read again",
        ),
    ),
    (
        "Main.qml",
        &["activityPost", "activityMeeting"],
        NotMeeting("a channel post and a calendar event Activity opens, not a meeting chat's view"),
    ),
    (
        "MessageHost.qml",
        &["whoPending"],
        LetGo(
            "whoPending = null",
            "a who-reacted list about to open from a hover doesn't",
        ),
    ),
];

/// The type a QML file's root object is (its first line at column 0 that
/// opens an object: "Popup {").
fn qml_root(src: &str) -> &str {
    src.lines()
        .find_map(|l| {
            let name = l
                .strip_suffix('{')
                .or_else(|| l.split_once(" {").map(|(n, _)| n))?;
            let name = name.trim_end();
            (l.starts_with(|c: char| c.is_ascii_uppercase())
                && l[name.len()..].starts_with(" {")
                && name.chars().all(|c| c.is_ascii_alphabetic() || c == '.'))
            .then_some(name)
        })
        .unwrap_or_default()
}

/// Whether `s` holds `name {` with no identifier character (or a dot, with
/// `dot`) right before it.
fn has_object(s: &str, name: &str, dot: bool) -> bool {
    let pat = format!("{name} {{");
    s.match_indices(&pat).any(|(i, _)| {
        s[..i]
            .chars()
            .next_back()
            .is_none_or(|c| !(c.is_ascii_alphanumeric() || c == '_' || (dot && c == '.')))
    })
}

/// Every popup (a file whose root is a Popup, Dialog or Menu, or one
/// declared in another file) that holds typed input (a TextField,
/// TextArea, TextEdit or TextInput, or a component built on one) says
/// whether it closes when a meeting's masking tightens (`keepOnMasking`,
/// with why): the one path closes every open popup but those that keep,
/// and none that holds something typed is closed by default unseen
/// (TASK-0642).
#[test]
fn every_popup_with_typed_input_says_whether_it_keeps_on_masking() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("qml");
    let mut files: Vec<(String, String)> = Vec::new();
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        let file = path.file_name().unwrap().to_string_lossy().to_string();
        if let Some(name) = file.strip_suffix(".qml") {
            files.push((name.to_string(), std::fs::read_to_string(&path).unwrap()));
        }
    }
    let popup = |s: &str| matches!(qml_root(s), "Popup" | "Dialog" | "Menu");
    let builtin = |s: &str| {
        ["TextField", "TextArea", "TextEdit", "TextInput"]
            .iter()
            .any(|t| has_object(s, t, false))
    };
    let widgets: Vec<String> = files
        .iter()
        .filter(|(_, s)| {
            !popup(s)
                && !matches!(qml_root(s), "Window" | "QtObject" | "ApplicationWindow")
                && builtin(s)
        })
        .map(|(n, _)| n.clone())
        .collect();
    let typed = |b: &str| builtin(b) || widgets.iter().any(|w| has_object(b, w, true));
    let mut missing = Vec::new();
    let mut seen = 0;
    for (name, s) in &files {
        if name.starts_with("Harness") {
            continue;
        }
        if popup(s) {
            if typed(s) {
                seen += 1;
                if !s.contains("keepOnMasking") {
                    missing.push(format!("{name}.qml"));
                }
            }
            continue;
        }
        for kind in ["Popup", "Dialog", "Menu"] {
            let pat = format!("{kind} {{");
            for (at, _) in s.match_indices(&pat) {
                if s[..at]
                    .chars()
                    .next_back()
                    .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.')
                {
                    continue;
                }
                let mut depth = 1;
                let mut end = at + pat.len();
                for (i, c) in s[end..].char_indices() {
                    match c {
                        '{' => depth += 1,
                        '}' => depth -= 1,
                        _ => {}
                    }
                    if depth == 0 {
                        end += i + 1;
                        break;
                    }
                }
                let block = &s[at..end.min(s.len())];
                if typed(block) {
                    seen += 1;
                    if !block.contains("keepOnMasking") {
                        let line = s[..at].matches('\n').count() + 1;
                        missing.push(format!("{name}.qml:{line}"));
                    }
                }
            }
        }
    }
    assert!(
        seen > 50,
        "only {seen} popups with typed input found: the scan is broken"
    );
    assert!(
        missing.is_empty(),
        "popups with typed input that don't say keepOnMasking: {missing:?}"
    );
}

/// An imBack (a hero, thumbnail or list card's button, a bot's suggested
/// imBack) goes as you as the bot gave it: the view's copy is masked, and
/// the backend maps it back to the stored one (item_as_sent), as a
/// messageBack's is (Codex).
#[test]
fn an_im_back_goes_as_the_bot_gave_it() {
    use crate::backend::chat::{card_pairs, card_restored};
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    set(mask(true, "attendee"));
    let raw = json!([{ "id": "1", "sender_mri": "28:bot",
        "cards": [{ "content": { "title": "Tasks", "buttons": [
            { "type": "imBack", "title": "Assign Ann Lee", "value": "assign Ann Lee" } ] } }],
        "suggested": [{ "title": "Ping Ann Lee", "kind": "imBack", "text": "ping Ann Lee" }] }]);
    let masked: Value = serde_json::from_str(&scrub_chat_json(THREAD, &raw.to_string())).unwrap();
    let pairs = card_pairs(&raw[0], &masked[0]);
    let button = masked[0]["cards"][0]["content"]["buttons"][0].clone();
    assert!(!button.to_string().contains("Ann Lee"), "{button}");
    let (sent, _) = card_restored(&pairs, button, json!({}));
    assert_eq!(sent["value"], "assign Ann Lee");
    let suggested = masked[0]["suggested"][0].clone();
    assert!(!suggested.to_string().contains("Ann Lee"), "{suggested}");
    let (sent, _) = card_restored(&pairs, suggested, json!({}));
    assert_eq!(sent["text"], "ping Ann Lee");
    // Every imBack goes through it: a chat's cards, a post's, and a bot's
    // suggested imBack.
    let conversation = include_str!("../qml/Conversation.qml");
    assert_eq!(
        conversation
            .matches(
                "onImBack: b => botCards.imBackButton(b, msg.modelData, cardLoader.index, \"\")"
            )
            .count(),
        2
    );
    let actions = include_str!("../qml/BotCardActions.qml");
    assert!(actions.contains("root.chatApi.itemAsSent(JSON.stringify(root.cardTarget(m, postId)), root.cardInvokeTag + key,"));
    let post = include_str!("../qml/PostBody.qml");
    assert_eq!(
        post.matches("onImBack: b => root.actions.imBackButton(b, root.message,")
            .count(),
        2
    );
    for card in [
        include_str!("../qml/HeroCard.qml"),
        include_str!("../qml/ListCard.qml"),
    ] {
        assert!(card.contains("else if (t === \"imback\") card.imBack(b)"));
    }
    let main = include_str!("../qml/Main.qml");
    assert_eq!(main.matches("Backends.chat.itemAsSent(").count(), 2);
    assert!(!main.contains("esc(action.text)"));
    // The card version a request is about is the same for every request on
    // the card, whichever view's form its op takes.
    use crate::backend::chat::card_shown_key;
    assert_eq!(card_shown_key("conv-invoke-12:1:0"), "conv-invoke-12:1:0");
    assert_eq!(
        card_shown_key("card-invoke-34:7|refresh:1:0"),
        "card-invoke-34:1:0"
    );
    assert_eq!(card_shown_key("card-invoke-34:8|1:0"), "card-invoke-34:1:0");
    forget();
}

/// A reduced recorder's participant-list lookup that fails (a timeout, a
/// 503) is forgotten as asked and tried again a few times while its call
/// is still the one shown, not left asked about with no answer (Codex).
#[test]
fn a_failed_recorder_lookup_is_tried_again() {
    use crate::backend::{COMPLIANCE_ASKED, compliance_retry_delay, forget_compliance_asked};
    assert!(compliance_retry_delay(0).is_some());
    assert!(compliance_retry_delay(2).is_some());
    assert!(compliance_retry_delay(3).is_none(), "bounded");
    *COMPLIANCE_ASKED.lock().unwrap() = ("call-a".into(), vec!["28:bot1".into(), "28:bot2".into()]);
    forget_compliance_asked("call-b", &["28:bot1".to_string()]);
    assert_eq!(
        COMPLIANCE_ASKED.lock().unwrap().1.len(),
        2,
        "another call's"
    );
    forget_compliance_asked("call-a", &["28:bot1".to_string()]);
    assert_eq!(
        COMPLIANCE_ASKED.lock().unwrap().1,
        vec!["28:bot2".to_string()]
    );
    *COMPLIANCE_ASKED.lock().unwrap() = (String::new(), Vec::new());
    let src = include_str!("backend.rs");
    let at = src.find("async fn fetch_compliance_of(").unwrap();
    let body = &src[at..];
    let body = &body[..body.find("\n}\n").unwrap()];
    assert_eq!(
        body.matches("retry_compliance_of(").count(),
        3,
        "both failures retry, and a reply that leaves a bot unresolved"
    );
    assert!(body.contains("compliance_lookup_logic::Answer { found, missing } ="));
    assert!(body.contains("retry_compliance_of(&qt, missing, call, attempt);"));
    let logic = include_str!("compliance_lookup_logic.rs");
    let answer = &logic[logic.find("pub(super) fn answer(").unwrap()..];
    let answer = &answer[..answer.find("\n}\n").unwrap()];
    assert!(answer.contains("let missing = unresolved_compliance_bots(bots, &found,"));
    // A bot the answer resolves isn't asked again; one it leaves out is,
    // unless it left meanwhile.
    use crate::backend::unresolved_compliance_bots;
    let bots = vec!["28:a".to_string(), "28:b".to_string(), "28:c".to_string()];
    let found = vec![teams_cli::calling::compliance::ComplianceRecording {
        bot: "28:a".into(),
        ..Default::default()
    }];
    assert_eq!(
        unresolved_compliance_bots(&bots, &found, |b| b == "28:c"),
        vec!["28:b".to_string()]
    );
    let at = src.find("fn retry_compliance_of(").unwrap();
    let retry = &src[at..at + 1400];
    assert!(retry.contains("forget_compliance_asked(&call, &bots);"));
    assert!(retry.contains("compliance_call_key(&slot).as_deref() == Some(call.as_str())"));
}

/// Two cards on one message whose inputs show alike ("Attendee" for two
/// hidden defaults): an action on one maps back to its own card's values,
/// not the first match in the message (Codex).
#[test]
fn a_cards_inputs_map_back_to_that_card_alone() {
    use crate::backend::chat::{card_pairs, card_restored, shown_card_index};
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    let mut r = roster("attendee");
    r[2]["identity_masked"] = json!(true);
    r[2]["unmasked_name"] = json!("");
    set(mask_of(true, &r, ME, THREAD, "Attendee", "Attendee (%1)"));
    let card = |who: &str| {
        json!({ "content": { "type": "AdaptiveCard", "body": [
        { "type": "Input.Text", "id": "assignee", "value": who } ],
        "actions": [{ "type": "Action.Submit", "title": "Assign" }] } })
    };
    let raw =
        json!([{ "id": "1", "sender_mri": "28:bot", "cards": [card("Ann Lee"), card("Bob Ray")] }]);
    let masked: Value = serde_json::from_str(&scrub_chat_json(THREAD, &raw.to_string())).unwrap();
    assert_eq!(
        masked[0]["cards"][1]["content"]["body"][0]["value"],
        "Attendee"
    );
    let key = "card-invoke-9:1:1";
    let i = shown_card_index(key).unwrap();
    assert_eq!(i, 1);
    let pairs = card_pairs(&raw[0]["cards"][i], &masked[0]["cards"][i]);
    let action = masked[0]["cards"][1]["content"]["actions"][0].clone();
    let (_, inputs) = card_restored(&pairs, action, json!({ "assignee": "Attendee" }));
    assert_eq!(inputs["assignee"], "Bob Ray");
    let src = include_str!("backend_chat.rs");
    assert!(src.contains(".and_then(shown_card_index)"));
    forget();
}

/// The version of a card kept to map its actions back is the one the view
/// keeps: an older request's answer arriving after a newer one's doesn't
/// replace it, nor does an answer to a request made before the masking
/// changed (BotCardActions drops both; Codex).
#[test]
fn the_card_kept_for_mapping_back_is_the_one_the_view_keeps() {
    use crate::backend::chat::{card_request_seq, newer_card_request};
    assert_eq!(card_request_seq("card-invoke-34:7|refresh:1:0"), Some(7));
    assert_eq!(card_request_seq("card-invoke-34:12|1:0"), Some(12));
    assert_eq!(card_request_seq("conv-invoke-12:1:0"), None);
    assert!(newer_card_request(Some(8), Some(7)));
    assert!(
        !newer_card_request(Some(6), Some(7)),
        "an older answer after a newer one"
    );
    assert!(newer_card_request(Some(1), None));
    assert!(newer_card_request(None, Some(3)));
    let src = include_str!("backend_chat.rs");
    let at = src.find("pub fn card_invoke(").unwrap();
    let invoke = &src[at..at + 12000];
    assert!(invoke.contains("let generation = *self.masking_generation();"));
    assert!(invoke.contains("&& *this.masking_generation() == generation"));
    assert!(invoke.contains("&& newer_card_request(request_seq, kept_seq)"));
    let actions = include_str!("../qml/BotCardActions.qml");
    assert!(actions.contains("if (req && (root.installedSeqs[key] || 0) > req.seq) return"));
}

/// Sweep (TASK-0642), red-drilled: a private chat still being made with
/// someone the meeting now hides doesn't open, and an open one closes.
#[test]
fn sweep_a_private_chat_with_someone_now_hidden_closes_or_never_opens() {
    let window = include_str!("../qml/CallWindow.qml");
    let at = window
        .find("function onMaskingGenerationChanged() {")
        .unwrap();
    let handler = &window[at..at + 1400];
    assert!(
        handler.contains(
            "const hidden = id => win.people.some(p => p.id === id && p.identity_hidden)"
        )
    );
    assert!(
        handler.contains("if (t.members.some(m => hidden(m.id))) win.closePrivateTab(t.threadId)")
    );
    assert!(handler.contains(
        "if (win.pendingPrivateChat && win.pendingPrivateChat.people.some(m => hidden(m.id))) win.pendingPrivateChat = null"
    ));
    // (The one that opens it reads it: dropped, it opens nothing.)
    assert!(window.contains("const p = win.pendingPrivateChat"));
    assert!(window.contains("if (!p || p.oids !== oids"));
}

/// Sweep (TASK-0642), red-drilled: a give/take control alert naming someone
/// the meeting now hides goes.
#[test]
fn sweep_a_control_alert_naming_someone_now_hidden_goes() {
    let window = include_str!("../qml/CallWindow.qml");
    let at = window
        .find("function onMaskingGenerationChanged() {")
        .unwrap();
    assert!(window[at..at + 1600].contains(
        "if (win.controlAlert && win.controlAlert.mri && hidden(win.controlAlert.mri)) win.controlAlert = null"
    ));
}

/// Sweep (TASK-0642), red-drilled: suggested replies are masked by their
/// chat's meeting as they are published (a suggestion can name someone it
/// hides), classed as a signal naming people, and dropped on a masking
/// change.
#[test]
fn sweep_suggested_replies_are_masked_and_dropped_on_a_masking_change() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    set(mask(true, "attendee"));
    let set = json!({ "text": [{ "value": "Thanks, Ann Lee!" }] }).to_string();
    let shown = scrub_chat_json(THREAD, &set);
    assert!(
        !shown.contains("Ann Lee") && shown.contains("Thanks, Attendee!"),
        "{shown}"
    );
    forget();
    let chat = include_str!("backend_chat.rs");
    let at = chat.find("pub fn load_smart_replies(").unwrap();
    assert!(
        chat[at..at + 1800].contains("let json = identity_mask::scrub_chat_json(&chat, &json);")
    );
    // A pushed set too (TASK-0879).
    let at = chat
        .find("pub(super) fn on_pushed_suggested_replies(")
        .unwrap();
    assert!(
        chat[at..at + 1400].contains("let json = identity_mask::scrub_chat_json(&chat_id, &json);")
    );
    assert!(PEOPLE_SIGNALS.contains(&"smart_replies_ready"));
    let conversation = include_str!("../qml/Conversation.qml");
    let at = conversation
        .find("function onMaskingGenerationChanged() {")
        .unwrap();
    assert!(conversation[at..at + 300].contains("root.smartReplies = null"));
}

/// Sweep (TASK-0642), red-drilled: an audio recap's list and its captions
/// (no meeting to go by) lose the hidden names this session's masks know,
/// and are read again on a masking change.
#[test]
fn sweep_audio_recaps_are_scrubbed_and_read_again() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    set(mask(true, "attendee"));
    let captions = json!({ "text": "WEBVTT\n\n00:00.000 --> 00:02.000\nAnn Lee shared the plan." });
    let out = scrub_with_every_mask(&captions.to_string());
    assert!(
        !out.contains("Ann Lee") && out.contains("Attendee"),
        "{out}"
    );
    forget();
    assert_eq!(
        scrub_with_every_mask(&captions.to_string()),
        captions.to_string()
    );
    let qobject = include_str!("backend_qobject.rs");
    assert!(qobject.contains("matches!(kind.as_str(), \"podcasts\" | \"podcastCaptions\")"));
    assert!(qobject.contains("identity_mask::scrub_with_every_mask(&answer)"));
    let recaps = include_str!("../qml/MeetingRecapsView.qml");
    let at = recaps.find("function reloadForMasking() {").unwrap();
    let reload = &recaps[at..at + 600];
    assert!(reload.contains("if (root.podcasts) root.loadPodcasts()"));
    assert!(reload.contains("root.transcriptCues = []"));
    assert!(reload.contains("if (root.detailTab === \"transcript\") root.loadTranscript()"));
}

/// A hidden name stored reversed and drawn in order by a bidi override (or
/// any explicit bidi control or mark, or its character reference) doesn't
/// show: the controls go, so the text is drawn as stored, the order names
/// are looked for in, and a name stored in order is masked (Codex security
/// review).
#[test]
fn bidi_controls_cant_draw_a_hidden_name_out_of_order() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    set(mask(true, "attendee"));
    for written in [
        "Hi \u{202e}eeL nnA\u{202c}",
        "<p>Hi \u{202e}eeL nnA\u{202c}</p>",
        "<p>Hi &#8238;eeL nnA&#8236;</p>",
        "<p>Hi &#x202E;eeL nnA&#x202C;</p>",
        "Hi \u{200f}Lee\u{200f} \u{2067}Ann\u{2069}",
    ] {
        let mut v = json!([{ "sender_mri": PRESENTER, "text": written }]);
        current().scrub(&mut v, false);
        let text = v[0]["text"].as_str().unwrap();
        assert!(!text.chars().any(bidi_control), "{written:?}: {text:?}");
        assert!(
            !text.contains("&#8238;") && !text.to_ascii_lowercase().contains("&#x202e;"),
            "{text:?}"
        );
    }
    // In order, it is masked as ever.
    let mut v = json!([{ "sender_mri": PRESENTER, "text": "Hi \u{202d}Ann Lee\u{202c}" }]);
    current().scrub(&mut v, false);
    assert_eq!(v[0]["text"], "Hi Attendee");
    forget();
}

/// Names and text are compared in their compatibility decomposition, case
/// folded: a fullwidth name, a ligature in one, a sharp s written "ss", in
/// any case, is the name (the coordinator's NFKC check). (Confusables from
/// other scripts, a Cyrillic "А", are not: name-in-text matching is
/// best-effort against crafted text; TASK-0642's follow-up.)
#[test]
fn compatibility_forms_and_case_folding_dont_hide_a_name() {
    assert_eq!(fold("Ａｎｎ Ｌｅｅ"), fold("ann lee"));
    assert_eq!(fold("ﬁona"), fold("FIONA"));
    assert_eq!(fold("Straße"), fold("STRASSE"));
    let names = vec!["Ann Lee".to_string()];
    let out = across_html(
        "<p>Hi Ａｎｎ Ｌｅｅ!</p>",
        &names,
        &[],
        "Attendee",
        true,
        &[],
    );
    assert_eq!(out, "<p>Hi Attendee!</p>");
    let names = vec!["Fiona Groß".to_string()];
    let out = across_html("<p>Hi ﬁona GROSS!</p>", &names, &[], "Attendee", true, &[]);
    assert_eq!(out, "<p>Hi Attendee!</p>");
    // Through the masking: plain text too.
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    set(mask(true, "attendee"));
    let mut v = json!([{ "sender_mri": PRESENTER, "text": "Thanks Ａｎｎ Ｌｅｅ" }]);
    current().scrub(&mut v, false);
    assert_eq!(v[0]["text"], "Thanks Attendee");
    forget();
}

/// Text drawn unseen by its style inside a hidden name (a colour with no
/// alpha, as Qt reads "#AARRGGBB"; the same as its background, its own or
/// an ancestor's; or the same as the surface the view draws it on, a
/// bubble in some theme) can't make the text shown read as the name: in a
/// masked meeting a message's text colours and backgrounds go, so it is
/// drawn in the view's own colours and matched as drawn (Codex security
/// review; TASK-0904).
#[test]
fn text_styled_unseen_inside_a_name_is_drawn() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    // Outside a masked meeting a message keeps its colours.
    let coloured = "<p>Hi Ann<span style=\"color:#f5f5f5\">X</span> Lee</p>";
    let mut v = json!([{ "sender_mri": PRESENTER, "html": coloured }]);
    current().scrub(&mut v, false);
    assert_eq!(v[0]["html"], coloured);
    set(mask(true, "attendee"));
    // The X is drawn now: the text shows "AnnX Lee" as it is stored, not
    // the name.
    for (html, shown) in [
        (coloured, "<p>Hi Ann<span>X</span> Lee</p>"),
        (
            "<p>Hi Ann<span style=\"color:#00000000\">X</span> Lee</p>",
            "<p>Hi Ann<span>X</span> Lee</p>",
        ),
        (
            "<p>Hi Ann<span style=\"color:#fff;background-color:#ffffff\">X</span> Lee</p>",
            "<p>Hi Ann<span>X</span> Lee</p>",
        ),
        (
            "<p>Hi Ann<span style=\"color:rgb(1, 2, 3);background-color:#010203\">X<b>Y</b></span> Lee</p>",
            "<p>Hi Ann<span>X<b>Y</b></span> Lee</p>",
        ),
        (
            "<p>Hi <span style=\"color:#fff;background-color:#000\">Ann<span style=\"color:#000\">X</span> Lee</span></p>",
            "<p>Hi <span>Ann<span>X</span> Lee</span></p>",
        ),
    ] {
        let mut v = json!([{ "sender_mri": PRESENTER, "html": html }]);
        current().scrub(&mut v, false);
        assert_eq!(v[0]["html"], shown, "{html}");
    }
    // Other declarations stay; a name split by coloured spans is still
    // found.
    let mut v = json!([{ "sender_mri": PRESENTER,
        "html": "<p>Hi <span style=\"color:#292929\">Ann</span> <span style=\"font-size:14px; Background-Color:#000; color:#fff\">Lee</span>!</p>" }]);
    current().scrub(&mut v, false);
    let html = v[0]["html"].as_str().unwrap();
    assert!(!html.to_ascii_lowercase().contains("color"), "{html}");
    assert!(html.contains("<span style=\"font-size:14px\">"), "{html}");
    assert!(
        html.contains("Attendee") && !html.contains("Ann") && !html.contains("Lee"),
        "{html}"
    );
    // A coloured mention or link still looks like one: their look is the
    // message stylesheet's (.mention, .mention-me, a: by role, not an
    // inline colour), and a hidden person's mention stays a mention.
    let mut v = json!([{ "sender_mri": PRESENTER,
        "html": "<p><span style=\"color:#b6424c\"><span class=\"mention\">Pat Presenter</span></span> see <a href=\"https://contoso.com/x\"><span style=\"color:#b6424c\">this</span></a> <span class=\"mention\">Ann Lee</span></p>" }]);
    current().scrub(&mut v, false);
    assert_eq!(
        v[0]["html"],
        "<p><span><span class=\"mention\">Pat Presenter</span></span> see <a href=\"https://contoso.com/x\"><span>this</span></a> <span class=\"mention\">Attendee</span></p>"
    );
    // (MessageText reads the window's theme through its root's typed
    // alias, `root.th`: TASK-0666.)
    let text = include_str!("../qml/MessageText.qml");
    assert!(text.contains("<style>a { color: \" + root.th.link"));
    assert!(text.contains(".mention { color: \" + root.th.brandForeground1"));
    assert!(text.contains(".mention-me { color: \" + root.th.mentionMe"));
    forget();
    // Only tags' attributes change: text that reads like one stays.
    let text = "<p><code>style=\"color:red\"</code></p>";
    assert_eq!(without_colors(text), None);
    assert_eq!(without_colors("<p>plain</p>"), None);
    assert_eq!(
        without_colors(
            "<p style=\"line-height:20px\"><span style=\"background-color:#fdd472\">hi</span></p>"
        )
        .as_deref(),
        Some("<p style=\"line-height:20px\"><span>hi</span></p>")
    );
}

/// A demotion while the main meeting is held for a breakout room is kept
/// with it, and the role a resumed meeting's list gives is never
/// overwritten by the one kept from before the hold (TASK-0904, Codex).
#[test]
fn a_held_main_meetings_role_change_is_kept_and_never_overwritten() {
    use crate::backend::{held_main_roster_self, resumed_role};
    let me = "8:orgid:00000000-0000-0000-0000-0000000000ee";
    // People as a roster update gives them.
    let people = |list: &[(&str, &str)]| {
        let mut participants = serde_json::Map::new();
        for (id, role) in list {
            participants.insert(
                id.to_string(),
                json!({ "details": { "displayName": "Someone" }, "meetingRole": role }),
            );
        }
        let event = json!({ "callAgentPath": "conversation/rosterUpdate/",
            "body": { "participants": participants } });
        teams_cli::calling::roster::roster_delta(&event.to_string()).unwrap_or_default()
    };
    let p = |id: &str, role: &str| people(&[(id, role)]).remove(0);
    let delta = people(&[(me, "attendee"), (ANN, "presenter")]);
    let mine = held_main_roster_self(delta, &me.to_uppercase());
    assert_eq!(mine.len(), 1);
    assert_eq!(mine[0].role, "attendee");
    assert_eq!(
        resumed_role(&[p(me, "attendee")], me),
        Some("attendee".to_string())
    );
    assert_eq!(resumed_role(&[p(me, "")], me), None);
    assert_eq!(resumed_role(&[p(ANN, "presenter")], me), None);
    let src = include_str!("backend.rs");
    assert!(
        src.contains(
            "tagged_call_logic::held_main_self(json, crate::backend::user_mri_any_thread)"
        )
    );
    let main = include_str!("tagged_call_logic.rs");
    assert!(main.contains(".map(|delta| held_main_roster_self(delta, &me()))"));
    assert!(
        src.contains(
            "if listed_role.is_none() {\n                this.as_mut().apply_roster(mine);"
        )
    );
    // Its capability updates are kept with it too (TASK-0897): the way back
    // builds its view from the held call's capability.
    let held = &src[src.find("// The held main meeting's events").unwrap()..];
    let held = &held[..held
        .find("// A live meeting the Live meetings dialog watches.")
        .unwrap()];
    assert!(held.contains("tagged_call_logic::note_held_main(&mut slot, event);"));
    assert!(main.contains("if c.apply_capability(event) {"));
    assert!(include_str!("backend_calling.rs").contains("let view = JoinedView::of(&main);"));
}

/// TASK-0901: a hidden-name meeting's masking learned before joining (the
/// pre-join's preheat) is kept for its chat as a joined call's is, so the
/// chat opened before joining is masked; never over the call's own masking,
/// never from no people, and only for an attendee (the pre-join's caller
/// keeps it only when the preheat names you one).
#[test]
fn a_hidden_name_meetings_chat_is_masked_before_joining() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    // Before: nothing for the chat; its messages as the service gives them.
    assert!(for_chat(THREAD).is_none());
    let msg =
        json!([{ "sender_mri": PRESENTER, "chat_id": THREAD, "text": "Hi Ann Lee" }]).to_string();
    assert_eq!(scrub_chat_json(THREAD, &msg), msg);
    // The preheat says the meeting hides names: the chat is masked.
    let prejoin = mask(true, "attendee");
    assert!(prejoin.viewer_attendee);
    assert!(keep_prejoin(prejoin.clone()));
    assert!(
        !keep_prejoin(prejoin.clone()),
        "the same masking again changes nothing"
    );
    assert!(for_chat(THREAD).is_some());
    let shown: Value = serde_json::from_str(&scrub_chat_json(THREAD, &msg)).unwrap();
    assert_eq!(shown[0]["text"], "Hi Attendee");
    // Other chats stay as they are.
    assert!(for_chat("19:other_meeting@thread.v2").is_none());
    // A later pre-join without Ann (she left) keeps her masked: merged with
    // what was kept, as set merges (Codex).
    let mut r = roster("attendee");
    r.remove(1);
    let without_ann = mask_of(true, &r, ME, THREAD, "Attendee", "Attendee (%1)");
    keep_prejoin(without_ann);
    let shown: Value = serde_json::from_str(&scrub_chat_json(THREAD, &msg)).unwrap();
    assert_eq!(shown[0]["text"], "Hi Attendee");
    // Not from a meeting that doesn't hide names, nor from no roster; a
    // roster of only you is one (Codex).
    forget();
    assert!(!keep_prejoin(mask(false, "attendee")));
    assert!(!keep_prejoin(Mask {
        active: true,
        thread: THREAD.into(),
        ..Default::default()
    }));
    let alone = mask_of(
        true,
        &[json!({ "id": ME, "name": "Me Self", "role": "attendee" })],
        ME,
        THREAD,
        "Attendee",
        "Attendee (%1)",
    );
    assert!(alone.from_roster && alone.people.is_empty());
    assert!(keep_prejoin(alone));
    forget();
    // Not over the call's own masking for that meeting: a pre-join that
    // would change what's kept for it (GONE masked as well) changes nothing
    // while the call is up. (The same masking again would change nothing
    // anyway: the call keeps its own.)
    set(mask(true, "attendee"));
    assert!(!keep_prejoin(mask(true, "attendee")));
    let mut more = roster("attendee");
    more.push(
        json!({ "id": GONE, "name": "Gil Gone", "role": "attendee", "identity_masked": true }),
    );
    let kept = state().kept.clone();
    assert!(!keep_prejoin(mask_of(
        true,
        &more,
        ME,
        THREAD,
        "Attendee",
        "Attendee (%1)"
    )));
    assert_eq!(state().kept, kept, "the call's masking stays what's kept");
    forget();
    // The pre-join's caller keeps it only for an attendee, and only for a
    // meeting whose capability hides names.
    let calling = include_str!("backend_calling.rs");
    let keep = body(calling, "pub(crate) fn keep_prejoin_mask(");
    assert!(keep.contains("r.eq_ignore_ascii_case(\"attendee\")"));
    assert!(keep.contains("if !attendee {"));
    let forget_it = body(calling, "pub(crate) fn forget_prejoin_mask(");
    assert!(forget_it.contains("if identity_mask::forget_prejoin(thread, post, request) {"));
    assert!(keep.contains("identity_mask::prejoin_step_counts(thread, post, request, false);"));
    let lift = body(calling, "pub(crate) fn lift_prejoin_mask(");
    assert!(lift.contains("if identity_mask::lift_prejoin(thread, post, request) {"));
    assert!(keep.contains("mask.post = post.to_string();"));
    assert!(keep.contains("identity_mask::keep_prejoin(mask)"));
    assert!(keep.contains("let mask = identity_mask::learn_names_shown(mask, &shown);"));
    assert!(keep.contains("if kept {"));
    assert!(keep.contains("crate::backend::republish_people_views();"));
    let apply = body(calling, "pub(crate) fn apply(&mut self, qt:");
    assert!(apply.contains("keep_prejoin_mask(&t, &p, roster, shown, request)"));
    assert!(apply.contains("forget_prejoin_mask(&t, &p, request)"));
    assert!(apply.contains("lift_prejoin_mask(&t, &p, request)"));
    let backend = include_str!("backend.rs");
    assert!(backend.contains("let mut m = calling::PrejoinMasking::of(&call);"));
    assert!(backend.contains("m.apply(&qt, request.id());"));
    // Each later update of the preheated meeting is looked at again
    // (Codex), with its text (its roster), those from while it was placed
    // too (Codex security review).
    assert!(backend.contains("if feed.event(v.clone(), &ev.json, &user_mri_any_thread())"));
    assert!(backend.contains("feed.placed(m, &user_mri_any_thread());"));
    assert!(!mask(true, "presenter").viewer_attendee);
}

const CHANNEL: &str = "19:abc123@thread.tacv2";
const POST_A: &str = "1734000000000";
const POST_B: &str = "1734600000000";

/// A hidden-name meeting's masking in channel `CHANNEL` under post `post`.
fn channel_mask(post: &str) -> Mask {
    let mut m = mask_of(
        true,
        &roster("attendee"),
        ME,
        CHANNEL,
        "Attendee",
        "Attendee (%1)",
    );
    m.post = post.into();
    m
}

fn channel_text_shown() -> Value {
    let msg =
        json!([{ "sender_mri": PRESENTER, "chat_id": CHANNEL, "text": "Hi Ann Lee" }]).to_string();
    serde_json::from_str::<Value>(&scrub_chat_json(CHANNEL, &msg)).unwrap()[0]["text"].clone()
}

/// TASK-0901 (Codex): a channel's meetings share its thread. Hidden-name
/// meeting A, joined and over, keeps its chat masked when meeting B in
/// the same channel says it doesn't hide names, whether B is joined or
/// only on its pre-join, and when B's post isn't known; only A's own word
/// lets A's masking go.
#[test]
fn a_channel_meeting_that_shows_names_leaves_another_meetings_masking_alone() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    // A joined: its masking is kept under its post; then its call ends.
    assert!(set(channel_mask(POST_A)));
    assert!(set(mask_of(
        false,
        &[],
        ME,
        "",
        "Attendee",
        "Attendee (%1)"
    )));
    assert_eq!(channel_text_shown(), "Hi Attendee");
    // B, joined or on its pre-join, says it doesn't hide names: nothing of
    // A's goes.
    assert!(!unkeep(CHANNEL, Some(POST_B)));
    assert_eq!(channel_text_shown(), "Hi Attendee");
    // B's post not known: nothing goes at all.
    assert!(!unkeep(CHANNEL, None));
    assert!(!unkeep(CHANNEL, Some("0")));
    assert_eq!(channel_text_shown(), "Hi Attendee");
    // Kept from A's pre-join instead of its call: the same.
    forget();
    assert!(keep_prejoin(channel_mask(POST_A)));
    assert!(!unkeep(CHANNEL, Some(POST_B)));
    assert_eq!(channel_text_shown(), "Hi Attendee");
    // A itself says it stopped hiding names: A's goes.
    assert!(unkeep(CHANNEL, Some(POST_A)));
    assert!(for_chat(CHANNEL).is_none());
    // B's own call up and showing names: A's kept masking still shows in
    // the channel.
    assert!(keep_prejoin(channel_mask(POST_A)));
    let mut b = mask_of(
        false,
        &roster("attendee"),
        ME,
        CHANNEL,
        "Attendee",
        "Attendee (%1)",
    );
    b.post = POST_B.into();
    set(b);
    assert_eq!(channel_text_shown(), "Hi Attendee");
    // A meeting with a chat of its own still lets go by its thread.
    forget();
    assert!(keep_prejoin(mask(true, "attendee")));
    assert!(unkeep(THREAD, None));
    assert!(for_chat(THREAD).is_none());
    forget();
}

/// The same meeting asked twice (the organizer turned hiding names on in
/// between, or its pre-join opened twice): the older answer ("shows
/// names") coming in after the newer one ("hides") leaves it masked; the
/// newest request's own Forget drops it (TASK-0901). Another meeting is
/// its own, and the call's own masking for the meeting stands.
#[test]
fn an_older_pre_joins_forget_after_a_newer_keep_leaves_the_meeting_masked() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    // Request 2's Keep is in first (the meeting hides names now).
    assert!(prejoin_step_counts(CHANNEL, POST_A, 2, false));
    assert!(keep_prejoin(channel_mask(POST_A)));
    // Request 1's Forget comes in after it: the meeting stays masked.
    assert!(!forget_prejoin(CHANNEL, POST_A, 1));
    assert!(state().kept.contains_key(&meeting_key(CHANNEL, POST_A)));
    // An older Keep isn't the newest (it is merged in strictly:
    // keep_prejoin_stale).
    assert!(!prejoin_step_counts(CHANNEL, POST_A, 1, false));
    // Another meeting in the channel is its own: request 1 is its newest.
    assert!(prejoin_step_counts(CHANNEL, POST_B, 1, true));
    // The newest request's own Forget drops it.
    assert!(forget_prejoin(CHANNEL, POST_A, 2));
    assert!(!state().kept.contains_key(&meeting_key(CHANNEL, POST_A)));
    // Never over the call's own masking for that meeting.
    assert!(keep_prejoin(channel_mask(POST_A)));
    assert!(set(channel_call_without_ann_at(POST_A)));
    assert!(!forget_prejoin(CHANNEL, POST_A, 3));
    forget();
}

/// TASK-0901: masks kept before posts were (the thread alone, on disk
/// without a post) keep masking the whole thread: no meeting's word in
/// that channel takes them away.
#[test]
fn a_mask_kept_before_posts_keeps_masking_its_channel() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    // An entry as an older OST wrote it: no "post".
    let mut old = serde_json::to_value(channel_mask("")).unwrap();
    old.as_object_mut().unwrap().remove("post");
    let read: Mask = serde_json::from_value(old).unwrap();
    assert_eq!(read.post, "");
    assert!(keep_prejoin(read));
    assert_eq!(channel_text_shown(), "Hi Attendee");
    assert!(!unkeep(CHANNEL, Some(POST_A)));
    assert!(!unkeep(CHANNEL, Some(POST_B)));
    assert!(!unkeep(CHANNEL, None));
    assert_eq!(channel_text_shown(), "Hi Attendee");
    forget();
}

/// TASK-0901: a channel with a hidden-name meeting every week keeps at most
/// KEPT_POSTS_PER_THREAD meetings apart; the oldest are folded into the
/// channel's own entry (still masked), the newest stay apart (each lets go
/// on its own word). Signing out takes them all.
#[test]
fn a_channels_kept_masks_stay_bounded_and_go_at_sign_out() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    let first: u64 = 1_700_000_000_000;
    let week: u64 = 7 * 24 * 3600 * 1000;
    let posts: Vec<String> = (0..(KEPT_POSTS_PER_THREAD as u64 + 5))
        .map(|i| (first + i * week).to_string())
        .collect();
    for p in &posts {
        assert!(keep_prejoin(channel_mask(p)));
    }
    let kept_keys: Vec<String> = state().kept.keys().cloned().collect();
    assert_eq!(kept_keys.len(), KEPT_POSTS_PER_THREAD + 1, "{kept_keys:?}");
    assert!(kept_keys.contains(&CHANNEL.to_string()));
    // The newest are kept apart, the five oldest folded.
    for p in &posts[5..] {
        assert!(kept_keys.contains(&format!("{CHANNEL}#{p}")), "{p}");
    }
    for p in &posts[..5] {
        assert!(!kept_keys.contains(&format!("{CHANNEL}#{p}")), "{p}");
        // (Folded: their word no longer takes anything away.)
        assert!(!unkeep(CHANNEL, Some(p)));
    }
    assert_eq!(channel_text_shown(), "Hi Attendee");
    // A newest meeting lets go of its own only.
    assert!(unkeep(CHANNEL, Some(&posts[posts.len() - 1])));
    assert_eq!(channel_text_shown(), "Hi Attendee");
    // Signing out: none of them stays (the call's post either).
    note_call_post(Some((CHANNEL, POST_B)));
    forget();
    assert!(state().kept.is_empty());
    assert!(for_chat(CHANNEL).is_none());
    assert_eq!(call_post(CHANNEL), None);
}

/// TASK-0901: two meetings' masks for one chat are as strict as either.
#[test]
fn two_meetings_masks_for_one_chat_hide_what_either_hides() {
    let a = channel_mask(POST_A);
    // In B, another meeting in the channel, Ann's identity shows beside
    // "Attendee" and Bob isn't masked at all; in A Ann is hidden and Bob
    // masked. (The two masks' people must differ, or this proves nothing.)
    let mut r = roster("presenter");
    r[1]["unmasked_name"] = json!("Ann Lee");
    r[2] = json!({ "id": BOB, "name": "Bob Ray", "role": "attendee" });
    let mut b = mask_of(true, &r, ME, CHANNEL, "Attendee", "Attendee (%1)");
    b.post = POST_B.into();
    assert!(matches!(b.people.get(&canon(ANN)), Some(Some(m)) if m.identity_shown));
    assert_eq!(b.people.get(&canon(BOB)), Some(&None));
    assert!(matches!(a.people.get(&canon(BOB)), Some(Some(_))));
    // Either way round: as strict as either.
    for both in [union(b.clone(), a.clone()), union(a.clone(), b.clone())] {
        assert!(both.viewer_attendee);
        assert_eq!(
            both.people.get(&canon(ANN)),
            Some(&Some(hidden())),
            "Ann hidden, as in A"
        );
        assert_eq!(
            both.people.get(&canon(BOB)),
            a.people.get(&canon(BOB)),
            "Bob masked, as in A"
        );
        for n in &a.hidden_names {
            assert!(both.hidden_names.contains(n), "{n}");
        }
        // (B's real name for Ann, whom the union hides: out of the text.)
        assert!(both.hidden_names.contains(&"Ann Lee".to_string()));
        let mut text = json!({ "text": "Hi Ann Lee" });
        both.scrub(&mut text, false);
        assert!(
            !text["text"]
                .as_str()
                .unwrap_or_default()
                .contains("Ann Lee"),
            "Ann's real name out of the text: {text}"
        );
        assert!(
            both.named
                .iter()
                .all(|n| a.named.contains(n) && b.named.contains(n))
        );
        assert_eq!(both.post, "");
    }
}

/// TASK-0901 (Codex): a preheat whose join answer says nothing of hiding
/// names, nor of you: the first update brings the roster (your role), the
/// second the capability; the chat is masked from then on, by the people
/// the updates brought. A later word that it doesn't hide names lets go.
#[test]
fn a_preheat_whose_capability_comes_in_the_second_update_masks_its_chat() {
    use crate::backend::calling::{PrejoinMaskStep, PrejoinMasking};
    let mut m = PrejoinMasking::new(THREAD, "0", None, Vec::new());
    assert_eq!(m.step(ME), None);
    let roster = json!({ "callAgentPath": "conversation/rosterUpdate/", "body": { "participants": {
        ME: { "state": "active", "meetingRole": "attendee", "details": { "displayName": "Me Self" } },
        ANN: { "state": "active", "meetingRole": "attendee", "details": { "displayName": "Ann Lee" } }
    } } });
    assert!(m.note(&roster, &roster.to_string(), ME));
    assert_eq!(m.step(ME), None, "no word on the masking yet");
    let cap = json!({ "callAgentPath": "conversation/conversationUpdate/", "body": { "conversationUpdate": {
        "meetingDetails": { "meetingCapability": { "maskIdentitiesForRole": "Attendee" } } } } });
    assert!(m.note(&cap, &cap.to_string(), ME));
    let Some(PrejoinMaskStep::Keep(thread, post, people, _)) = m.step(ME) else {
        panic!("{:?}", m.step(ME));
    };
    assert_eq!((thread.as_str(), post.as_str()), (THREAD, "0"));
    let people = people.as_array().unwrap();
    assert!(
        people
            .iter()
            .any(|p| p["id"] == ME && p["role"] == "attendee"),
        "{people:?}"
    );
    assert!(people.iter().any(|p| p["id"] == ANN));
    // The same word again changes nothing.
    assert!(!m.note(&cap, &cap.to_string(), ME));
    let off = json!({ "callAgentPath": "conversation/conversationUpdate/", "body": { "conversationUpdate": {
        "meetingDetails": { "meetingCapability": { "maskIdentitiesForRole": null } } } } });
    assert!(m.note(&off, &off.to_string(), ME));
    assert_eq!(
        m.step(ME),
        Some(PrejoinMaskStep::Forget(THREAD.into(), "0".into()))
    );
}

/// A preheat that hides names, whose roster then names you presenter
/// (promoted before joining): what was kept for its chat goes, as when the
/// meeting stops hiding them; named attendee again, it is kept again
/// (Codex, TASK-0901). A roster without you keeps what was kept.
#[test]
fn a_preheat_that_names_you_presenter_lets_go_of_its_chats_mask() {
    use crate::backend::calling::{PrejoinMaskStep, PrejoinMasking};
    let role = |r: &str| {
        let v = json!({ "callAgentPath": "conversation/rosterUpdate/", "body": { "participants": {
            ME: { "state": "active", "meetingRole": r, "details": { "displayName": "Me Self" } },
            ANN: { "state": "active", "meetingRole": "attendee", "details": { "displayName": "Ann Lee" } }
        } } });
        (v.clone(), v.to_string())
    };
    let mut m = PrejoinMasking::new(THREAD, "0", Some(true), Vec::new());
    // You not in it yet: what was kept stays (a role not known).
    assert!(matches!(m.step(ME), Some(PrejoinMaskStep::Keep(..))));
    let (v, j) = role("attendee");
    assert!(m.note(&v, &j, ME));
    assert!(matches!(m.step(ME), Some(PrejoinMaskStep::Keep(..))));
    for r in ["presenter", "organizer", "coorganizer"] {
        let (v, j) = role(r);
        assert!(m.note(&v, &j, ME));
        assert_eq!(
            m.step(ME),
            Some(PrejoinMaskStep::Lift(THREAD.into(), "0".into())),
            "{r}"
        );
        // (Another's role is theirs: Ann's view is still masked.)
        assert!(
            matches!(m.step(ANN), Some(PrejoinMaskStep::Keep(..))),
            "{r}"
        );
    }
    let (v, j) = role("attendee");
    assert!(m.note(&v, &j, ME));
    assert!(matches!(m.step(ME), Some(PrejoinMaskStep::Keep(..))));
}

/// The pre-join queues a step only when it differs from the last: a
/// lobby's coming and going that changes nothing queues nothing (Codex,
/// TASK-0901).
#[test]
fn a_preheat_queues_no_step_twice() {
    use crate::backend::calling::{PrejoinMaskStep, PrejoinMasking};
    let update = |who: &str, state: &str| {
        let v = json!({ "callAgentPath": "conversation/rosterUpdate/", "body": { "participants": {
            who: { "state": state, "meetingRole": "attendee", "details": { "displayName": "Someone" } }
        } } });
        (v.clone(), v.to_string())
    };
    let mut m = PrejoinMasking::new(THREAD, "0", Some(true), Vec::new());
    let (v, j) = update(ME, "active");
    m.note(&v, &j, ME);
    assert!(matches!(m.next(ME), Some(PrejoinMaskStep::Keep(..))));
    assert_eq!(m.next(ME), None, "the same step again");
    let (v, j) = update(ME, "active");
    m.note(&v, &j, ME);
    assert_eq!(m.next(ME), None, "an update that changes no one");
    let (v, j) = update(ANN, "active");
    m.note(&v, &j, ME);
    assert!(
        matches!(m.next(ME), Some(PrejoinMaskStep::Keep(..))),
        "Ann came"
    );
}

/// A preheated call's roster update (`people`: id, role, masked, real
/// name), as the event hub publishes it.
fn prejoin_roster(people: &[(&str, &str, bool, &str)]) -> (Value, String) {
    let mut map = serde_json::Map::new();
    for (id, role, masked, real) in people {
        let shown = if *masked { "Attendee" } else { "Someone" };
        let mut details = json!({ "displayName": shown });
        if !real.is_empty() {
            details["nonMaskedDisplayName"] = json!(real);
        }
        map.insert(
            id.to_string(),
            json!({ "state": "active", "meetingRole": role, "isIdentityMasked": masked, "details": details }),
        );
    }
    let v =
        json!({ "callAgentPath": "conversation/rosterUpdate/", "body": { "participants": map } });
    let j = v.to_string();
    (v, j)
}

/// A preheated call's update naming whether the meeting hides names.
fn prejoin_masking_word(hides: bool) -> (Value, String) {
    let word = if hides { "Attendee" } else { "" };
    let v = json!({ "callAgentPath": "conversation/conversationUpdate/", "body": { "conversationUpdate": {
        "meetingDetails": { "meetingCapability": { "maskIdentitiesForRole": word } } } } });
    let j = v.to_string();
    (v, j)
}

/// TASK-0901 (Codex): demoted from presenter to attendee in the pre-join,
/// the real names the roster gave you while you presented go, as they do
/// in the joined call (roster::drop_unmasked_if_demoted): the chat's kept
/// masking hides Ann, and her real name isn't in it.
#[test]
fn a_preheat_that_demotes_you_masks_by_no_real_name_it_showed() {
    use crate::backend::calling::{PrejoinMaskStep, PrejoinMasking};
    let mut m = PrejoinMasking::new(THREAD, "0", Some(true), Vec::new());
    let (v, j) = prejoin_roster(&[
        (ME, "presenter", false, ""),
        (ANN, "attendee", true, "Ann Lee"),
    ]);
    assert!(m.note(&v, &j, ME));
    assert!(
        matches!(m.step(ME), Some(PrejoinMaskStep::Lift(..))),
        "a presenter sees names"
    );
    let (v, j) = prejoin_roster(&[(ME, "attendee", false, "")]);
    assert!(m.note(&v, &j, ME));
    let Some(PrejoinMaskStep::Keep(_, _, people, _)) = m.step(ME) else {
        panic!("an attendee now: masked");
    };
    assert!(!people.to_string().contains("Ann Lee"), "{people}");
    let list = people.as_array().cloned().unwrap_or_default();
    let kept = mask_of(true, &list, ME, THREAD, "Attendee", "Attendee (%1)");
    assert!(kept.identity_hidden(ANN));
    assert!(kept.revealed.is_empty(), "{:?}", kept.revealed);
}

/// TASK-0901 (Codex): the real names a presenter's pre-join was given go
/// out of the text once a demotion masks the chat, as a joined call's
/// masking learns them (learn_names_shown, keep_prejoin_mask): given by
/// an update (every form of a name that changed between two), by the
/// participant list answered while only the list named your role (or for
/// an attendee, whose list loses them at once), and by the join's own
/// roster. Made-up names.
#[test]
fn real_names_a_presenters_prejoin_was_given_go_out_of_the_text_after_a_demotion() {
    use crate::backend::calling::{PrejoinMaskStep, PrejoinMasking};
    use teams_cli::calling::roster::roster_delta;
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    let text = |t: &str| {
        let msg = json!([{ "sender_mri": PRESENTER, "chat_id": THREAD, "text": t }]).to_string();
        serde_json::from_str::<Value>(&scrub_chat_json(THREAD, &msg)).unwrap()[0]["text"].clone()
    };
    let presenting = prejoin_roster(&[
        (ME, "presenter", false, ""),
        (ANN, "attendee", true, "Ann Lee"),
    ]);
    let demoted = prejoin_roster(&[(ME, "attendee", false, "")]);
    let keep = |m: &mut PrejoinMasking| {
        assert!(m.note(&demoted.0, &demoted.1, ME));
        let Some(PrejoinMaskStep::Keep(_, _, people, shown)) = m.step(ME) else {
            panic!("an attendee now: masked");
        };
        assert!(!people.to_string().contains("Ann Lee"), "{people}");
        let list = people.as_array().cloned().unwrap_or_default();
        let mask = mask_of(true, &list, ME, THREAD, "Attendee", "Attendee (%1)");
        let mask = learn_names_shown(mask, &shown);
        assert!(mask.identity_hidden(ANN));
        assert!(keep_prejoin(mask));
    };
    // Given by updates, Ann's name changed between two of them.
    let mut m = PrejoinMasking::new(THREAD, "0", Some(true), Vec::new());
    assert!(m.note(&presenting.0, &presenting.1, ME));
    let (v, j) = prejoin_roster(&[(ANN, "attendee", true, "Ann Leigh")]);
    assert!(m.note(&v, &j, ME));
    assert!(matches!(m.step(ME), Some(PrejoinMaskStep::Lift(..))));
    keep(&mut m);
    assert_eq!(text("Hi Ann Lee"), "Hi Attendee", "the name an update gave");
    assert_eq!(text("Hi Ann Leigh"), "Hi Attendee", "its later form too");
    forget();
    // Given by the participant list, no roster yet: the list's role counts.
    let mut m = PrejoinMasking::new(THREAD, "0", Some(true), Vec::new());
    m.asked();
    assert!(m.answered(roster_delta(&presenting.1).unwrap(), ME));
    assert!(matches!(m.step(ME), Some(PrejoinMaskStep::Lift(..))));
    keep(&mut m);
    assert_eq!(text("Hi Ann Lee"), "Hi Attendee", "the name the list gave");
    forget();
    // A list answered for an attendee whose real names it still carries:
    // they go from the roster (list_names_for_role), not from the text.
    let mut m = PrejoinMasking::new(THREAD, "0", Some(true), Vec::new());
    m.asked();
    let attending = prejoin_roster(&[
        (ME, "attendee", false, ""),
        (ANN, "attendee", true, "Ann Lee"),
    ]);
    assert!(m.answered(roster_delta(&attending.1).unwrap(), ME));
    keep(&mut m);
    assert_eq!(
        text("Hi Ann Lee"),
        "Hi Attendee",
        "the name a list for an attendee gave"
    );
    forget();
    // Given by the join's own roster.
    let mut m = PrejoinMasking::new(
        THREAD,
        "0",
        Some(true),
        roster_delta(&presenting.1).unwrap(),
    );
    assert!(matches!(m.step(ME), Some(PrejoinMaskStep::Lift(..))));
    keep(&mut m);
    assert_eq!(text("Hi Ann Lee"), "Hi Attendee", "the name the join gave");
    forget();
}

/// Codex (security review, union): one masking hides Ann by the attendee
/// fallback (it doesn't list her), another shows her. The union hides her,
/// and the name the other knew for her goes out of the text; Bob, shown by
/// both under two forms of his name, keeps both. The same in one masking
/// over time (learned): shown before, hidden now, her name goes, every
/// form it had; shown and gone, she stays shown. A mask from a file kept
/// before the names were by person: the strict side.
#[test]
fn whoever_a_masking_hides_has_every_name_it_knew_for_them_taken_out_of_the_text() {
    let of = |people: &[Value]| mask_of(true, people, ME, THREAD, "Attendee", "Attendee (%1)");
    let me = json!({ "id": ME, "name": "Me Self", "role": "attendee" });
    let pat = json!({ "id": PRESENTER, "name": "Pat Presenter", "role": "presenter" });
    let without_ann = of(&[
        me.clone(),
        pat.clone(),
        json!({ "id": BOB, "name": "Bob Ray", "role": "attendee" }),
    ]);
    let with_ann = of(&[
        me.clone(),
        pat.clone(),
        json!({ "id": ANN, "name": "Ann Lee", "role": "attendee" }),
        json!({ "id": BOB, "name": "Robert Ray", "role": "attendee" }),
    ]);
    let shows = |m: &Mask, t: &str| {
        let mut v = json!({ "text": t });
        m.scrub(&mut v, false);
        v["text"].as_str().unwrap_or_default().to_string()
    };
    for u in [
        union(without_ann.clone(), with_ann.clone()),
        union(with_ann.clone(), without_ann.clone()),
    ] {
        assert_eq!(u.hide(ANN), Some(hidden()), "the stricter: hidden");
        assert_eq!(
            shows(&u, "Hi Ann Lee"),
            "Hi Attendee",
            "the name the other knew"
        );
        assert_eq!(
            shows(&u, "Hi Bob Ray and Robert Ray"),
            "Hi Bob Ray and Robert Ray",
            "shown by both"
        );
    }
    let hidden_now = of(&[
        me.clone(),
        pat.clone(),
        json!({ "id": ANN, "name": "Attendee", "role": "attendee", "identity_masked": true }),
    ]);
    let l = learned(with_ann.clone(), hidden_now.clone());
    assert!(l.identity_hidden(ANN));
    assert_eq!(
        shows(&l, "Hi Ann Lee"),
        "Hi Attendee",
        "shown before, hidden now"
    );
    // Shown, then gone from the roster: still shown as she was (not
    // hidden by the attendee fallback), her name with her.
    let gone = learned(with_ann.clone(), of(&[me.clone(), pat.clone()]));
    assert_eq!(gone.hide(ANN), None);
    assert_eq!(shows(&gone, "Hi Ann Lee"), "Hi Ann Lee", "shown, then left");
    // A name that changed while shown, then hidden: every form goes.
    let renamed = learned(
        with_ann.clone(),
        of(&[
            me,
            pat,
            json!({ "id": ANN, "name": "Ann Leigh", "role": "attendee" }),
        ]),
    );
    let l = learned(renamed, hidden_now);
    assert_eq!(
        shows(&l, "Hi Ann Lee and Ann Leigh"),
        "Hi Attendee and Attendee",
        "both forms"
    );
    // A mask kept before names_by_id (a file from before): whose its shown
    // names are isn't known, so any the union no longer shows goes out of
    // the text, Bob's other form too (the strict side).
    let mut file = serde_json::to_value(&with_ann).unwrap();
    file.as_object_mut().unwrap().remove("names_by_id");
    let old: Mask = serde_json::from_value(file).unwrap();
    assert!(old.names_by_id.is_empty());
    for u in [
        union(old.clone(), without_ann.clone()),
        union(without_ann.clone(), old.clone()),
    ] {
        assert_eq!(shows(&u, "Hi Ann Lee"), "Hi Attendee", "an old file's");
        assert_eq!(shows(&u, "Hi Robert Ray"), "Hi Attendee", "the strict side");
        assert_eq!(shows(&u, "Hi Bob Ray"), "Hi Bob Ray");
    }
}

/// Codex security review: someone renaming themselves over and over in a
/// meeting that hides names. Each person keeps at most NAMES_KEPT names
/// (the first known and the latest; only their own earlier made-up names
/// go), hidden_names no more, and a name that went stays hidden while
/// someone else still has it. Made-up names.
fn rename_roster(ann: &str, dee: bool) -> Vec<Value> {
    let hidden = |id: &str, name: &str| json!({ "id": id, "name": name, "role": "attendee", "identity_masked": true });
    let mut r = vec![
        json!({ "id": ME, "name": "Me Self", "role": "attendee" }),
        hidden(ANN, ann),
        hidden(BOB, "Bob Ray"),
    ];
    // (Someone else with one of Ann's made-up names, there at the start.)
    if dee {
        r.push(hidden(DEE, "Alias 5"));
    }
    r
}

const DEE: &str = "8:orgid:00000000-0000-0000-0000-0000000000d4";

fn renamed_check(m: &Mask, how: &str) {
    let shows = |t: &str| {
        let mut v = json!({ "text": t });
        m.scrub(&mut v, false);
        v["text"].as_str().unwrap_or_default().to_string()
    };
    let ann = &m.names_by_id[&canon(ANN)];
    assert_eq!(ann.len(), NAMES_KEPT, "{how}: 16 kept");
    assert_eq!(ann[0], "Ann Lee", "{how}: the first stays");
    assert_eq!(ann[NAMES_KEPT - 1], "Alias 999", "{how}: the latest");
    assert!(
        m.hidden_names.len() <= NAMES_KEPT + 4,
        "{how}: hidden_names bounded ({})",
        m.hidden_names.len()
    );
    assert_eq!(
        shows("Hi Bob Ray"),
        "Hi Attendee",
        "{how}: another hidden person's"
    );
    assert_eq!(
        shows("Hi Ann Lee and Alias 999"),
        "Hi Attendee and Attendee",
        "{how}: hers"
    );
    assert_eq!(
        shows("Hi Alias 5"),
        "Hi Attendee",
        "{how}: someone else has it"
    );
}

#[test]
fn a_thousand_renames_keep_sixteen_names_through_learned() {
    let of = |r: &[Value]| mask_of(true, r, ME, THREAD, "Attendee", "Attendee (%1)");
    let mut m = of(&rename_roster("Ann Lee", true));
    for i in 0..1000 {
        m = learned(m, of(&rename_roster(&format!("Alias {i}"), false)));
    }
    renamed_check(&m, "learned");
}

#[test]
fn a_thousand_renames_keep_sixteen_names_through_union() {
    let of = |r: &[Value]| mask_of(true, r, ME, THREAD, "Attendee", "Attendee (%1)");
    let mut m = of(&rename_roster("Ann Lee", true));
    for i in 0..1000 {
        m = union(m, of(&rename_roster(&format!("Alias {i}"), false)));
    }
    renamed_check(&m, "union");
}

/// Codex security review: the same for someone only a participant list
/// names who keeps renaming themselves (listed_by_id, listed_names), and
/// is named by the roster once in between.
#[test]
fn a_thousand_renames_of_a_listed_person_keep_sixteen_names() {
    const LEE: &str = "8:orgid:00000000-0000-0000-0000-0000000000f7";
    const KIM: &str = "8:orgid:00000000-0000-0000-0000-0000000000f8";
    // (Around rename 500 the roster names Lee once, then only the list
    // again.)
    let of = |lee: &str| {
        let listed = lee != "Lee 500";
        let r = [
            json!({ "id": ME, "name": "Me Self", "role": "attendee" }),
            json!({ "id": LEE, "name": lee, "role": "attendee", "listed_only": listed }),
            json!({ "id": KIM, "name": "Kim Listed", "role": "attendee", "listed_only": true }),
        ];
        mask_of(true, &r, ME, THREAD, "Attendee", "Attendee (%1)")
    };
    let check = |m: &Mask, how: &str| {
        let shows = |t: &str| {
            let mut v = json!({ "text": t });
            m.scrub(&mut v, false);
            v["text"].as_str().unwrap_or_default().to_string()
        };
        assert!(
            m.listed_names.len() <= NAMES_KEPT + 2,
            "{how}: listed bounded ({})",
            m.listed_names.len()
        );
        let lee = &m.listed_by_id[&canon(LEE)];
        assert_eq!(lee.len(), NAMES_KEPT, "{how}: 16 kept");
        assert_eq!(
            (lee[0].as_str(), lee[NAMES_KEPT - 1].as_str()),
            ("Lee Listed", "Lee 999"),
            "{how}: the first and the latest"
        );
        assert_eq!(
            shows("Hi Kim Listed"),
            "Hi Attendee",
            "{how}: the other listed person's"
        );
        assert_eq!(
            shows("Hi Lee Listed and Lee 999"),
            "Hi Attendee and Attendee",
            "{how}: his"
        );
    };
    let (mut l, mut u) = (of("Lee Listed"), of("Lee Listed"));
    for i in 0..1000 {
        l = learned(l, of(&format!("Lee {i}")));
        u = union(u, of(&format!("Lee {i}")));
    }
    check(&l, "learned");
    check(&u, "union");
}

#[test]
fn a_kept_file_with_more_names_a_person_is_cut_when_read() {
    let dir = std::env::temp_dir().join(format!("ost-mask-names-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("meeting-masks.json");
    let mut big = mask_of(
        true,
        &rename_roster("Ann Lee", true),
        ME,
        THREAD,
        "Attendee",
        "Attendee (%1)",
    );
    for i in 0..40 {
        let n = format!("Alias {i}");
        big.names_by_id
            .get_mut(&canon(ANN))
            .unwrap()
            .push(n.clone());
        big.hidden_names.push(n);
    }
    let mut kept = serde_json::Map::new();
    kept.insert(THREAD.to_string(), serde_json::to_value(&big).unwrap());
    let file = json!({ "by_owner": { "a": kept } });
    std::fs::write(&path, serde_json::to_vec(&file).unwrap()).unwrap();
    let (kept, _) = load_kept_known(&path, "a");
    let _ = std::fs::remove_dir_all(&dir);
    let m = kept.values().next().unwrap();
    let ann = &m.names_by_id[&canon(ANN)];
    assert_eq!(ann.len(), NAMES_KEPT, "an old file's names, cut when read");
    assert_eq!(
        (ann[0].as_str(), ann[NAMES_KEPT - 1].as_str()),
        ("Ann Lee", "Alias 39")
    );
    assert!(
        !m.hidden_names.iter().any(|n| n == "Alias 20"),
        "out of hidden_names too"
    );
    assert!(m.hidden_names.iter().any(|n| n == "Alias 5"), "Dee's stays");
}

/// Codex security review: the real names a presenter is given for someone
/// whose identity the meeting hides, renamed over and over, then you're
/// demoted: at most [`NAMES_KEPT`] of theirs kept, their real first name
/// among them and out of the text, hidden_names no longer, and another
/// hidden person's name still out of the text. Made-up names.
fn presenter_renames_check(m: &Mask, how: &str) {
    assert!(
        m.hidden_names.len() <= NAMES_KEPT + 6,
        "{how}: hidden_names bounded ({})",
        m.hidden_names.len()
    );
    let ann = &m.names_by_id[&canon(ANN)];
    assert_eq!(ann.len(), NAMES_KEPT, "{how}: 16 kept");
    assert_eq!(ann[0], "Ann Lee", "{how}: the first stays");
    assert!(ann.iter().any(|n| n == "Alias 999"), "{how}: the latest");
    let shows = |t: &str| {
        let mut v = json!({ "text": t });
        m.scrub(&mut v, false);
        v["text"].as_str().unwrap_or_default().to_string()
    };
    assert_eq!(
        shows("Hi Ann Lee"),
        "Hi Attendee",
        "{how}: her real first name"
    );
    assert_eq!(shows("Hi Alias 999"), "Hi Attendee", "{how}: her latest");
    assert_eq!(
        shows("Hi Bob Ray"),
        "Hi Attendee",
        "{how}: another hidden person's"
    );
}

/// A pre-join's people while you're a presenter (`role`), Ann named
/// `ann`, Bob always "Bob Ray", Gus "Gus Real" (all hidden).
fn presenting_prejoin(role: &str, ann: &str) -> (Value, String) {
    prejoin_roster(&[
        (ME, role, false, ""),
        (ANN, "attendee", true, ann),
        (BOB, "attendee", true, "Bob Ray"),
        (GUS, "attendee", true, "Gus Real"),
    ])
}

const GUS: &str = "8:orgid:00000000-0000-0000-0000-0000000000e5";

/// One pre-join: Ann's names `names` given while you're a presenter (Gus
/// there at first, then gone), then you're demoted; the Keep's people and
/// the real names it was given.
fn prejoin_renamed(names: &[String]) -> (Mask, std::collections::HashMap<String, Vec<String>>) {
    use crate::backend::calling::{PrejoinMaskStep, PrejoinMasking};
    let mut m = PrejoinMasking::new(THREAD, "0", Some(true), Vec::new());
    let (v, j) = presenting_prejoin("presenter", &names[0]);
    assert!(m.note(&v, &j, ME));
    let (mut v, _) = prejoin_roster(&[(GUS, "attendee", true, "Gus Real")]);
    v["body"]["participants"][GUS]["state"] = json!("disconnected");
    let j = v.to_string();
    m.note(&v, &j, ME);
    for n in &names[1..] {
        let (v, j) = prejoin_roster(&[(ANN, "attendee", true, n.as_str())]);
        m.note(&v, &j, ME);
    }
    assert!(matches!(m.step(ME), Some(PrejoinMaskStep::Lift(..))));
    let (v, j) = prejoin_roster(&[(ME, "attendee", false, "")]);
    assert!(m.note(&v, &j, ME));
    let Some(PrejoinMaskStep::Keep(_, _, people, shown)) = m.step(ME) else {
        panic!("an attendee now: masked");
    };
    let list = people.as_array().cloned().unwrap_or_default();
    let mut mask = mask_of(true, &list, ME, THREAD, "Attendee", "Attendee (%1)");
    mask.post = "0".to_string();
    (mask, shown)
}

#[test]
fn a_thousand_renames_a_presenters_prejoin_was_given_keep_sixteen_names() {
    let mut names = vec!["Ann Lee".to_string()];
    names.extend((0..1000).map(|i| format!("Alias {i}")));
    let (mask, shown) = prejoin_renamed(&names);
    assert!(
        shown.values().all(|v| v.len() <= NAMES_KEPT),
        "pre-join: shown bounded ({:?})",
        shown.values().map(Vec::len).max()
    );
    let m = learn_names_shown(mask, &shown);
    presenter_renames_check(&m, "pre-join");
    let mut v = json!({ "text": "Hi Gus Real" });
    m.scrub(&mut v, false);
    assert_eq!(v["text"], "Hi Attendee", "pre-join: who left");
}

/// The same over 100 pre-joins of the meeting, each kept (keep_prejoin,
/// as the pre-join keeps it) and what's kept written and read back.
#[test]
fn a_hundred_prejoins_with_renames_keep_sixteen_names() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    for p in 0..100 {
        let mut names: Vec<String> = (0..10).map(|i| format!("Alias {}", p * 10 + i)).collect();
        if p == 0 {
            names.insert(0, "Ann Lee".to_string());
        }
        let (mask, shown) = prejoin_renamed(&names);
        keep_prejoin(learn_names_shown(mask, &shown));
    }
    let key = meeting_key(THREAD, "0");
    let kept = state().kept.clone();
    forget();
    presenter_renames_check(&kept[&key], "pre-joins");
    let dir = std::env::temp_dir().join(format!("ost-mask-prejoins-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("meeting-masks.json");
    save_kept(&path, "a", &kept);
    let (read, _) = load_kept_known(&path, "a");
    let _ = std::fs::remove_dir_all(&dir);
    presenter_renames_check(&read[&key], "pre-joins, kept file");
    let mut v = json!({ "text": "Hi Gus Real" });
    read[&key].scrub(&mut v, false);
    assert_eq!(v["text"], "Hi Attendee", "pre-joins: who left");
}

/// The same in a joined call: a thousand renames while you're a presenter
/// (the roster gives the generic name beside a hidden identity and the
/// real one), then you're demoted. Gus, whose real name you were given,
/// left before: his name stays out too, and what's revealed is one name
/// a person.
#[test]
fn a_thousand_renames_a_presenter_was_given_in_a_call_keep_sixteen_names() {
    let of = |r: &[Value]| mask_of(true, r, ME, THREAD, "Attendee", "Attendee (%1)");
    let hidden = |id: &str, real: &str| {
        let mut p =
            json!({ "id": id, "name": "Attendee", "role": "attendee", "identity_masked": true });
        if !real.is_empty() {
            p["unmasked_name"] = json!(real);
        }
        p
    };
    let roster = |role: &str, ann: &str, bob: &str, gus: bool| {
        let mut r = vec![
            json!({ "id": ME, "name": "Me Self", "role": role }),
            hidden(ANN, ann),
            hidden(BOB, bob),
        ];
        if gus {
            r.push(hidden(GUS, "Gus Real"));
        }
        r
    };
    let mut m = of(&roster("presenter", "Ann Lee", "Bob Ray", true));
    for i in 0..1000 {
        m = learned(
            m,
            of(&roster(
                "presenter",
                &format!("Alias {i}"),
                "Bob Ray",
                false,
            )),
        );
    }
    m = learned(m, of(&roster("attendee", "", "", false)));
    presenter_renames_check(&m, "call");
    let mut v = json!({ "text": "Hi Gus Real" });
    m.scrub(&mut v, false);
    assert_eq!(v["text"], "Hi Attendee", "call: who left");
    assert!(
        m.revealed.len() <= 3,
        "call: one revealed name a person ({:?})",
        m.revealed
    );
}

/// TASK-0901 (Codex security review): the updates that come while the
/// preheated call is still being placed are kept, in their order, and
/// noted once it is, before its masking is first applied: a join answer
/// that says nothing of hiding names, nor of you, still masks the chat
/// by what they said. The later word wins, as it would live.
#[test]
fn updates_from_while_the_preheat_is_placed_are_noted_in_their_order() {
    use crate::backend::calling::{PrejoinMaskFeed, PrejoinMaskStep, PrejoinMasking};
    let roster = prejoin_roster(&[(ME, "attendee", false, ""), (ANN, "attendee", true, "")]);
    let hides = prejoin_masking_word(true);
    let shows = prejoin_masking_word(false);
    let mut feed = PrejoinMaskFeed::default();
    assert!(!feed.event(roster.0.clone(), &roster.1, ME));
    assert!(!feed.event(hides.0.clone(), &hides.1, ME));
    assert!(feed.masking().is_none(), "kept until placed");
    feed.placed(PrejoinMasking::new(THREAD, "0", None, Vec::new()), ME);
    let m = feed.masking().expect("placed");
    let Some(PrejoinMaskStep::Keep(_, _, people, _)) = m.step(ME) else {
        panic!("masked by the updates from while it was placed");
    };
    assert!(people.to_string().contains(ANN), "{people}");
    // In their order: a word that it hides names, then one that it doesn't.
    let mut feed = PrejoinMaskFeed::default();
    for (v, j) in [roster.clone(), hides.clone(), shows.clone()] {
        feed.event(v, &j, ME);
    }
    feed.placed(PrejoinMasking::new(THREAD, "0", None, Vec::new()), ME);
    assert!(matches!(
        feed.masking().and_then(|m| m.step(ME)),
        Some(PrejoinMaskStep::Forget(..))
    ));
    // Once placed, an update is noted at once.
    let mut feed = PrejoinMaskFeed::default();
    feed.placed(PrejoinMasking::new(THREAD, "0", None, Vec::new()), ME);
    assert!(feed.event(roster.0.clone(), &roster.1, ME));
    assert!(feed.event(hides.0, &hides.1, ME));
    assert!(matches!(
        feed.masking().and_then(|m| m.step(ME)),
        Some(PrejoinMaskStep::Keep(..))
    ));
}

/// TASK-0901 (Codex security review): updates lost before the meeting
/// named its masking (the event hub lagged, pushes were lost, or more
/// came while it was placed than are kept) leave the chat masked, the
/// strict side, for an attendee. (A word already given that lets you see
/// names: what_let_you_see_names_before_a_loss_waits_for_a_word_from_after.)
#[test]
fn updates_lost_before_the_masking_is_named_leave_the_chat_masked() {
    use crate::backend::calling::{PrejoinMaskFeed, PrejoinMaskStep, PrejoinMasking};
    let roster = prejoin_roster(&[(ME, "attendee", false, ""), (ANN, "attendee", true, "")]);
    let keeps = |feed: &mut PrejoinMaskFeed| {
        matches!(
            feed.masking().and_then(|m| m.step(ME)),
            Some(PrejoinMaskStep::Keep(..))
        )
    };
    // Placed, then lost.
    let mut feed = PrejoinMaskFeed::default();
    feed.placed(PrejoinMasking::new(THREAD, "0", None, Vec::new()), ME);
    feed.event(roster.0.clone(), &roster.1, ME);
    assert!(!keeps(&mut feed), "no word yet");
    feed.lost();
    assert!(keeps(&mut feed), "lost: masked");
    // Lost while it was placed: masked once it is.
    let mut feed = PrejoinMaskFeed::default();
    feed.lost();
    feed.event(roster.0.clone(), &roster.1, ME);
    feed.placed(PrejoinMasking::new(THREAD, "0", None, Vec::new()), ME);
    assert!(keeps(&mut feed), "lost while placed: masked");
    // More came while it was placed than are kept: lost (the first,
    // your role, among them), so the masking is the strict one.
    let mut feed = PrejoinMaskFeed::default();
    let (other, other_json) = prejoin_roster(&[(BOB, "attendee", true, "")]);
    for _ in 0..257 {
        feed.event(other.clone(), &other_json, ME);
    }
    feed.placed(PrejoinMasking::new(THREAD, "0", None, Vec::new()), ME);
    assert!(keeps(&mut feed), "more than kept: lost, masked");
    // The preheat's loop takes lagged and lost events as lost, and reads
    // the participant list anew (no unit seam: its select!).
    let backend = include_str!("backend.rs");
    assert!(
        backend
            .contains("Ok(_) | Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => None,")
    );
    assert!(backend.contains(
        "Ok(ev) if ev.kind != teams_cli::event_hub::EventKind::MessageLoss => Some(ev),"
    ));
    assert!(backend.contains("feed.lost();"));
    assert!(backend.contains("&& m.answered(list, &user_mri_any_thread())"));
}

/// What a pre-join's masking keeps for you, made into the chat's masking as
/// keep_prejoin_mask makes it: only when it names you an attendee.
fn prejoin_kept(m: &crate::backend::calling::PrejoinMasking) -> Option<Mask> {
    let Some(crate::backend::calling::PrejoinMaskStep::Keep(_, _, people, shown)) = m.step(ME)
    else {
        return None;
    };
    let list = people.as_array().cloned().unwrap_or_default();
    let mask = mask_of(true, &list, ME, THREAD, "Attendee", "Attendee (%1)");
    let me = list.iter().find(|p| p["id"] == ME)?;
    assert_eq!(me["role"], "attendee");
    Some(learn_names_shown(mask, &shown))
}

/// TASK-1221 (Codex security review on #803): updates lost while the
/// pre-join is open may have changed what lets you see names, the
/// meeting's word that it doesn't hide them or your role: no Forget or
/// Lift comes from what was known before, one not given yet waits, and
/// what was given last stands, until an update or the meeting's own answer
/// names it again; without one the chat is masked as for a meeting that
/// hides names, you an attendee, whoever it showed until then.
#[test]
fn what_let_you_see_names_before_a_loss_waits_for_a_word_from_after() {
    use crate::backend::calling::{MeetingAnswer, PrejoinMaskStep, PrejoinMasking};
    use teams_cli::calling::roster::roster_delta;
    let people = |mine: &str, real: &str| {
        let (_, j) = prejoin_roster(&[
            (ME, mine, false, ""),
            (ANN, "attendee", !real.is_empty(), real),
            (PRESENTER, "presenter", false, ""),
        ]);
        roster_delta(&j).unwrap()
    };
    // By the meeting's word (you an attendee), or by your role.
    let by_word = || PrejoinMasking::new(THREAD, "0", Some(false), people("attendee", ""));
    let by_role = || PrejoinMasking::new(THREAD, "0", Some(true), people("presenter", "Ann Lee"));
    let shows = |m: &PrejoinMasking| {
        matches!(
            m.step(ME),
            Some(PrejoinMaskStep::Forget(..) | PrejoinMaskStep::Lift(..))
        )
    };
    let you = |role: &str| people(role, "").into_iter().find(|p| p.id == ME);
    for (how, new) in [
        ("word", &by_word as &dyn Fn() -> PrejoinMasking),
        ("role", &by_role as &dyn Fn() -> PrejoinMasking),
    ] {
        // Given before the loss: it stands, nothing new comes of it.
        let mut m = new();
        assert!(!m.unanswered(ME), "{how}: nothing lost");
        let given = m.next(ME);
        assert!(given.is_some() && shows(&m), "{how}");
        m.lost();
        assert!(m.unanswered(ME), "{how}");
        assert_eq!(m.step(ME), given, "{how}: as it is on screen");
        assert_eq!(m.next(ME), None, "{how}");
        // Not given yet: it waits.
        let mut m = new();
        m.lost();
        assert_eq!(m.step(ME), None, "{how}: not from before the loss");
        // Asked, no answer: masked, you an attendee; those it showed too,
        // but its presenters.
        m.asked_again(MeetingAnswer::default(), m.losses(), ME);
        let mask = prejoin_kept(&m).unwrap_or_else(|| panic!("{how}: masked"));
        assert!(mask.identity_hidden(ANN), "{how}");
        assert_eq!(mask.hide(PRESENTER), None, "{how}");
        if how == "role" {
            let mut v = json!({ "text": "Hi Ann Lee" });
            mask.scrub(&mut v, false);
            assert_eq!(v["text"], "Hi Attendee", "the name you were given");
        }
        assert!(m.unanswered(ME), "{how}: asked again later");
        // Another loss doesn't show it again meanwhile.
        m.lost();
        assert!(prejoin_kept(&m).is_some(), "{how}: still masked");
        // An answer to the asking before that loss may be older than it.
        let (hides, role) = match how {
            "word" => (Some(false), None),
            _ => (Some(true), you("presenter")),
        };
        let says = || MeetingAnswer {
            hides,
            you: role.clone(),
        };
        m.asked_again(says(), m.losses() - 1, ME);
        assert!(!shows(&m), "{how}: an answer from before the loss");
        m.asked_again(says(), m.losses(), ME);
        assert!(shows(&m) && !m.unanswered(ME), "{how}: answered");
    }
    // The answer names what was lost: it hides names now, or you're an
    // attendee now. Ann, whom the roster from before shows, is hidden.
    let mut m = by_word();
    m.next(ME);
    m.lost();
    let hides = MeetingAnswer {
        hides: Some(true),
        you: you("attendee"),
    };
    m.asked_again(hides, m.losses(), ME);
    assert!(!m.unanswered(ME));
    assert!(prejoin_kept(&m).is_some_and(|k| k.identity_hidden(ANN)));
    let mut m = by_role();
    m.next(ME);
    m.lost();
    let demoted = MeetingAnswer {
        hides: Some(true),
        you: you("attendee"),
    };
    m.asked_again(demoted, m.losses(), ME);
    assert!(prejoin_kept(&m).is_some_and(|k| k.identity_hidden(ANN)));
}

/// TASK-1221: an update from after the loss that names what lets you see
/// names is a word on it as an answer is, and an answer that was asked for
/// before that update undoes nothing; one that names something else leaves
/// it open.
#[test]
fn an_update_after_a_loss_is_a_word_on_what_it_names() {
    use crate::backend::calling::{MeetingAnswer, PrejoinMaskStep, PrejoinMasking};
    let mine = |role: &str| prejoin_roster(&[(ME, role, false, "")]);
    let shows = prejoin_masking_word(false);
    let hides = prejoin_masking_word(true);
    let mut m = PrejoinMasking::new(THREAD, "0", Some(false), Vec::new());
    let (v, j) = mine("attendee");
    m.note(&v, &j, ME);
    m.lost();
    assert!(m.note(&v, &j, ME));
    assert!(m.unanswered(ME), "your role alone hides them");
    let (other, other_json) = prejoin_roster(&[(ANN, "attendee", false, "")]);
    m.note(&other, &other_json, ME);
    assert!(m.unanswered(ME), "someone else's role");
    // The same word again: nothing new, but from after the loss.
    assert!(m.note(&shows.0, &shows.1, ME));
    assert!(!m.unanswered(ME));
    assert!(matches!(m.step(ME), Some(PrejoinMaskStep::Forget(..))));
    let older = MeetingAnswer {
        hides: Some(true),
        you: None,
    };
    m.asked_again(older, m.losses(), ME);
    assert!(matches!(m.step(ME), Some(PrejoinMaskStep::Forget(..))));
    // Your role: a presenter's lift, whatever the word was before the loss.
    m.lost();
    let (v, j) = mine("presenter");
    m.note(&v, &j, ME);
    assert!(!m.unanswered(ME));
    assert!(matches!(m.step(ME), Some(PrejoinMaskStep::Lift(..))));
    // Then an attendee, the word still from before: asked.
    let (v, j) = mine("attendee");
    m.note(&v, &j, ME);
    assert!(m.unanswered(ME));
    m.note(&hides.0, &hides.1, ME);
    assert!(!m.unanswered(ME));
    assert!(matches!(m.step(ME), Some(PrejoinMaskStep::Keep(..))));
}

/// The joined call's people for its masking after lost updates, from the
/// roster as last known and the meeting's word from then.
fn call_mask_after(
    hides: bool,
    list: Vec<Value>,
    known: teams_cli::calling::after_loss::AfterLoss,
    losses: u64,
) -> Mask {
    let (hides, list, _) =
        crate::backend::calling::after_lost_updates(hides, list, ME, known, losses);
    mask_of(hides, &list, ME, THREAD, "Attendee", "Attendee (%1)")
}

/// TASK-1221: a joined call does the same. After a loss its names stay as
/// they are until the meeting was asked; without a word from after the loss
/// it is taken as hiding names, you an attendee: those it showed are
/// hidden, their names out of its text, its presenters shown.
#[test]
fn a_joined_calls_names_wait_for_a_word_from_after_a_loss() {
    use teams_cli::calling::after_loss::{AfterLoss, Taken};
    let shown = || {
        vec![
            json!({ "id": ME, "name": "Me Self", "role": "attendee" }),
            json!({ "id": ANN, "name": "Ann Lee", "role": "attendee" }),
            json!({ "id": PRESENTER, "name": "Pat Presenter", "role": "presenter" }),
        ]
    };
    let taken = |hides, list, known, losses| {
        crate::backend::calling::after_lost_updates(hides, list, ME, known, losses).2
    };
    let hidden_from_you = |m: &Mask| {
        let mut v = json!({ "text": "Hi Ann Lee and Pat Presenter" });
        m.scrub(&mut v, false);
        m.identity_hidden(ANN)
            && m.hide(PRESENTER).is_none()
            && v["text"] == "Hi Attendee and Pat Presenter"
    };
    // By the meeting's word that it doesn't hide names.
    let mut k = AfterLoss::new(0);
    assert_eq!(taken(false, shown(), k, 1), Taken::Waiting);
    assert!(!call_mask_after(false, shown(), k, 1).active, "as it is");
    k.asking_over(1);
    assert_eq!(taken(false, shown(), k, 1), Taken::Strict);
    assert!(hidden_from_you(&call_mask_after(false, shown(), k, 1)));
    k.word_named(1);
    assert!(!call_mask_after(false, shown(), k, 1).active, "named again");
    // By your role: the real names it gave you go too.
    let presenting = || {
        let mut l = roster("presenter");
        l[1]["unmasked_name"] = json!("Ann Lee");
        l[1]["name"] = json!("Attendee");
        l
    };
    let sees = |m: &Mask| !m.viewer_attendee && !m.identity_hidden(ANN) && !m.identity_hidden(BOB);
    let mut k = AfterLoss::new(0);
    assert_eq!(taken(true, presenting(), k, 1), Taken::Waiting);
    assert!(sees(&call_mask_after(true, presenting(), k, 1)), "as it is");
    k.asking_over(1);
    let strict = call_mask_after(true, presenting(), k, 1);
    assert!(strict.viewer_attendee && strict.identity_hidden(ANN) && strict.identity_hidden(BOB));
    k.role_named(1);
    assert!(sees(&call_mask_after(true, presenting(), k, 1)));
    // It hides names now, and you're an attendee, both known: whom the
    // roster from before the loss shows is hidden.
    let mut k = AfterLoss::new(0);
    k.word_named(1);
    k.role_named(1);
    assert!(hidden_from_you(&call_mask_after(true, shown(), k, 1)));
    // (Nothing lost: as the roster says.)
    let m = call_mask_after(true, shown(), AfterLoss::new(1), 1);
    assert!(m.active && !m.identity_hidden(ANN));
}

/// TASK-1221: the question after a loss waits for its turn behind another
/// request of the calls. Names show as before for 60 s from the loss, then
/// they are hidden as not known (a question never sent must never count as
/// "asked, no answer"); it stays in line, and its answer sets them right.
#[tokio::test(start_paused = true)]
async fn names_are_hidden_while_a_question_waits_too_long_for_its_turn() {
    use teams_cli::calling::after_loss::{AfterLoss, TURN_WAIT, Taken, Went, in_line};
    let secs = std::time::Duration::from_secs;
    let known = Mutex::new(AfterLoss::new(0));
    let change = |f: fn(&mut AfterLoss)| f(&mut known.lock().unwrap());
    // How the meeting's state is taken, and whether a name of it shows.
    let now = || {
        let k = *known.lock().unwrap();
        let (_, _, taken) =
            crate::backend::calling::after_lost_updates(false, roster("attendee"), ME, k, 1);
        let mask = call_mask_after(false, roster("attendee"), k, 1);
        (taken, !mask.active || !mask.identity_hidden(BOB))
    };
    let turn = std::sync::Arc::new(tokio::sync::Mutex::new(()));
    let held = turn.clone().lock_owned().await;
    tokio::spawn(async move {
        tokio::time::sleep(secs(90)).await;
        drop(held);
    });
    let went = Went::default();
    let question = async {
        let _turn = turn.lock().await;
        went.set();
        tokio::time::sleep(secs(5)).await;
        // It doesn't hide names: known from after the loss.
        change(|k| k.word_named(1));
    };
    let by = tokio::time::Instant::now() + TURN_WAIT;
    let late = async { change(|k| k.not_asked_in_time(1)) };
    let looks = async {
        tokio::time::sleep(secs(59)).await;
        assert_eq!(now(), (Taken::Waiting, true), "as before the loss");
        tokio::time::sleep(secs(2)).await;
        assert_eq!(now(), (Taken::Unasked, false), "not known");
        tokio::time::sleep(secs(32)).await;
        assert_eq!(now(), (Taken::Unasked, false), "asked, not answered yet");
        tokio::time::sleep(secs(3)).await;
        assert_eq!(now(), (Taken::Known, true), "answered");
    };
    tokio::join!(in_line(&went, by, question, late), looks);
    // Asked in vain is another state, and stays the one taken.
    let mut k = AfterLoss::new(0);
    k.asking_over(1);
    k.not_asked_in_time(1);
    assert_eq!(k.taken(1, true, false), Taken::Strict);
}

/// TASK-1221: the pre-join's question the same: names show for 60 s at most
/// while it waits for its turn, counted from the first loss that left them
/// open; then the chat is masked until the answer.
#[tokio::test(start_paused = true)]
async fn the_prejoin_masks_while_its_question_waits_too_long_for_its_turn() {
    use crate::backend::calling::{MeetingAnswer, PrejoinMaskStep, PrejoinMasking};
    use teams_cli::calling::after_loss::TURN_WAIT;
    let (_, j) = prejoin_roster(&[(ME, "attendee", false, ""), (ANN, "attendee", false, "")]);
    let people = teams_cli::calling::roster::roster_delta(&j).unwrap();
    let mut m = PrejoinMasking::new(THREAD, "0", Some(false), people);
    let start = tokio::time::Instant::now();
    assert_eq!(m.ask_by(None, ME), None, "nothing lost");
    assert!(matches!(m.next(ME), Some(PrejoinMaskStep::Forget(..))));
    m.lost();
    assert_eq!(m.ask_by(None, ME), Some(start + TURN_WAIT));
    tokio::time::sleep(std::time::Duration::from_secs(30)).await;
    m.lost();
    // (The question on the first loss went; the second's hasn't.)
    assert_eq!(m.ask_by(Some(1), ME), Some(start + TURN_WAIT));
    assert_eq!(m.ask_by(Some(2), ME), None, "it went");
    assert!(m.next(ME).is_none(), "as before the loss");
    m.not_asked_in_time();
    assert!(matches!(m.next(ME), Some(PrejoinMaskStep::Keep(..))));
    assert_eq!(m.ask_by(None, ME), None);
    assert!(m.unanswered(ME), "still to be asked");
    let shows = MeetingAnswer {
        hides: Some(false),
        you: None,
    };
    m.asked_again(shows, 2, ME);
    assert!(matches!(m.next(ME), Some(PrejoinMaskStep::Forget(..))));
    assert!(!m.unanswered(ME));
}

/// TASK-1221: a presenter whose role was unknown for a while after lost
/// updates, and is known again: the names given them are back in the text,
/// as beside the people.
#[test]
fn a_presenter_known_again_after_a_loss_reads_names_again() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    use teams_cli::calling::after_loss::AfterLoss;
    let text = || {
        let mut v = json!({ "text": "Hi Bob Ray" });
        current().scrub(&mut v, false);
        v["text"].as_str().unwrap_or_default().to_string()
    };
    let mut k = AfterLoss::new(0);
    set(call_mask_after(true, roster("presenter"), k, 1));
    assert_eq!(text(), "Hi Bob Ray");
    k.asking_over(1);
    set(call_mask_after(true, roster("presenter"), k, 1));
    assert_eq!(text(), "Hi Attendee");
    k.role_named(1);
    set(call_mask_after(true, roster("presenter"), k, 1));
    assert_eq!(text(), "Hi Bob Ray");
    assert!(!current().identity_hidden(BOB));
    forget();
}

/// TASK-1221: where a loss is seen and what is asked (no unit seam: the
/// push loop, the calls' slot and the Qt thread). Every loss counts and is
/// told to the call shown at once, as each event after it is; every answer
/// of UpdateConversationLinks goes through the one function that reads it;
/// the pre-join asks from its loop, and masks when its call is over; a held
/// call and a held main meeting hear your role as the call shown does.
#[test]
fn every_loss_and_every_answer_reaches_the_calls_state() {
    let backend = include_str!("backend.rs");
    let calling = include_str!("backend_calling.rs");
    let events = include_str!("backend_qobject.rs");
    assert!(
        body(backend, "pub(crate) fn note_pushes_lost()")
            .contains("teams_cli::calling::after_loss::note_loss();")
    );
    let lines: Vec<&str> = events.lines().map(str::trim).collect();
    let after = |line: &str| -> Vec<&str> {
        let at = |i: usize| lines.get(i + 1).copied().unwrap_or_default();
        (0..lines.len())
            .filter(|&i| lines[i] == line)
            .map(at)
            .collect()
    };
    let told = "super::call_after_loss().await;";
    assert_eq!(after("super::note_pushes_lost();"), [told, told]);
    assert_eq!(after("on_call_event(&call, &ev.json).await;"), [told]);
    for (asks, counted) in [
        ("async fn resend_call_links(", "async fn resend_call_links("),
        ("async fn move_call_links<", "async fn move_call_links<"),
        ("fn ask_shown_meeting(", "async fn meeting_state("),
        ("fn keep_alive_answered(", "async fn meeting_state("),
    ] {
        assert!(
            body(backend, asks).contains("links_answered(&"),
            "{asks}: its answer is read"
        );
        assert!(
            body(backend, counted)
                .contains("let asked = teams_cli::calling::after_loss::losses();"),
            "{counted}: when it was asked"
        );
    }
    assert!(
        body(backend, "pub(super) fn start_links_update(")
            .contains("call_links::tell_keep_alive_answers_to(keep_alive_answered);")
    );
    // A question never sent must never count as "asked, no answer": its time
    // runs from when it goes, never while it waits for its turn, and it goes
    // where the call is by then (call_links::ask_conversation).
    let state = body(backend, "async fn meeting_state(");
    let turn = state.find("links_update::turn().lock().await;").unwrap();
    assert!(
        turn < state
            .find("call_links::ask_conversation(question, limit, went).await")
            .unwrap()
    );
    for waits in ["fn ask_shown_meeting(", "async fn meeting_state("] {
        assert!(!body(backend, waits).contains("timeout("), "{waits}");
    }
    assert!(calling.contains("match update.send_within(after_loss::ANSWER_WAIT, &went).await {"));
    // Still in line 60 s after the loss, it hides names as not known yet: a
    // state of its own, on the call shown and in the pre-join.
    let shown = body(backend, "fn ask_shown_meeting(");
    assert!(shown.contains("let by = after_loss::ask_by();"));
    assert!(shown.contains("in_line(&went, by, question, not_asked_in_time(&id, lost)).await"));
    let late = body(backend, "async fn not_asked_in_time(");
    assert!(late.contains("conversation_update_logic::not_asked_in_time(&mut slot, id, lost,"));
    assert!(!late.contains("asking_over("));
    assert!(shown.contains("if !asked_last().unasked(&id, lost) {"));
    assert!(body(backend, "async fn preheat_for_prejoin(").contains("m.not_asked_in_time();"));
    let remask = body(calling, "pub(crate) fn remask_call_views()");
    assert!(remask.contains("after_lost_updates(hides, list, &me, known, after_loss::losses())"));
    assert!(remask.contains("ask_shown_meeting(call);"));
    let prejoin = body(backend, "async fn preheat_for_prejoin(");
    assert!(prejoin.contains("calling::ask_prejoin_meeting(tag.clone(), link.clone(),"));
    assert_eq!(prejoin.matches("feed.over(&qt, request.id());").count(), 3);
    assert!(backend.contains("tagged_call_logic::held_main_role_heard(&mut slot, &mine);"));
    assert!(backend.contains("call.hear_roster(&delta);"));
    assert!(include_str!("call_waiting.rs").contains("c.hear_roster(&delta);"));
    // What the preheated call's updates say of the meeting is the joined
    // call's too (tagged_call_logic's preheat_event keeps those that come
    // while it is placed).
    assert!(prejoin.contains("tagged_call_logic::note_early(&mut call, early);"));
}

/// TASK-0901: the meeting's participant list, asked for once the preheat
/// is placed (as a joined call's seed_roster asks) and when updates were
/// lost, adds who the roster hadn't, but doesn't undo an update that came
/// while it was asked for.
#[test]
fn the_participant_list_adds_people_but_undoes_no_newer_update() {
    use crate::backend::calling::{PrejoinMaskStep, PrejoinMasking};
    let mut m = PrejoinMasking::new(THREAD, "0", Some(true), Vec::new());
    m.asked();
    let (v, j) = prejoin_roster(&[(ME, "attendee", false, "")]);
    m.note(&v, &j, ME);
    let (_, older) = prejoin_roster(&[(ME, "presenter", false, ""), (ANN, "attendee", true, "")]);
    let list = teams_cli::calling::roster::roster_delta(&older).unwrap();
    assert!(m.answered(list, ME));
    let Some(PrejoinMaskStep::Keep(_, _, people, _)) = m.step(ME) else {
        panic!("still an attendee: the list is older than the update");
    };
    assert!(people.to_string().contains(ANN), "Ann added: {people}");
}

/// TASK-0901: the update that lets you in from the lobby names the
/// meeting's masking as the joined call reads it (the same capability
/// object; Teams' lobby answer has none): the pre-join notes it.
#[test]
fn a_preheat_let_in_from_the_lobby_notes_the_masking_its_admission_names() {
    use crate::backend::calling::{PrejoinMaskStep, PrejoinMasking};
    let v = json!({ "callAgentPath": "conversation/conversationUpdate/", "body": {
        "activeModalities": { "call": { "callModalityState": "connected" } },
        "meetingDetails": { "meetingCapability": { "maskIdentitiesForRole": "Attendee" } } } });
    let j = v.to_string();
    assert!(teams_cli::calling::outgoing::lobby_admission(&j).is_some());
    assert!(
        teams_cli::calling::meeting_options::meeting_capability_after(&v, &Default::default())
            .is_some_and(|c| c.mask_identities),
        "as the joined call reads it"
    );
    let mut m = PrejoinMasking::new(THREAD, "0", None, Vec::new());
    let (r, rj) = prejoin_roster(&[(ME, "attendee", false, "")]);
    m.note(&r, &rj, ME);
    assert!(m.note(&v, &j, ME));
    assert!(matches!(m.step(ME), Some(PrejoinMaskStep::Keep(..))));
}

/// TASK-0901 (Codex): two meetings' masks for one chat hide whatever
/// either hides, text included, either way round, and no one else: for
/// everyone, listed in one, in both or in neither, over every way one
/// person can stand in each (not there, not masked, masked with their real
/// name given you, masked by a name, masked bare), a second person (not
/// there, shown under the first one's name, masked), your role in each and
/// whether each masks at all. Someone hidden in the union whose real name
/// either gave you is taken out of the text; a name is shown as it is only
/// when both show it (one that masks nothing shows every name). Folded
/// three at a time (fold_into), the order makes no difference.
#[test]
fn a_union_of_masks_hides_whatever_either_hides_text_included() {
    const CAT: &str = "8:orgid:00000000-0000-0000-0000-0000000000c3";
    let anns: [Option<Value>; 5] = [
        None,
        Some(json!({ "id": ANN, "name": "Ann Lee", "role": "attendee" })),
        Some(
            json!({ "id": ANN, "name": "Attendee", "role": "attendee", "identity_masked": true, "unmasked_name": "Ann Lee" }),
        ),
        Some(json!({ "id": ANN, "name": "Ann Lee", "role": "attendee", "identity_masked": true })),
        Some(json!({ "id": ANN, "name": "", "role": "attendee", "identity_masked": true })),
    ];
    let bobs: [Option<Value>; 3] = [
        None,
        // (Someone else of the same name, shown as they are.)
        Some(json!({ "id": BOB, "name": "Ann Lee", "role": "attendee" })),
        Some(json!({ "id": BOB, "name": "Bob Ray", "role": "attendee", "identity_masked": true })),
    ];
    let masks_of = |bobs: &[Option<Value>]| {
        let mut masks = Vec::new();
        for ann in &anns {
            for bob in bobs {
                for role in ["attendee", "presenter"] {
                    for active in [true, false] {
                        let mut r = vec![json!({ "id": ME, "name": "Me Self", "role": role })];
                        r.extend(ann.clone());
                        r.extend(bob.clone());
                        masks.push(mask_of(
                            active,
                            &r,
                            ME,
                            CHANNEL,
                            "Attendee",
                            "Attendee (%1)",
                        ));
                    }
                }
            }
        }
        masks
    };
    let rank = |m: Option<Masked>| m.map_or(0, |m| if m.identity_shown { 1 } else { 2 });
    let hides = |m: &Mask| rank(m.hide(ANN)) == 2;
    let text_hidden = |m: &Mask, name: &str| {
        let mut v = json!({ "text": format!("Hi {name}") });
        m.scrub(&mut v, false);
        !v["text"].as_str().unwrap_or_default().contains(name)
    };
    let shows_name = |m: &Mask, name: &str| !m.active || m.named.contains(&fold(name));
    let knows = |m: &Mask| m.revealed.get(&canon(ANN)).is_some_and(|n| n == "Ann Lee");
    let masks = masks_of(&bobs);
    let mut cases = 0;
    for a in &masks {
        for b in &masks {
            for u in [union(a.clone(), b.clone()), union(b.clone(), a.clone())] {
                let case = format!("{a:?}\n{b:?}\n{u:?}");
                assert_eq!(u.active, a.active || b.active, "{case}");
                for id in [ANN, BOB, CAT] {
                    assert_eq!(
                        rank(u.hide(id)),
                        rank(a.hide(id)).max(rank(b.hide(id))),
                        "{id} as the stricter of the two shows them: {case}"
                    );
                }
                for name in ["Ann Lee", "Bob Ray"] {
                    if text_hidden(a, name) || text_hidden(b, name) {
                        assert!(text_hidden(&u, name), "out of either's text: {case}");
                    }
                }
                for name in ["Ann Lee", "Bob Ray", "Me Self"] {
                    if shows_name(&u, name) {
                        assert!(
                            shows_name(a, name) && shows_name(b, name),
                            "{name} shown by both: {case}"
                        );
                    }
                }
                if hides(&u) && (knows(a) || knows(b)) {
                    assert!(
                        text_hidden(&u, "Ann Lee"),
                        "a real name of someone hidden: {case}"
                    );
                    assert!(!u.named.contains(&fold("Ann Lee")), "{case}");
                }
                cases += 1;
            }
        }
    }
    assert_eq!(cases, 2 * 60 * 60);
    // Three folded, in every order: the same.
    let few = masks_of(&bobs[..1]);
    let sorted = |mut v: Vec<String>| {
        v.sort();
        v
    };
    let seen = |m: &Mask| {
        (
            m.active,
            m.viewer_attendee,
            [ANN, BOB, CAT].map(|id| m.hide(id)),
            sorted(m.named.clone()),
            sorted(m.hidden_names.clone()),
        )
    };
    let mut folds = 0;
    for x in &few {
        for y in &few {
            for z in &few {
                let orders = [
                    [x, y, z],
                    [x, z, y],
                    [y, x, z],
                    [y, z, x],
                    [z, x, y],
                    [z, y, x],
                ];
                let all: Vec<_> = orders
                    .iter()
                    .map(|[p, q, r]| {
                        let w = fold_into(None, Mask::clone(p));
                        let w = fold_into(Some(w), Mask::clone(q));
                        seen(&fold_into(Some(w), Mask::clone(r)))
                    })
                    .collect();
                assert!(
                    all.iter().all(|s| *s == all[0]),
                    "{x:?}\n{y:?}\n{z:?}\n{all:?}"
                );
                folds += 1;
            }
        }
    }
    assert_eq!(folds, 20 * 20 * 20);
}

/// TASK-0901 (Codex): a meeting that masks attendees hides whom it doesn't
/// list, so a union with one that lists them as shown hides them: the
/// first mask hiding them by leaving them out.
#[test]
fn a_union_hides_whom_its_first_mask_hides_by_leaving_them_out() {
    let (hides, shows) = absent_and_shown();
    let u = union(hides, shows);
    assert!(u.identity_hidden(ANN), "hidden by the first: {u:?}");
}

/// The same, the second mask hiding them by leaving them out.
#[test]
fn a_union_hides_whom_its_second_mask_hides_by_leaving_them_out() {
    let (hides, shows) = absent_and_shown();
    let u = union(shows, hides);
    assert!(u.identity_hidden(ANN), "hidden by the second: {u:?}");
}

/// Of two ways to show someone alike but for the name (two meetings gave
/// different real names), the union takes the same one either way round.
#[test]
fn of_two_alike_the_union_takes_the_same_either_way() {
    let shown = |name: &str| {
        Some(Masked {
            name: name.into(),
            identity_shown: true,
        })
    };
    let (x, y) = (shown("Attendee (Ann Lee)"), shown("Attendee (Ann L.)"));
    assert_eq!(
        stricter(x.clone(), y.clone()),
        stricter(y, x),
        "either way round"
    );
}

/// An attendee's mask that doesn't list Ann (hides her), and a presenter's
/// that shows her as she is.
fn absent_and_shown() -> (Mask, Mask) {
    let hides = mask_of(
        true,
        &[json!({ "id": ME, "name": "Me Self", "role": "attendee" })],
        ME,
        CHANNEL,
        "Attendee",
        "Attendee (%1)",
    );
    assert!(hides.hide(ANN).is_some());
    let shows = mask_of(
        true,
        &[
            json!({ "id": ME, "name": "Me Self", "role": "presenter" }),
            json!({ "id": ANN, "name": "Ann Lee", "role": "attendee" }),
        ],
        ME,
        CHANNEL,
        "Attendee",
        "Attendee (%1)",
    );
    assert!(shows.hide(ANN).is_none());
    (hides, shows)
}

/// TASK-0901 (Codex): a meeting that masks nothing hides no one, whatever
/// your role in it: with a presenter's mask (which hides no one it
/// doesn't list) the union hides no one either, and a meeting that masks
/// nothing takes no name shown as it is from the other's.
#[test]
fn a_meeting_that_masks_nothing_adds_nothing_to_the_union() {
    let presenter = mask_of(
        true,
        &[
            json!({ "id": ME, "name": "Me Self", "role": "presenter" }),
            json!({ "id": BOB, "name": "Bob Ray", "role": "attendee" }),
        ],
        ME,
        CHANNEL,
        "Attendee",
        "Attendee (%1)",
    );
    // (Whatever role it records, here an attendee's: a mask made by
    // mask_of records none, one read back from the file may.)
    let nothing = Mask {
        viewer_attendee: true,
        ..mask_of(
            false,
            &[json!({ "id": ME, "name": "Me Self", "role": "attendee" })],
            ME,
            CHANNEL,
            "Attendee",
            "Attendee (%1)",
        )
    };
    for u in [
        union(presenter.clone(), nothing.clone()),
        union(nothing.clone(), presenter.clone()),
    ] {
        assert!(u.hide(ANN).is_none(), "no one hides Ann: {u:?}");
        assert!(!u.viewer_attendee, "{u:?}");
    }
    let attendee = mask_of(
        true,
        &[
            json!({ "id": ME, "name": "Me Self", "role": "attendee" }),
            json!({ "id": BOB, "name": "Bob Ray", "role": "attendee" }),
        ],
        ME,
        CHANNEL,
        "Attendee",
        "Attendee (%1)",
    );
    for u in [
        union(attendee.clone(), nothing.clone()),
        union(nothing.clone(), attendee.clone()),
    ] {
        let mut e = json!({ "name": "Bob Ray" });
        u.bare_name(&mut e, "name");
        assert_eq!(e["name"], "Bob Ray", "shown by the one that masks: {u:?}");
    }
}

/// TASK-0901 (Codex): made an attendee while the participant list was
/// asked for, its older answer brings back none of the real names the
/// demotion took, nor any for people new in it; nor when your role
/// wasn't known when it was asked for.
#[test]
fn a_list_asked_for_as_a_presenter_shows_no_real_name_after_a_demotion() {
    use crate::backend::calling::{PrejoinMaskStep, PrejoinMasking};
    let list = || {
        let (_, older) = prejoin_roster(&[
            (ME, "presenter", false, ""),
            (ANN, "attendee", true, "Ann Lee"),
            (BOB, "attendee", true, "Bob Ray"),
        ]);
        teams_cli::calling::roster::roster_delta(&older).unwrap()
    };
    let mut m = PrejoinMasking::new(THREAD, "0", Some(true), Vec::new());
    let (v, j) = prejoin_roster(&[
        (ME, "presenter", false, ""),
        (ANN, "attendee", true, "Ann Lee"),
    ]);
    m.note(&v, &j, ME);
    m.asked();
    let (v, j) = prejoin_roster(&[(ME, "attendee", false, "")]);
    m.note(&v, &j, ME);
    assert!(m.answered(list(), ME));
    let Some(PrejoinMaskStep::Keep(_, _, people, _)) = m.step(ME) else {
        panic!("an attendee now: masked");
    };
    let text = people.to_string();
    assert!(
        !text.contains("Ann Lee") && !text.contains("Bob Ray"),
        "demoted while asked: {people}"
    );
    // Your role not known when it was asked for.
    let mut m = PrejoinMasking::new(THREAD, "0", Some(true), Vec::new());
    m.asked();
    let (v, j) = prejoin_roster(&[(ME, "attendee", false, "")]);
    m.note(&v, &j, ME);
    assert!(m.answered(list(), ME));
    let Some(PrejoinMaskStep::Keep(_, _, people, _)) = m.step(ME) else {
        panic!("an attendee: masked");
    };
    assert!(
        !people.to_string().contains("Ann Lee"),
        "role not known: {people}"
    );
}

/// A participant list's answer as `OutgoingCall::participants_from` makes
/// it: each person (id, display name, whether hidden, real name) named
/// by the list alone.
fn list_answer(
    people: &[(&str, &str, bool, &str)],
) -> Vec<teams_cli::calling::roster::Participant> {
    let mut map = serde_json::Map::new();
    for (id, name, masked, real) in people {
        let mut details = json!({ "displayName": name });
        if !real.is_empty() {
            details["nonMaskedDisplayName"] = json!(real);
        }
        map.insert(
            id.to_string(),
            json!({ "state": "active", "meetingRole": "attendee", "isIdentityMasked": masked, "details": details }),
        );
    }
    let v =
        json!({ "callAgentPath": "conversation/rosterUpdate/", "body": { "participants": map } });
    let mut list = teams_cli::calling::roster::roster_delta(&v.to_string()).unwrap();
    for p in &mut list {
        p.listed_only = true;
    }
    list
}

/// Codex: someone an update names while the participant list is asked
/// for is filtered out of its answer (older state mustn't undo newer),
/// but the names it gives them are learned all the same: an attendee
/// whose roster names Ann only as hidden, then whose list says "Ann
/// Lee", has "Ann Lee" out of the text. The answer counts as a change
/// when it only gave names (the masking is kept again), and a real name
/// the list gives an attendee is learned before it is dropped. Made-up
/// names.
#[test]
fn a_participant_lists_names_are_learned_whatever_its_filter_drops() {
    use crate::backend::calling::{PrejoinMaskStep, PrejoinMasking};
    let shows = |m: &PrejoinMasking, how: &str, t: &str| {
        let Some(PrejoinMaskStep::Keep(_, _, people, shown)) = m.step(ME) else {
            panic!("{how}: an attendee: masked");
        };
        let list = people.as_array().cloned().unwrap_or_default();
        let mask = learn_names_shown(
            mask_of(true, &list, ME, THREAD, "Attendee", "Attendee (%1)"),
            &shown,
        );
        let mut v = json!({ "text": t });
        mask.scrub(&mut v, false);
        v["text"].as_str().unwrap_or_default().to_string()
    };
    let start = || {
        let mut m = PrejoinMasking::new(THREAD, "0", Some(true), Vec::new());
        let (v, j) = prejoin_roster(&[(ME, "attendee", false, ""), (ANN, "attendee", true, "")]);
        assert!(m.note(&v, &j, ME));
        m.asked();
        // (An update names Ann, hidden, while the list is asked for.)
        let (v, j) = prejoin_roster(&[(ANN, "attendee", true, "")]);
        m.note(&v, &j, ME);
        m
    };
    // Only Ann in the answer: nothing of it is applied, yet it changed
    // what is masked.
    let mut m = start();
    assert!(
        m.answered(list_answer(&[(ANN, "Ann Lee", false, "")]), ME),
        "names only: published"
    );
    assert_eq!(
        shows(&m, "names only", "Hi Ann Lee"),
        "Hi Attendee",
        "names only: the list's name"
    );
    // Ann and someone the list alone names: the same.
    let mut m = start();
    assert!(m.answered(
        list_answer(&[(ANN, "Ann Lee", false, ""), (BOB, "Bob Ray", false, "")]),
        ME
    ));
    assert_eq!(
        shows(&m, "with another", "Hi Ann Lee"),
        "Hi Attendee",
        "with another: the list's name"
    );
    // A real name the list gives an attendee: learned before it goes.
    let mut m = start();
    m.answered(list_answer(&[(ANN, "Attendee", true, "Ann Lee")]), ME);
    assert_eq!(
        shows(&m, "order", "Hi Ann Lee"),
        "Hi Attendee",
        "order: the list's real name"
    );
}

/// The same in a joined call: the names its lists and updates give
/// (note_call_names, before anything filters or drops them) are learned
/// by the call's masking when it is made again (set), and only a new
/// name asks for that.
#[test]
fn a_joined_calls_names_are_learned_by_its_masking() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    let roster = [
        json!({ "id": ME, "name": "Me Self", "role": "attendee" }),
        json!({ "id": ANN, "name": "Attendee", "role": "attendee", "identity_masked": true }),
    ];
    let of = || mask_of(true, &roster, ME, THREAD, "Attendee", "Attendee (%1)");
    let shows = |t: &str| {
        let msg = json!([{ "sender_mri": PRESENTER, "chat_id": THREAD, "text": t }]).to_string();
        serde_json::from_str::<Value>(&scrub_chat_json(THREAD, &msg)).unwrap()[0]["text"]
            .as_str()
            .unwrap_or_default()
            .to_string()
    };
    set(of());
    assert!(note_call_names(THREAD, [(ANN, "Ann Lee")]), "a new name");
    assert!(
        !note_call_names(THREAD, [(ANN, "Ann Lee")]),
        "the same again"
    );
    assert!(set(of()), "the masking made again changed");
    assert_eq!(shows("Hi Ann Lee"), "Hi Attendee", "call: the list's name");
    // (Another call's thread starts them again.)
    assert!(note_call_names("19:other@thread.v2", [(ANN, "Ann Lee")]));
    forget();
}

/// The joined call's participant lists (seed_roster's, and the one read
/// after the push address changed) go through the same rule before they
/// are applied.
#[test]
fn the_joined_calls_lists_lose_their_real_names_unless_you_present() {
    let backend = include_str!("backend.rs");
    let seed = &backend[backend.find("fn seed_roster(").unwrap()..];
    let seed = &seed[..seed.find("\n}\n").unwrap()];
    // (roster_seed_logic::missing takes them out, then filters.)
    let logic = include_str!("roster_seed_logic.rs");
    let missing = &logic[logic.find("pub(super) fn missing(").unwrap()..];
    let missing = &missing[..missing.find("\n}\n").unwrap()];
    assert!(
        missing.find("list_names_for_role(").unwrap()
            < missing.find("roster::list_additions(").unwrap()
    );
    let strip = seed.find("roster_seed_logic::missing(").unwrap();
    assert!(
        strip < seed.find("apply_roster(missing)").unwrap(),
        "seed_roster: only what is left of the list is applied"
    );
    // (Its names noted for the masking before the real ones go and the
    // filter drops anyone: Codex.)
    let noted = seed
        .find("note_call_names_of(&people)")
        .expect("seed_roster notes the list's names");
    assert!(noted < strip, "seed_roster: noted before the real names go");
    assert!(
        seed[noted..strip].contains("remask_call_views()"),
        "seed_roster: masked again when a name was new"
    );
    let reread = backend.find("roster::list_changes(").unwrap();
    let strip = backend[..reread].rfind("list_names_for_role(").unwrap();
    assert!(
        backend[strip..reread].contains("&mut people"),
        "the list read after the push address changed"
    );
    assert!(!backend[strip..reread].contains("\nfn "));
    let noted = backend[..strip]
        .rfind("note_call_names_of(&people)")
        .unwrap();
    assert!(
        !backend[noted..strip].contains("\nfn "),
        "the list read after the push address changed: noted before the real names go"
    );
    // (An update's names too, before a demotion drops the real ones.)
    let calling = include_str!("backend_calling.rs");
    let apply = &calling[calling.find("pub(super) fn apply_roster(").unwrap()..];
    let noted = apply
        .find("note_call_names_of(&delta)")
        .expect("apply_roster notes the update's names");
    assert!(noted < apply.find("roster::apply(&mut roster, delta)").unwrap());
    assert!(noted < apply.find("drop_unmasked_if_demoted(").unwrap());
}

fn channel_shows(text: &str) -> String {
    let msg = json!([{ "sender_mri": PRESENTER, "chat_id": CHANNEL, "text": text }]).to_string();
    serde_json::from_str::<Value>(&scrub_chat_json(CHANNEL, &msg)).unwrap()[0]["text"]
        .as_str()
        .unwrap()
        .to_string()
}

/// Codex security review: a channel call whose post isn't known yet keeps
/// its masking for the whole channel together with what an earlier
/// meeting kept there, so someone that meeting hid and this one shows
/// (Cid) stays hidden in the channel's history: when the call ends before
/// its post is known, when OST stops while it runs (the file holds only
/// what's kept), and, once the post is known, the channel's own entry is
/// as it was. Made-up names.
const CID: &str = "8:orgid:00000000-0000-0000-0000-0000000000c7";

fn cid_hidden_before() -> Mask {
    mask_of(
        true,
        &[
            json!({ "id": ME, "name": "Me Self", "role": "attendee" }),
            json!({ "id": CID, "name": "Cid Real", "role": "attendee", "identity_masked": true }),
        ],
        ME,
        CHANNEL,
        "Attendee",
        "Attendee (%1)",
    )
}

/// The earlier meeting kept for the channel, then a call there that shows
/// Cid, its post not known yet.
fn cid_shown_in_a_call() {
    forget();
    assert!(keep_prejoin(cid_hidden_before()));
    let mut r = roster("attendee");
    r.push(json!({ "id": CID, "name": "Cid Real", "role": "presenter" }));
    assert!(set(mask_of(
        true,
        &r,
        ME,
        CHANNEL,
        "Attendee",
        "Attendee (%1)"
    )));
    let mut v = json!({ "text": "Hi Cid Real" });
    current().scrub(&mut v, false);
    assert_eq!(v["text"], "Hi Cid Real", "the call itself shows Cid");
}

fn cid_hidden_in(m: &Mask, how: &str) {
    let mut v = json!({ "text": "Hi Cid Real" });
    m.scrub(&mut v, false);
    assert_eq!(v["text"], "Hi Attendee", "{how}");
}

fn channel_entry() -> Mask {
    state()
        .kept
        .get(CHANNEL)
        .cloned()
        .expect("the channel's own entry")
}

#[test]
fn a_channel_call_ended_before_its_post_keeps_what_an_earlier_meeting_hid() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    cid_shown_in_a_call();
    assert!(set(mask_of(
        false,
        &[],
        ME,
        "",
        "Attendee",
        "Attendee (%1)"
    )));
    cid_hidden_in(&channel_entry(), "ended: Cid stays hidden in the channel");
    assert_eq!(
        channel_shows("Hi Cid Real"),
        "Hi Attendee",
        "ended: the channel's chat"
    );
    forget();
}

#[test]
fn a_channel_call_before_its_post_keeps_what_an_earlier_meeting_hid_on_disk() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    cid_shown_in_a_call();
    let dir = std::env::temp_dir().join(format!("ost-mask-bare-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("meeting-masks.json");
    save_kept(&path, "a", &state().kept.clone());
    let (read, _) = load_kept_known(&path, "a");
    let _ = std::fs::remove_dir_all(&dir);
    forget();
    cid_hidden_in(&read[CHANNEL], "restart: Cid stays hidden in the channel");
}

#[test]
fn a_channel_calls_post_known_later_puts_back_what_an_earlier_meeting_kept() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    cid_shown_in_a_call();
    note_call_post(Some((CHANNEL, POST_A)));
    let entry = channel_entry();
    forget();
    assert_eq!(
        entry,
        cid_hidden_before(),
        "post known: the channel's own entry as it was"
    );
    cid_hidden_in(&entry, "post known: Cid stays hidden in the channel");
}

/// TASK-0901: a joined channel meeting's masking written before the call
/// slot named its post (the roster can come first) is kept for the whole
/// channel only until the post is known: then it moves under the post, and
/// the channel's own entry is as it was. A call that ended before its post
/// came leaves what it kept for the whole channel (the safe side).
#[test]
fn a_channel_calls_masking_written_before_its_post_moves_under_it() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    // What an older OST kept for the channel: Gail hidden.
    let gail = mask_of(
        true,
        &[
            json!({ "id": ME, "name": "Me Self", "role": "attendee" }),
            json!({ "id": GONE, "name": "Gail Gone", "role": "attendee", "identity_masked": true }),
        ],
        ME,
        CHANNEL,
        "Attendee",
        "Attendee (%1)",
    );
    assert!(keep_prejoin(gail.clone()));
    // The call's roster before its post: kept for the whole channel.
    assert!(set(channel_mask("")));
    assert_eq!(channel_shows("Hi Ann Lee"), "Hi Attendee");
    note_call_post(Some((CHANNEL, POST_A)));
    assert_eq!(current().post, POST_A);
    {
        let s = state();
        assert_eq!(
            s.kept.get(CHANNEL),
            Some(&gail),
            "the channel's own entry as it was"
        );
        assert!(s.kept.contains_key(&format!("{CHANNEL}#{POST_A}")));
    }
    // The call over, its own word lets its masking go; Gail stays hidden.
    assert!(set(mask_of(
        false,
        &[],
        ME,
        "",
        "Attendee",
        "Attendee (%1)"
    )));
    assert!(unkeep(CHANNEL, Some(POST_A)));
    assert_eq!(channel_shows("Hi Ann Lee"), "Hi Ann Lee");
    assert_eq!(channel_shows("Hi Gail Gone"), "Hi Attendee");
    // A call that ended before its post came: what it kept stays.
    assert!(set(channel_mask("")));
    assert!(set(mask_of(
        false,
        &[],
        ME,
        "",
        "Attendee",
        "Attendee (%1)"
    )));
    note_call_post(Some((CHANNEL, POST_B)));
    assert_eq!(channel_shows("Hi Ann Lee"), "Hi Attendee");
    assert!(!unkeep(CHANNEL, Some(POST_B)));
    forget();
}

/// The channel call's roster without Ann (she has left), post not named.
fn channel_call_without_ann() -> Mask {
    mask_of(
        true,
        &[
            json!({ "id": ME, "name": "Me Self", "role": "attendee" }),
            json!({ "id": PRESENTER, "name": "Pat Presenter", "role": "presenter" }),
        ],
        ME,
        CHANNEL,
        "Attendee",
        "Attendee (%1)",
    )
}

/// The channel meeting with post A, pre-joined (Ann hidden; kept under
/// the post), then joined after Ann left, its roster before its post:
/// once the post is named, what the pre-join learned stays (Ann's name
/// stays out of the chat and the call), whether it was learned this
/// session or read back from disk (Codex, TASK-0901).
fn the_post_keeps_what_was_kept_under_it(from_disk: bool) {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    let prejoin = channel_mask(POST_A);
    if from_disk {
        let dir = std::env::temp_dir().join(format!("ost-mask-post-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("meeting-masks.json");
        save_kept(
            &path,
            "a",
            &HashMap::from([(meeting_key(CHANNEL, POST_A), prejoin)]),
        );
        let read = load_kept_known(&path, "a").0;
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(read.len(), 1);
        state().kept.extend(read);
    } else {
        assert!(keep_prejoin(prejoin));
    }
    assert!(set(channel_call_without_ann()));
    assert_eq!(
        channel_shows("Hi Ann Lee"),
        "Hi Attendee",
        "before the post"
    );
    let _ = take_tightened();
    note_call_post(Some((CHANNEL, POST_A)));
    assert_eq!(channel_shows("Hi Ann Lee"), "Hi Attendee", "after the post");
    assert_eq!(current().post, POST_A);
    assert_eq!(current().hide(ANN), Some(hidden()), "in the call too");
    assert!(take_tightened(), "the call's views hide more than they did");
    {
        let s = state();
        let kept = s.kept.get(&meeting_key(CHANNEL, POST_A)).unwrap();
        assert_eq!(kept.hide(ANN), Some(hidden()));
        assert!(kept.hidden_names.contains(&"Ann Lee".to_string()));
    }
    // A later roster (still without Ann) learns from the call: she stays.
    set(channel_call_without_ann_at(POST_A));
    assert_eq!(channel_shows("Hi Ann Lee"), "Hi Attendee", "a later roster");
    forget();
}

fn channel_call_without_ann_at(post: &str) -> Mask {
    let mut m = channel_call_without_ann();
    m.post = post.into();
    m
}

/// A channel call's post named after its roster: what was kept under the
/// post (Ann's name, hidden by the pre-join) masks the call's views at
/// once, not at the next roster update; the views are asked to go out
/// again, once (Codex, TASK-0901). Naming the same post again asks nothing.
#[test]
fn a_post_that_hides_more_publishes_the_views_again() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    assert!(keep_prejoin(channel_mask(POST_A)));
    assert!(set(channel_call_without_ann()));
    // Ann isn't in the call's roster: the call's masking hides her as
    // anyone unknown, but it doesn't know her name yet, so a caption that
    // says it shows it.
    let said = json!([{ "sender_mri": PRESENTER, "text": "Hi Ann Lee" }]).to_string();
    assert!(
        scrub_call_json(&said, false).contains("Ann Lee"),
        "before the post"
    );
    let asked = republish_asked();
    note_call_post(Some((CHANNEL, POST_A)));
    assert_eq!(republish_asked(), asked + 1, "the views go out again");
    assert!(
        !scrub_call_json(&said, false).contains("Ann Lee"),
        "after the post"
    );
    note_call_post(Some((CHANNEL, POST_A)));
    assert_eq!(
        republish_asked(),
        asked + 1,
        "nothing changed: nothing asked"
    );
    forget();
}

#[test]
fn a_channel_calls_post_keeps_what_its_prejoin_learned() {
    the_post_keeps_what_was_kept_under_it(false);
}

#[test]
fn a_channel_calls_post_keeps_what_was_kept_on_disk() {
    the_post_keeps_what_was_kept_under_it(true);
}

/// A channel call's roster comes before its post, with the channel's
/// 32 meetings kept by their post; a pre-join of another meeting there
/// makes the 33rd, and the oldest (Gail hidden) is folded into the
/// channel's own entry, the call's masking standing in for it. Gail stays
/// masked meanwhile and after the post is named (Codex, TASK-0901).
#[test]
fn a_fold_while_a_channel_calls_post_is_unknown_is_kept() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    let first: u64 = 1_700_000_000_000;
    let week: u64 = 7 * 24 * 3600 * 1000;
    let post = |i: u64| (first + i * week).to_string();
    let mut gail = mask_of(
        true,
        &[
            json!({ "id": ME, "name": "Me Self", "role": "attendee" }),
            json!({ "id": GONE, "name": "Gail Gone", "role": "attendee", "identity_masked": true }),
        ],
        ME,
        CHANNEL,
        "Attendee",
        "Attendee (%1)",
    );
    gail.post = post(0);
    assert!(keep_prejoin(gail));
    for i in 1..KEPT_POSTS_PER_THREAD as u64 {
        assert!(keep_prejoin(channel_mask(&post(i))));
    }
    assert!(!state().kept.contains_key(CHANNEL));
    assert!(set(channel_mask("")));
    assert_eq!(channel_shows("Hi Gail Gone"), "Hi Attendee");
    // The 33rd: Gail's meeting is folded.
    assert!(keep_prejoin(channel_mask(&post(
        KEPT_POSTS_PER_THREAD as u64
    ))));
    assert!(!state().kept.contains_key(&meeting_key(CHANNEL, &post(0))));
    assert_eq!(channel_shows("Hi Gail Gone"), "Hi Attendee", "meanwhile");
    note_call_post(Some((CHANNEL, &post(KEPT_POSTS_PER_THREAD as u64 + 1))));
    assert_eq!(
        channel_shows("Hi Gail Gone"),
        "Hi Attendee",
        "after the post"
    );
    assert!(
        state().kept.contains_key(CHANNEL),
        "the fold kept for the channel"
    );
    // The call over, its own word lets its masking go: Gail's stays.
    assert!(set(mask_of(
        false,
        &[],
        ME,
        "",
        "Attendee",
        "Attendee (%1)"
    )));
    assert!(unkeep(
        CHANNEL,
        Some(&post(KEPT_POSTS_PER_THREAD as u64 + 1))
    ));
    assert_eq!(
        channel_shows("Hi Gail Gone"),
        "Hi Attendee",
        "after the call"
    );
    forget();
}

/// TASK-0903: a hidden name written with look-alike letters from another
/// script (its Unicode TR39 skeleton: a Cyrillic "А" and "е" for the Latin
/// letters) is found, in text and in HTML; a digit for a letter, ASCII
/// look-alikes, is out of scope and stays.
#[test]
fn a_name_in_look_alike_letters_is_masked() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    set(mask(true, "attendee"));
    let mut v = json!([{ "sender_mri": PRESENTER,
        "text": "Hi \u{410}nn L\u{435}\u{435}, welcome",
        "html": "<p>Hi <b>\u{410}nn</b> L\u{435}e</p>" }]);
    current().scrub(&mut v, false);
    assert_eq!(v[0]["text"], "Hi Attendee, welcome");
    let html = v[0]["html"].as_str().unwrap();
    assert!(
        html.contains("Attendee") && !html.contains("nn") && !html.contains('L'),
        "{html}"
    );
    // Text that only shares letters isn't touched; "4nn L33" is out of scope.
    let mut v = json!([{ "sender_mri": PRESENTER, "text": "4nn L33 and \u{410}nna" }]);
    current().scrub(&mut v, false);
    assert_eq!(v[0]["text"], "4nn L33 and \u{410}nna");
    assert_eq!(looks("\u{410}nn L\u{435}\u{435}"), looks("Ann Lee"));
    assert_eq!(looks("Ann"), "ann");
    forget();
}

/// TASK-0903: a hidden name with its letters spaced out by one repeated
/// separator ("A.n.n L.e.e", "A n n L e e", "A-n-n") is found; mixed
/// separators, and ordinary text with single letters, are left as they are.
#[test]
fn a_name_with_its_letters_spaced_out_is_masked() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    set(mask(true, "attendee"));
    for (text, masked) in [
        ("Hi A.n.n L.e.e!", "Hi Attendee!"),
        ("Hi A.n.n. L.e.e. there", "Hi Attendee. there"),
        ("Hi A n n L e e!", "Hi Attendee!"),
        ("Hi A-n-n L-e-e", "Hi Attendee"),
        ("Hi A_n_n L_e_e", "Hi Attendee"),
    ] {
        let mut v = json!([{ "sender_mri": PRESENTER, "text": text }]);
        current().scrub(&mut v, false);
        assert_eq!(v[0]["text"], masked, "{text}");
    }
    for kept in ["Hi A.n-n L.e.e", "a b c d", "U.S.A. and A n n", "Ann. Lee"] {
        let mut v = json!([{ "sender_mri": PRESENTER, "text": kept }]);
        current().scrub(&mut v, false);
        assert_eq!(v[0]["text"], kept, "{kept}");
    }
    // In HTML too, across tags.
    let mut v = json!([{ "sender_mri": PRESENTER, "html": "<p>Hi <i>A.n.n</i> L.e.e</p>" }]);
    current().scrub(&mut v, false);
    let html = v[0]["html"].as_str().unwrap();
    assert!(
        html.contains("Attendee") && !html.contains("L.e.e"),
        "{html}"
    );
    assert!(spaced_letters("A.n.n") && !spaced_letters("A.n") && !spaced_letters("An.n.n"));
    forget();
}

/// TASK-0903, Codex: an accented letter (a letter and the mark drawn on
/// it) spaced out with the others is closed up too; an uppercase look-alike
/// is read as written ("Ν", a Greek capital, is an "N", though its lower
/// case looks like a "v"); and a name run together is found only where
/// separators were closed up within it, not in a word written that way
/// elsewhere in the message.
#[test]
fn spaced_accents_uppercase_look_alikes_and_only_closed_up_runs() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    let mut r = roster("attendee");
    r[1]["name"] = json!("R\u{e9}my Lee");
    r[2]["name"] = json!("Nick Moss");
    r[2]["unmasked_name"] = serde_json::Value::Null;
    set(mask_of(true, &r, ME, THREAD, "Attendee", "Attendee (%1)"));
    for (text, masked) in [
        ("Hi R.\u{e9}.m.y L.e.e!", "Hi Attendee!"),
        ("Hi R \u{e9} m y L e e!", "Hi Attendee!"),
        ("Hi R.e\u{301}.m.y L.e.e!", "Hi Attendee!"),
        ("Hi \u{39d}ick Moss", "Hi Attendee"),
        ("Hi Nick \u{41c}oss", "Hi Attendee"),
    ] {
        let mut v = json!([{ "sender_mri": PRESENTER, "text": text }]);
        current().scrub(&mut v, false);
        assert_eq!(v[0]["text"], masked, "{text}");
    }
    forget();
    set(mask(true, "attendee"));
    for kept in ["U.S.A. Annlee", "Annlee", "A.B.C and Annlee there"] {
        let mut v = json!([{ "sender_mri": PRESENTER, "text": kept }]);
        current().scrub(&mut v, false);
        assert_eq!(v[0]["text"], kept, "{kept}");
    }
    assert_eq!(looks_cased("\u{39d}ick"), "nick");
    assert!(looks_alike("Nick", "\u{39d}ick") && looks_alike("Ivan", "\u{406}van"));
    forget();
}

/// TASK-0903, Codex: a name with look-alikes of both kinds in it ("Νick
/// Іvan": a Greek capital nu reads as N as written, a Cyrillic capital І as
/// i in lower case) is matched letter by letter; and a look-alike elsewhere
/// in a message doesn't make the full pass mask a name inside an address
/// or a file name, as the plain pass doesn't.
#[test]
fn mixed_look_alikes_match_and_addresses_keep_their_names() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    let mut r = roster("attendee");
    r[1]["name"] = json!("Nick Ivan");
    set(mask_of(true, &r, ME, THREAD, "Attendee", "Attendee (%1)"));
    let mut v = json!([{ "sender_mri": PRESENTER, "text": "Hi \u{39d}ick \u{406}van",
        "html": "<p>Hi <b>\u{39d}ick</b> \u{406}van</p>" }]);
    current().scrub(&mut v, false);
    assert_eq!(v[0]["text"], "Hi Attendee");
    let html = v[0]["html"].as_str().unwrap();
    assert!(html.contains("Attendee") && !html.contains("ick"), "{html}");
    forget();
    let m = mask_of(
        true,
        &[json!({ "id": ANN, "name": "Ann", "identity_masked": true })],
        ME,
        THREAD,
        "Attendee",
        "Attendee (%1)",
    );
    let mut v = json!([{ "sender_mri": PRESENTER,
        "text": "See ann@contoso.com, ann_contoso_com and ann.lee in th\u{435} folder, Ann." }]);
    m.scrub(&mut v, false);
    assert_eq!(
        v[0]["text"],
        "See ann@contoso.com, ann_contoso_com and ann.lee in th\u{435} folder, Attendee."
    );
}

/// TASK-0903, Codex: a character whose two readings differ in length (a
/// Greek capital eta: "h" as written, "n" and a mark in lower case) doesn't
/// crash the masking: its other reading is looked at only when as long.
#[test]
fn readings_of_different_lengths_dont_crash() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    set(mask(true, "attendee"));
    let mut v = json!([{ "sender_mri": PRESENTER, "text": "\u{397}ello Ann Lee",
        "html": "<p>\u{397}\u{399} Ann Lee</p>" }]);
    current().scrub(&mut v, false);
    assert_eq!(v[0]["text"], "\u{397}ello Attendee");
    assert!(v[0]["html"].as_str().unwrap().contains("Attendee"));
    forget();
}

/// TASK-0903 (the coordinator, after the Η crash): the masking reads
/// untrusted text, so it runs over every Unicode scalar value (in runs of
/// 128, each run once: on its own, inside a name or inside an address, as
/// text or as HTML, in turn) and over a few thousand random mixtures from a
/// fixed seed. It never panics and gives back text. (A mask of its own, no
/// shared state: the runs are split across threads.)
#[test]
fn every_scalar_value_and_random_text_mask_without_panicking() {
    let m = mask(true, "attendee");
    let scrubbed = |m: &Mask, text: &str, html: bool| {
        let value = if html {
            format!("<p>{text}</p>")
        } else {
            text.to_string()
        };
        let key = if html { "html" } else { "text" };
        let mut v = json!([{ "sender_mri": PRESENTER, key: value }]);
        m.scrub(&mut v, false);
        assert!(v[0][key].is_string(), "{text:?}");
    };
    let all: Vec<char> = (0..=0x10_FFFFu32).filter_map(char::from_u32).collect();
    assert_eq!(all.len(), 0x11_0000 - 0x800);
    let runs: Vec<String> = all.chunks(128).map(|r| r.iter().collect()).collect();
    let threads = std::thread::available_parallelism()
        .map_or(2, |n| n.get())
        .clamp(1, 8);
    std::thread::scope(|scope| {
        for t in 0..threads {
            let (m, runs, scrubbed) = (&m, &runs, &scrubbed);
            scope.spawn(move || {
                for (i, r) in runs.iter().enumerate().skip(t).step_by(threads) {
                    let text = match i % 3 {
                        0 => r.clone(),
                        1 => format!("Hi A{r}nn Lee, Ann L{r}ee, A.n.{r}n L e e"),
                        _ => format!("ann{r}@contoso.com and ann_{r}.lee/{r}"),
                    };
                    scrubbed(m, &text, (i / 3) % 2 == 1);
                    let _ = spaced_letters(r);
                }
            });
        }
    });
    // Random mixtures: names, separators, tags, references, marks, look-
    // alikes, bidi and invisible characters, and any scalar value.
    let pieces = [
        "Ann",
        "Lee",
        "ann",
        " ",
        ".",
        "-",
        "_",
        "@",
        "/",
        "<b>",
        "</b>",
        "<p>",
        "<",
        ">",
        "&amp;",
        "&#x41;",
        "&#;",
        "&",
        "\u{301}",
        "\u{410}",
        "\u{435}",
        "\u{39d}",
        "\u{397}",
        "\u{406}",
        "\u{200b}",
        "\u{202e}",
        "\u{2066}",
        "\u{a0}",
        "ß",
        "İ",
        "ﬁ",
        "ς",
        "é",
        "e\u{301}",
        "\u{fe0f}",
        "\u{1f600}",
    ];
    let mut seed: u64 = 0x0903_5EED;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    for _ in 0..3000 {
        let n = (next() % 24) as usize + 1;
        let mut text = String::new();
        for _ in 0..n {
            let r = next();
            if r % 4 == 0 {
                if let Some(c) = char::from_u32(((r >> 8) % 0x11_0000) as u32) {
                    text.push(c);
                }
            } else {
                text.push_str(pieces[((r >> 8) % pieces.len() as u64) as usize]);
            }
        }
        scrubbed(&m, &text, false);
        scrubbed(&m, &text, true);
    }
}

/// How long the masking takes on a typical chat message (about 300
/// characters naming two hidden people, as text and as HTML) and on a
/// 200-message history: best of five, in microseconds per call. A timing
/// to compare builds with (run in release, with --ignored --nocapture);
/// it asserts nothing about the numbers.
#[test]
#[ignore]
fn masking_time_for_a_message_and_a_history() {
    let mut r = roster("attendee");
    r[2]["unmasked_name"] = serde_json::Value::Null;
    let m = mask_of(true, &r, ME, THREAD, "Attendee", "Attendee (%1)");
    let plain = "Hi Ann Lee, thanks for the notes from yesterday's review. Bob Ray mentioned that the \
        budget numbers for the third quarter still need a second look before Friday, so could you \
        both go over the figures again and send the updated sheet to the team channel when it's ready? \
        Let me know if anything is unclear.";
    let html = "<p>Hi <span class=\"mention\">Ann Lee</span>, thanks for the notes from yesterday's \
        review. <b>Bob Ray</b> mentioned that the budget numbers for the third quarter still need a \
        second look before Friday, so could you both go over the figures again and send the updated \
        sheet to the <a href=\"https://contoso.com/x\">team channel</a> when it's ready?</p>";
    let best = |v: &Value, n: u32| -> f64 {
        (0..5)
            .map(|_| {
                let start = std::time::Instant::now();
                for _ in 0..n {
                    let mut w = v.clone();
                    m.scrub(&mut w, false);
                    std::hint::black_box(&w);
                }
                start.elapsed().as_secs_f64() * 1e6 / f64::from(n)
            })
            .fold(f64::INFINITY, f64::min)
    };
    // Ordinary non-ASCII text too: accented and Cyrillic.
    let accented = "Bonjour Ann Lee, merci pour les notes de la r\u{e9}union d'hier. Bob Ray a \
        mentionn\u{e9} que les chiffres du budget du troisi\u{e8}me trimestre doivent \u{ea}tre \
        revus avant vendredi, alors pourriez-vous v\u{e9}rifier les montants et envoyer la feuille \
        mise \u{e0} jour \u{e0} l'\u{e9}quipe d\u{e8}s qu'elle sera pr\u{ea}te ?";
    let cyrillic = "\u{41f}\u{440}\u{438}\u{432}\u{435}\u{442}, Ann Lee! \u{421}\u{43f}\u{430}\u{441}\u{438}\u{431}\u{43e} \
        \u{437}\u{430} \u{437}\u{430}\u{43c}\u{435}\u{442}\u{43a}\u{438} \u{441}\u{43e} \u{432}\u{447}\u{435}\u{440}\u{430}\u{448}\u{43d}\u{435}\u{439} \
        \u{432}\u{441}\u{442}\u{440}\u{435}\u{447}\u{438}. Bob Ray \u{441}\u{43a}\u{430}\u{437}\u{430}\u{43b}, \u{447}\u{442}\u{43e} \
        \u{446}\u{438}\u{444}\u{440}\u{44b} \u{431}\u{44e}\u{434}\u{436}\u{435}\u{442}\u{430} \u{43d}\u{430} \u{442}\u{440}\u{435}\u{442}\u{438}\u{439} \
        \u{43a}\u{432}\u{430}\u{440}\u{442}\u{430}\u{43b} \u{43d}\u{443}\u{436}\u{43d}\u{43e} \u{435}\u{449}\u{451} \u{440}\u{430}\u{437} \
        \u{43f}\u{440}\u{43e}\u{432}\u{435}\u{440}\u{438}\u{442}\u{44c} \u{434}\u{43e} \u{43f}\u{44f}\u{442}\u{43d}\u{438}\u{446}\u{44b}, \
        \u{43f}\u{43e}\u{436}\u{430}\u{43b}\u{443}\u{439}\u{441}\u{442}\u{430}, \u{43f}\u{435}\u{440}\u{435}\u{43f}\u{440}\u{43e}\u{432}\u{435}\u{440}\u{44c}\u{442}\u{435} \
        \u{441}\u{443}\u{43c}\u{43c}\u{44b} \u{438} \u{43e}\u{442}\u{43f}\u{440}\u{430}\u{432}\u{44c}\u{442}\u{435} \u{442}\u{430}\u{431}\u{43b}\u{438}\u{446}\u{443} \
        \u{43a}\u{43e}\u{43c}\u{430}\u{43d}\u{434}\u{435}.";
    let as_html = |t: &str| format!("<p>{}</p>", t.replacen("Bob Ray", "<b>Bob Ray</b>", 1));
    let one = |t: &str, html: bool| {
        if html {
            json!([{ "sender_mri": PRESENTER, "html": as_html(t), "text": t }])
        } else {
            json!([{ "sender_mri": PRESENTER, "text": t }])
        }
    };
    println!(
        "MASKTIME2 accented_us={:.1} accented_html_us={:.1} cyrillic_us={:.1} cyrillic_html_us={:.1}",
        best(&one(accented, false), 2000),
        best(&one(accented, true), 2000),
        best(&one(cyrillic, false), 2000),
        best(&one(cyrillic, true), 2000)
    );
    let one_plain = json!([{ "sender_mri": PRESENTER, "text": plain }]);
    let one_html = json!([{ "sender_mri": PRESENTER, "html": html, "text": plain }]);
    let history: Vec<Value> = (0..200)
        .map(|i| {
            if i % 2 == 0 {
                json!({ "sender_mri": PRESENTER, "text": plain })
            } else {
                json!({ "sender_mri": PRESENTER, "html": html, "text": plain })
            }
        })
        .collect();
    let history = Value::Array(history);
    println!(
        "MASKTIME plain_us={:.1} html_us={:.1} history_us={:.0}",
        best(&one_plain, 2000),
        best(&one_html, 2000),
        best(&history, 20)
    );
}

/// TASK-0903 (the coordinator): text all in ASCII takes the one-folding
/// path, and masks as the full pass does. A hidden "Zoë Lee" written "Zoe
/// Lee" is masked either way (TASK-0928), a "Zoey Lee" kept; a hidden "Νick
/// Moss" (a Greek capital in the name itself) written "Nick Moss" is masked
/// either way.
#[test]
fn the_ascii_path_masks_as_the_full_pass_does() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    let mut r = roster("attendee");
    r[1]["name"] = json!("Zo\u{eb} Lee");
    r[2]["name"] = json!("\u{39d}ick Moss");
    r[2]["unmasked_name"] = serde_json::Value::Null;
    set(mask_of(true, &r, ME, THREAD, "Attendee", "Attendee (%1)"));
    let masked = |text: &str, html: bool| -> String {
        let key = if html { "html" } else { "text" };
        let value = if html {
            format!("<p>{text}</p>")
        } else {
            text.to_string()
        };
        let mut v = json!([{ "sender_mri": PRESENTER, key: value }]);
        current().scrub(&mut v, false);
        v[0][key].as_str().unwrap_or_default().to_string()
    };
    for html in [false, true] {
        // ASCII only (the one folding), and with a non-ASCII letter
        // elsewhere (both foldings): the same outcome.
        for (ascii, full) in [
            ("Hi Zoe Lee", "Hi Zoe Lee \u{e9}"),
            ("Hi Zoey Lee", "Hi Zoey Lee \u{e9}"),
            ("Hi Nick Moss", "Hi Nick Moss \u{e9}"),
        ] {
            let a = masked(ascii, html);
            let f = masked(full, html);
            assert_eq!(
                a.contains("Attendee"),
                f.contains("Attendee"),
                "{ascii}: {a} / {f}"
            );
        }
        assert!(masked("Hi Zoe Lee", html).contains("Attendee"));
        assert!(!masked("Hi Zoey Lee", html).contains("Attendee"));
        assert!(masked("Hi Zo\u{eb} Lee", html).contains("Attendee"));
        assert!(masked("Hi Nick Moss", html).contains("Attendee"));
    }
    forget();
}

/// Someone only the meeting's participant list names (getAllParticipants,
/// read as OutgoingCall::participants_from reads it): the list doesn't say
/// whether their identity is hidden, so an attendee's kept masking hides
/// them by default and doesn't take their name as one the roster shows,
/// until a roster update names them; someone the roster masks stays masked
/// when the list names them too (Codex, TASK-0901). The joined call's
/// masking reads the same roster form (remask_call_views).
#[test]
fn a_person_only_the_participant_list_names_stays_hidden_until_the_roster_says() {
    use crate::backend::calling::{PrejoinMaskStep, PrejoinMasking};
    use teams_cli::calling::outgoing::OutgoingCall;
    const LISTED: &str = "8:orgid:00000000-0000-0000-0000-0000000000e5";
    let kept_of = |m: &PrejoinMasking| {
        let Some(PrejoinMaskStep::Keep(_, _, people, _)) = m.step(ME) else {
            panic!("an attendee in a meeting that hides names: masked");
        };
        let list = people.as_array().cloned().unwrap_or_default();
        mask_of(true, &list, ME, THREAD, "Attendee", "Attendee (%1)")
    };
    let mut m = PrejoinMasking::new(THREAD, "0", Some(true), Vec::new());
    let (v, j) = prejoin_roster(&[(ME, "attendee", false, ""), (ANN, "attendee", true, "")]);
    assert!(m.note(&v, &j, ME));
    m.asked();
    // The list as the service answers it: ids and display names only.
    let answer = json!({ "participants": [
        { "id": ME, "displayName": "Me Self" },
        { "id": ANN, "displayName": "Ann Lee" },
        { "id": LISTED, "displayName": "Lee Listed" },
    ] });
    let list = OutgoingCall::participants_from(&answer);
    assert!(list.iter().all(|p| p.listed_only && !p.identity_masked));
    assert!(m.answered(list, ME));
    let kept = kept_of(&m);
    assert_eq!(kept.hide(LISTED), Some(hidden()), "listed only: not said");
    assert!(
        kept.identity_hidden(ANN),
        "the roster masks Ann: still masked"
    );
    assert!(
        !kept.named.contains(&fold("Lee Listed")),
        "{:?}",
        kept.named
    );
    // A roster update that names them as shown shows them.
    let (v, j) = prejoin_roster(&[(LISTED, "presenter", false, "")]);
    assert!(m.note(&v, &j, ME));
    assert_eq!(kept_of(&m).hide(LISTED), None, "the roster says: shown");
}

/// A presenter before joining (TASK-0901, Codex): the meeting's kept
/// masking stops masking its chat, but is held; someone it hid who left
/// meanwhile stays hidden once a demotion masks the chat again, before
/// joining or in the call. A meeting that stops hiding names drops what is
/// held too.
#[test]
fn a_mask_lifted_for_a_presenter_comes_back_with_the_people_who_left() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    let mut with_gil = roster("attendee");
    with_gil.push(
        json!({ "id": GONE, "name": "Gil Gone", "role": "attendee", "identity_masked": true }),
    );
    let attendee =
        |people: &[Value]| mask_of(true, people, ME, THREAD, "Attendee", "Attendee (%1)");
    let text = || {
        let msg = json!([{ "sender_mri": PRESENTER, "chat_id": THREAD, "text": "Hi Gil Gone" }])
            .to_string();
        serde_json::from_str::<Value>(&scrub_chat_json(THREAD, &msg)).unwrap()[0]["text"].clone()
    };
    assert!(keep_prejoin(attendee(&with_gil)));
    assert_eq!(text(), "Hi Attendee");
    // Made a presenter: the chat shows names.
    assert!(lift_prejoin(THREAD, "0", 1));
    assert!(for_chat(THREAD).is_none());
    assert_eq!(text(), "Hi Gil Gone");
    // Gil left; made an attendee again: what was held comes back with him.
    assert!(keep_prejoin(attendee(&roster("attendee"))));
    let kept = for_chat(THREAD).expect("masked again");
    assert!(kept.identity_hidden(GONE));
    assert_eq!(text(), "Hi Attendee");
    // The same through the joined call's masking.
    assert!(lift_prejoin(THREAD, "0", 1));
    let mut call = attendee(&roster("attendee"));
    call.post = "0".into();
    assert!(set(call));
    assert!(current().identity_hidden(GONE), "the call starts from it");
    forget();
    // A meeting that stops hiding names lets go of what's held too.
    assert!(keep_prejoin(attendee(&with_gil)));
    assert!(lift_prejoin(THREAD, "0", 1));
    assert!(!unkeep(THREAD, None));
    assert!(state().lifted.is_empty());
    forget();
}

/// Codex: a mask a presenter's pre-join lifted outlasts a restart. The
/// app's own writes put it in the kept file marked as lifted; read back in
/// a fresh state, it still doesn't mask the chat while you present, and a
/// demotion afterwards starts from it, so someone it hid who left before
/// the restart stays hidden. A meeting that says it hides no names takes
/// it out of the file too. Made-up names.
#[test]
fn a_mask_lifted_for_a_presenter_outlasts_a_restart() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    let mut with_gil = roster("attendee");
    with_gil.push(
        json!({ "id": GONE, "name": "Gil Gone", "role": "attendee", "identity_masked": true }),
    );
    let attendee =
        |people: &[Value]| mask_of(true, people, ME, THREAD, "Attendee", "Attendee (%1)");
    let text = || {
        let msg = json!([{ "sender_mri": PRESENTER, "chat_id": THREAD, "text": "Hi Gil Gone" }])
            .to_string();
        serde_json::from_str::<Value>(&scrub_chat_json(THREAD, &msg)).unwrap()[0]["text"]
            .as_str()
            .unwrap_or_default()
            .to_string()
    };
    let dir = std::env::temp_dir().join(format!("ost-mask-lifted-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("meeting-masks.json");
    let marked = || {
        flush_kept(None);
        load_kept_known(&path, "a")
            .0
            .keys()
            .filter(|k| k.starts_with(LIFTED_MARK))
            .count()
    };
    // (Back to no file however the test ends.)
    struct NoFile;
    impl Drop for NoFile {
        fn drop(&mut self) {
            *TEST_KEPT_PATH.lock().unwrap_or_else(|e| e.into_inner()) = None;
        }
    }
    let _no_file = NoFile;
    *TEST_KEPT_PATH.lock().unwrap_or_else(|e| e.into_inner()) = Some(path.clone());
    own(&mut state(), "a".into(), Some(&path));
    assert!(keep_prejoin(attendee(&with_gil)));
    assert!(lift_prejoin(THREAD, "0", 1));
    assert_eq!(marked(), 1, "lifted: in the file, marked");
    // OST starts again.
    forget();
    own(&mut state(), "a".into(), Some(&path));
    let held = state().lifted.len();
    assert_eq!(held, 1, "restart: still held");
    assert_eq!(
        text(),
        "Hi Gil Gone",
        "restart: not applied while you present"
    );
    // Gil left before the restart; made an attendee again.
    assert!(keep_prejoin(attendee(&roster("attendee"))));
    assert_eq!(
        text(),
        "Hi Attendee",
        "demoted after a restart: Gil stays hidden"
    );
    // Lifted again, then the meeting hides no names: out of the file too.
    assert!(lift_prejoin(THREAD, "0", 1));
    assert_eq!(marked(), 1);
    assert!(!unkeep(THREAD, None), "nothing kept stopped masking");
    assert_eq!(marked(), 0, "no names hidden: the mark goes from the file");
    let _ = std::fs::remove_dir_all(&dir);
    forget();
}

/// A channel meeting's masking a presenter's pre-join lifted, joined as an
/// attendee before its post is known (TASK-0901): once the post is, the
/// call's masking starts from what was held, so someone it hid who left
/// meanwhile stays hidden.
#[test]
fn a_lifted_channel_meetings_mask_comes_back_when_its_post_is_known() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    let mut with_gil = roster("attendee");
    with_gil.push(
        json!({ "id": GONE, "name": "Gil Gone", "role": "attendee", "identity_masked": true }),
    );
    let of = |people: &[Value], post: &str| {
        let mut m = mask_of(true, people, ME, CHANNEL, "Attendee", "Attendee (%1)");
        m.post = post.into();
        m
    };
    assert!(keep_prejoin(of(&with_gil, POST_A)));
    assert!(lift_prejoin(CHANNEL, POST_A, 1));
    // Joined as an attendee, Gil gone, the post not known yet.
    assert!(set(of(&roster("attendee"), "")));
    note_call_post(Some((CHANNEL, POST_A)));
    let call = current();
    assert_eq!(call.post, POST_A);
    assert!(call.identity_hidden(GONE), "held under the post");
    assert!(state().lifted.is_empty());
    note_call_post(None);
    forget();
}

/// The other order (TASK-0901): the channel meeting's post known first,
/// then a presenter's pre-join lifts its masking, then the join as an
/// attendee: the call's masking starts from what was held, so someone it
/// hid who left meanwhile stays hidden.
#[test]
fn a_lifted_mask_comes_back_when_the_post_was_known_before_the_join() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    let mut with_gil = roster("attendee");
    with_gil.push(
        json!({ "id": GONE, "name": "Gil Gone", "role": "attendee", "identity_masked": true }),
    );
    let of = |people: &[Value]| {
        let mut m = mask_of(true, people, ME, CHANNEL, "Attendee", "Attendee (%1)");
        m.post = POST_A.into();
        m
    };
    assert!(keep_prejoin(of(&with_gil)));
    assert!(lift_prejoin(CHANNEL, POST_A, 1));
    assert!(for_chat(CHANNEL).is_none_or(|m| !m.identity_hidden(GONE)));
    // Joined as an attendee, Gil gone, the post known from the start.
    assert!(set(of(&roster("attendee"))));
    let call = current();
    assert_eq!(call.post, POST_A);
    assert!(call.identity_hidden(GONE), "held, the post known first");
    assert!(state().lifted.is_empty());
    forget();
}

/// An older pre-join's Keep after a newer one's (TASK-0901, Codex): it
/// only adds hiding, so someone the newer roster hides stays hidden and
/// their name stays out of the text; in the other order the newer roster
/// is the meeting's people, as before.
#[test]
fn an_older_keep_after_a_newer_one_only_adds_hiding() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    let of = |people: &[Value]| {
        let mut m = mask_of(true, people, ME, CHANNEL, "Attendee", "Attendee (%1)");
        m.post = POST_A.into();
        m
    };
    // Older: Pat presents, shown. Newer: Pat made an attendee, hidden.
    let older = of(&roster("attendee"));
    let mut people = roster("attendee");
    people[3] = json!({ "id": PRESENTER, "name": "Pat Presenter", "role": "attendee", "identity_masked": true });
    let newer = of(&people);
    let hides_pat = || {
        let kept = state()
            .kept
            .get(&meeting_key(CHANNEL, POST_A))
            .cloned()
            .unwrap();
        kept.identity_hidden(PRESENTER) && kept.hidden_names.contains(&"Pat Presenter".to_string())
    };
    // The newer first, then the older.
    assert!(prejoin_step_counts(CHANNEL, POST_A, 2, false));
    assert!(keep_prejoin(newer.clone()));
    assert!(!prejoin_step_counts(CHANNEL, POST_A, 1, false), "older");
    keep_prejoin_stale(older.clone());
    assert!(hides_pat(), "the older roster doesn't show Pat again");
    forget();
    // The older first, then the newer: the newer is the meeting's people.
    assert!(prejoin_step_counts(CHANNEL, POST_A, 1, false));
    assert!(keep_prejoin(older));
    assert!(prejoin_step_counts(CHANNEL, POST_A, 2, false));
    assert!(keep_prejoin(newer));
    assert!(hides_pat());
    forget();
    // The caller takes an older request's Keep as one.
    let calling = include_str!("backend_calling.rs");
    let keep = body(calling, "pub(crate) fn keep_prejoin_mask(");
    assert!(keep.contains("identity_mask::keep_prejoin_stale(mask)"));
    assert!(keep.contains(
        "let current = identity_mask::prejoin_step_counts(thread, post, request, false);"
    ));
}

/// Someone only the participant list names (TASK-0901, Codex): their name
/// is out of the text an attendee sees, a shown person's message naming
/// them included, until a roster update shows them; then it is theirs to
/// show. A shown person of the same name doesn't bring it back into the
/// text (the text can't tell the two apart), as for a hidden person's name.
/// A presenter's view shows it.
#[test]
fn a_shown_persons_message_naming_a_listed_only_person_is_masked_until_the_roster_shows_them() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    const LISTED: &str = "8:orgid:00000000-0000-0000-0000-0000000000e5";
    const NAMESAKE: &str = "8:orgid:00000000-0000-0000-0000-0000000000e6";
    let attendee =
        |people: &[Value]| mask_of(true, people, ME, THREAD, "Attendee", "Attendee (%1)");
    let text = || {
        let msg = json!([{ "sender_mri": PRESENTER, "chat_id": THREAD, "text": "Hi Lee Listed" }])
            .to_string();
        serde_json::from_str::<Value>(&scrub_chat_json(THREAD, &msg)).unwrap()[0]["text"].clone()
    };
    let mut listed = roster("attendee");
    listed.push(json!({ "id": LISTED, "name": "Lee Listed", "role": "attendee", "identity_masked": false, "listed_only": true }));
    assert!(keep_prejoin(attendee(&listed)));
    assert_eq!(text(), "Hi Attendee", "before joining: only listed");
    // Joined, the roster still not naming them: their name stays out.
    let mut gone = roster("attendee");
    assert!(set(attendee(&gone)));
    assert_eq!(text(), "Hi Attendee", "in the call, no roster entry yet");
    // A roster update that shows them: theirs to show.
    gone.push(json!({ "id": LISTED, "name": "Lee Listed", "role": "attendee" }));
    assert!(set(attendee(&gone)));
    assert_eq!(text(), "Hi Lee Listed", "the roster shows them");
    assert!(
        current().listed_names.is_empty(),
        "{:?}",
        current().listed_names
    );
    forget();
    // Listed only, and someone the roster shows has the same name.
    let mut namesake = listed.clone();
    namesake.push(json!({ "id": NAMESAKE, "name": "Lee Listed", "role": "attendee" }));
    assert!(keep_prejoin(attendee(&namesake)));
    assert_eq!(
        text(),
        "Hi Attendee",
        "a shown person's name too: as for a hidden name"
    );
    // A presenter's view shows those only a list names.
    forget();
    let mut as_presenter = listed;
    as_presenter[0]["role"] = json!("presenter");
    assert!(set(attendee(&as_presenter)));
    assert_eq!(text(), "Hi Lee Listed", "a presenter's view");
    forget();
}

/// Made a presenter before joining, then an attendee again with the same
/// people (TASK-0901, Codex): the chat showed names meanwhile, so masking it
/// again hides what was shown, and what QML copied while it showed them
/// goes (TIGHTENED), though nothing differs from what was held.
#[test]
fn masking_a_lifted_meeting_again_with_the_same_people_tightens() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    let attendee =
        |people: &[Value]| mask_of(true, people, ME, THREAD, "Attendee", "Attendee (%1)");
    assert!(keep_prejoin(attendee(&roster("attendee"))));
    assert!(lift_prejoin(THREAD, "0", 1));
    assert!(for_chat(THREAD).is_none(), "names shown");
    let _ = take_tightened();
    assert!(keep_prejoin(attendee(&roster("attendee"))));
    assert!(for_chat(THREAD).is_some_and(|m| m.identity_hidden(ANN)));
    assert!(take_tightened(), "masked again: the shown names go");
    // Kept again with nothing new: nothing tightens.
    assert!(!keep_prejoin(attendee(&roster("attendee"))));
    assert!(!take_tightened());
    forget();
}

/// What a call's data channel and media say of people reaches the window
/// only through the meeting's masking (TASK-0943: data_channel_logic.rs
/// hands the rows on with the names they came with): the transcript,
/// captions and real-time text name a hidden person "Attendee", in the
/// words others say too, and the speaker, signer and language events carry
/// ids, never a name.
#[test]
fn data_channel_events_name_no_hidden_person() {
    use crate::backend::data_channel_logic as events;
    use teams_cli::calling::{roster as people, rtt, transcript};
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    set(mask(true, "attendee"));
    let hides = |view: &str, json: &str| {
        let shown = scrub_call_json(json, false);
        assert!(!shown.contains("Ann Lee"), "{view}: {shown}");
        assert!(!shown.contains(ANN), "{view}: {shown}");
        assert!(shown.contains("Attendee"), "{view}: {shown}");
    };
    let said = |id: &str, who: &str, name: &str, text: &str| json!({ "id": id, "userId": who, "displayName": name, "text": text, "isFinal": true });
    let heard = events::Heard::read(
        &json!({ "callAgentPath": "ost/transcript/", "body": {
            "recognitionResults": [
                said("r1", ANN, "Ann Lee", "hello"),
                said("r2", PRESENTER, "Pat Presenter", "thanks Ann Lee"),
            ],
            "events": [{ "id": "e1", "type": "TranscriptStarted", "userId": ANN,
                "displayName": "Ann Lee" }],
        } })
        .to_string(),
    );
    assert_eq!((heard.rows.len(), heard.captions.len()), (3, 2));
    let (mut pane, mut captions) = (Vec::new(), Vec::new());
    transcript::merge_live(&mut pane, heard.rows, 0);
    transcript::merge_captions(&mut captions, heard.captions, 0);
    hides("transcript", &serde_json::to_string(&pane).unwrap());
    hides("captions", &serde_json::to_string(&captions).unwrap());

    // Real-time text is named from the roster by its data stream.
    let stream = |label: &str, kind: &str, id: i64| json!({ "direction": "sendrecv", "label": label, "sourceId": id, "type": kind });
    let roster = people::roster_delta(
        &json!({ "callAgentPath": "conversation/rosterUpdate/", "body": { "participants": {
            ANN: { "details": { "displayName": "Ann Lee" }, "endpoints": { "e": { "call": {
                "mediaStreams": [stream("main-audio", "audio", 201), stream("data", "data", 213)],
            } } } },
        } } })
        .to_string(),
    )
    .unwrap();
    let typed = json!({ "callAgentPath": "ost/rtt/", "body": { "sourceId": 213, "s": "hi" } });
    let (source, text) = events::real_time_text(&typed.to_string()).unwrap();
    assert_eq!(events::sender_of(&roster, source).as_deref(), Some(ANN));
    let mut lines = rtt::Lines::default();
    let mut typing = Vec::new();
    for u in lines.receive(source, ANN, &roster[0].name, &text, 0) {
        rtt::show(&u, &mut typing, &mut captions, 0);
    }
    assert_eq!(typing[0].name, "Ann Lee", "raw until the setter");
    let shown = scrub_call_json(&serde_json::to_string(&typing).unwrap(), false);
    let shown: Value = serde_json::from_str(&shown).unwrap();
    assert_eq!(shown[0]["name"], "Attendee");
    assert_eq!(shown[0]["userId"], token(ANN));

    // The window finds speakers and signers by id in the masked roster.
    let (speaker, speakers) = events::dominant_speakers(&roster, &[201]);
    let speaking = events::speaking_now(&roster, &[201], "").unwrap();
    assert_eq!(speaker, ANN);
    for ids in [speakers, speaking] {
        assert_eq!(ids, format!("[\"{ANN}\"]"));
    }

    // The rows' only way on: the methods whose setters mask.
    let event = body(include_str!("backend.rs"), "async fn on_call_event(");
    for way in [
        "this.as_mut().show_captions(captions);",
        "this.show_live_transcript(rows, peer);",
        "this.as_mut().receive_rtt(source, text, own)",
    ] {
        assert_eq!(event.matches(way).count(), 1, "{way}");
    }
    let calling = include_str!("backend_calling.rs");
    for setter in [
        "pub(crate) fn set_call_transcript_json(",
        "pub(crate) fn set_call_captions_json(",
    ] {
        assert!(
            body(calling, setter).contains("identity_mask::scrub_call_json(&v.to_string(), false)"),
            "{setter}"
        );
    }
    forget();
}

/// Text with a "<" and a ">" that is drawn as plain text (a caption, a
/// chat list's row) loses a hidden name between them too, and so does a
/// tag's attribute; an attribute that is an address (a link) stays.
#[test]
fn a_hidden_name_between_angle_brackets_goes() {
    let m = mask(true, "attendee");
    let mut v = json!([
        { "userId": PRESENTER, "name": "Pat Presenter", "text": "x <Ann Lee> hi" },
        { "userId": PRESENTER, "name": "Pat Presenter", "text": "a > b <Ann Lee" },
        { "id": "19:x@thread.v2", "preview": "see <Ann Lee>" },
        { "sender": "Pat Presenter", "sender_mri": PRESENTER, "html": "<p title=\"Ann Lee\">hi</p>" },
    ]);
    m.scrub(&mut v, false);
    assert_eq!(v[0]["text"], "x <Attendee> hi");
    assert_eq!(v[1]["text"], "a > b <Attendee");
    assert_eq!(v[2]["preview"], "see <Attendee>");
    assert_eq!(v[3]["html"], "<p title=\"Attendee\">hi</p>");
    let m = mask_of(
        true,
        &[json!({ "id": ANN, "name": "Ann", "identity_masked": true })],
        ME,
        THREAD,
        "Attendee",
        "Attendee (%1)",
    );
    let mut v = json!({ "html": "<p><a href=\"https://example.com/?who=Ann\">x</a> <span title='Ann'>y</span></p>" });
    m.scrub(&mut v, false);
    assert_eq!(
        v["html"],
        "<p><a href=\"https://example.com/?who=Ann\">x</a> <span title='Attendee'>y</span></p>"
    );
    // A real tag keeps its element name and its attribute names, as the
    // sanitizer writes them, whoever is called so; the same word typed
    // with its capital in plain text goes.
    let m = mask_of(
        true,
        &[
            json!({ "id": ANN, "name": "Li", "identity_masked": true }),
            json!({ "id": BOB, "name": "Color", "identity_masked": true }),
        ],
        ME,
        THREAD,
        "Attendee",
        "Attendee (%1)",
    );
    let mut v = json!([
        { "sender": "Pat", "sender_mri": PRESENTER, "html": "<ul><li>a</li></ul>" },
        { "sender": "Pat", "sender_mri": PRESENTER, "html": "<p><font color=\"red\" title=\"Color\">x</font></p>" },
        { "userId": PRESENTER, "name": "Pat", "text": "x <Li> hi" },
    ]);
    m.scrub(&mut v, false);
    assert_eq!(v[0]["html"], "<ul><li>a</li></ul>");
    assert_eq!(
        v[1]["html"],
        "<p><font color=\"red\" title=\"Attendee\">x</font></p>"
    );
    assert_eq!(v[2]["text"], "x <Attendee> hi");
}

/// An address is known by its scheme in any case, as a link is opened in
/// any (html_safe::link_ok): it stays as written, as a whole value and in a
/// tag. Text that only looks like one loses the name.
#[test]
fn an_address_is_known_by_its_scheme_in_any_case() {
    let m = mask_of(
        true,
        &[json!({ "id": ANN, "name": "Ann", "identity_masked": true })],
        ME,
        THREAD,
        "Attendee",
        "Attendee (%1)",
    );
    let seen = |value: &str| {
        let mut v = json!([
            { "sender": "Pat", "sender_mri": PRESENTER, "text": value },
            { "sender": "Pat", "sender_mri": PRESENTER,
              "html": format!("<p><a href=\"{value}\">Ann</a></p>") },
        ]);
        m.scrub(&mut v, false);
        let html = v[1]["html"].as_str().unwrap();
        let href = html
            .strip_prefix("<p><a href=\"")
            .and_then(|h| h.strip_suffix("\">Attendee</a></p>"))
            .unwrap_or_else(|| panic!("{value}: {html}"));
        (v[0]["text"].as_str().unwrap().to_string(), href.to_string())
    };
    let links = [
        "https://example.test/?who=Ann",
        "HTTPS://example.test/?who=Ann",
        "HtTp://example.test/?who=Ann",
        "Mailto:pat@example.test?subject=Ann",
        "MAILTO:pat@example.test?subject=Ann",
    ];
    for link in links {
        assert!(teams_cli::html_safe::link_ok(link), "{link}");
    }
    let others = [
        "File:///tmp/who=Ann",
        "MSTeams:/l/chat/0/0?topicName=Ann",
        "msteams:?who=Ann",
        "DATA:text/plain,Ann",
        "/l/chat?at=1:2&who=Ann",
    ];
    for address in links.into_iter().chain(others) {
        let kept = (address.to_string(), address.to_string());
        assert_eq!(seen(address), kept, "{address}");
    }
    for text in [
        "Https:Ann",
        "http:Ann",
        "File:Ann",
        "Data:Ann",
        "data:Ann,Ann",
        "Msteams:Ann",
        "Mailto-Ann",
        "Note:Ann",
        "xhttps://example.test/?who=Ann",
    ] {
        let without = text.replace("Ann", "Attendee");
        assert_eq!(seen(text), (without.clone(), without), "{text}");
    }
}

/// A hidden name written right beside text in a script with no spaces
/// between its words (Chinese, Japanese) goes, in plain text and across
/// markup, and so does a name written in such a script.
#[test]
fn a_hidden_name_beside_text_with_no_spaces_goes() {
    let m = mask(true, "attendee");
    let mut v = json!([
        { "userId": PRESENTER, "name": "Pat Presenter", "text": "说Ann Lee来了" },
        { "userId": PRESENTER, "name": "Pat Presenter", "text": "Ann Leeさん" },
        { "sender": "Pat Presenter", "sender_mri": PRESENTER, "html": "<p>说<b>Ann</b> <b>Lee</b>来了</p>" },
    ]);
    m.scrub(&mut v, false);
    assert_eq!(v[0]["text"], "说Attendee来了");
    assert_eq!(v[1]["text"], "Attendeeさん");
    let html = v[2]["html"].as_str().unwrap();
    assert!(
        html.contains("Attendee") && !html.contains("Ann") && !html.contains("Lee"),
        "{html}"
    );
    let m = mask_of(
        true,
        &[json!({ "id": ANN, "name": "王伟", "identity_masked": true })],
        ME,
        THREAD,
        "Attendee",
        "Attendee (%1)",
    );
    let mut v = json!({ "text": "王伟来了" });
    m.scrub(&mut v, false);
    assert_eq!(v["text"], "Attendee来了");
    // A name of one such letter is a word's part beside another of them:
    // it goes only on its own.
    let m = mask_of(
        true,
        &[json!({ "id": ANN, "name": "明", "identity_masked": true })],
        ME,
        THREAD,
        "Attendee",
        "Attendee (%1)",
    );
    let mut v = json!([
        { "userId": PRESENTER, "name": "Pat", "text": "明天见" },
        { "sender": "Pat", "sender_mri": PRESENTER, "html": "<p>明天见</p>" },
        { "userId": PRESENTER, "name": "Pat", "text": "明, hi" },
    ]);
    m.scrub(&mut v, false);
    assert_eq!(v[0]["text"], "明天见");
    assert_eq!(v[1]["html"], "<p>明天见</p>");
    assert_eq!(v[2]["text"], "Attendee, hi");
}

/// A NUL (or another control character, drawn as nothing) beside or
/// inside a hidden name doesn't keep it: not as the marker a longer shown
/// name's search used, nor as a split.
#[test]
fn a_hidden_name_with_a_control_character_goes() {
    let m = mask(true, "attendee");
    let mut v = json!([
        { "userId": PRESENTER, "name": "Pat Presenter", "text": "\u{0}Ann Lee hi" },
        { "userId": PRESENTER, "name": "Pat Presenter", "text": "Ann L\u{0}ee hi" },
        { "userId": PRESENTER, "name": "Pat Presenter", "text": "Ann\u{1} Lee hi" },
    ]);
    m.scrub(&mut v, false);
    assert_eq!(v[0]["text"], "\u{0}Attendee hi");
    assert_eq!(v[1]["text"], "Attendee hi");
    assert_eq!(v[2]["text"], "Attendee hi");
    // (A longer shown name is still found where it is, not where a NUL in
    // the text stands.)
    assert_eq!(
        word_spans("\u{0}Pat Presenter and Ann Lee", "Pat Presenter"),
        [(1, 14)]
    );
    let mut v = json!({ "text": "\u{0}Pat Presenter and Ann Lee" });
    m.scrub(&mut v, false);
    assert_eq!(v["text"], "\u{0}Pat Presenter and Attendee");
}

/// A recap's speaker with no object id is a bare name: shown only when the
/// roster shows it, whether or not OST ever learned it.
#[test]
fn a_recap_speaker_with_no_id_is_a_bare_name() {
    let _one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    set(mask(true, "attendee"));
    let list = json!({ "days": [{ "day": "2026-12-16", "meetings": [
        { "threadId": THREAD, "subject": "Sync",
          "speakers": [ { "displayName": "Dee Unknown", "objectId": "", "tenantId": "" },
                        { "displayName": "Pat Presenter", "objectId": "", "tenantId": "" } ] }
    ] }] });
    let out: Value = serde_json::from_str(&recap_meetings(&list.to_string())).unwrap();
    let m = &out["days"][0]["meetings"][0];
    assert_eq!(m["speakers"][0]["displayName"], "Attendee");
    assert_eq!(m["speakers"][1]["displayName"], "Pat Presenter");
    let row = json!({ "speakers": [ { "displayName": "Dee Unknown", "objectId": "" } ] });
    let out: Value = serde_json::from_str(&recap_bare_names(THREAD, &row.to_string())).unwrap();
    assert_eq!(out["speakers"][0]["displayName"], "Attendee");
    forget();
}

/// A hidden name written with a run of white space inside it leaves no
/// blank behind its label.
#[test]
fn a_hidden_name_with_two_spaces_leaves_no_blank() {
    let m = mask(true, "attendee");
    let mut v = json!([
        { "userId": PRESENTER, "name": "Pat Presenter", "text": "hello Ann  Lee, welcome" },
        { "sender": "Pat Presenter", "sender_mri": PRESENTER, "html": "<p>hello Ann  Lee, welcome</p>" },
    ]);
    m.scrub(&mut v, false);
    assert_eq!(v[0]["text"], "hello Attendee, welcome");
    assert_eq!(v[1]["html"], "<p>hello Attendee, welcome</p>");
}

/// A hidden name with a space in it can't be part of an address: in a file
/// name it goes ("_", "@", "/", "\\" and "." are its edges), also written
/// with a no-break space; an address in a link, or written with "%20",
/// stays, and a one-word name in an address stays as before.
#[test]
fn a_hidden_name_with_a_space_goes_from_a_file_name() {
    let m = mask(true, "attendee");
    let mut v = json!([
        { "userId": PRESENTER, "name": "Pat Presenter", "text": "see Ann Lee.pdf" },
        { "userId": PRESENTER, "name": "Pat Presenter", "text": "notes_Ann Lee_old and /Ann Lee/ and Ann Lee@home" },
        { "userId": PRESENTER, "name": "Pat Presenter", "text": "see Ann\u{a0}Lee.pdf" },
        { "userId": PRESENTER, "name": "Pat Presenter", "text": "see https://contoso.sharepoint.com/sites/x/Ann%20Lee.pdf" },
        { "sender": "Pat Presenter", "sender_mri": PRESENTER,
          "html": "<p><a href=\"https://contoso.sharepoint.com/sites/x/Ann%20Lee.pdf\">Ann Lee.pdf</a></p>" },
    ]);
    m.scrub(&mut v, false);
    assert_eq!(v[0]["text"], "see Attendee.pdf");
    assert_eq!(
        v[1]["text"],
        "notes_Attendee_old and /Attendee/ and Attendee@home"
    );
    assert_eq!(v[2]["text"], "see Attendee.pdf");
    assert_eq!(
        v[3]["text"],
        "see https://contoso.sharepoint.com/sites/x/Ann%20Lee.pdf"
    );
    assert_eq!(
        v[4]["html"],
        "<p><a href=\"https://contoso.sharepoint.com/sites/x/Ann%20Lee.pdf\">Attendee.pdf</a></p>"
    );
    // Twice in one unbroken file name: both go. An address without a
    // scheme ("www.") is read as text, on purpose: the name in it goes.
    let mut v = json!([
        { "userId": PRESENTER, "name": "Pat Presenter", "text": "Ann Lee_Ann Lee.pdf" },
        { "userId": PRESENTER, "name": "Pat Presenter", "text": "www.contoso.com/Ann Lee.pdf" },
    ]);
    m.scrub(&mut v, false);
    assert_eq!(v[0]["text"], "Attendee_Attendee.pdf");
    assert_eq!(v[1]["text"], "www.contoso.com/Attendee.pdf");
    // A one-word name stays in an address as before.
    let m = mask_of(
        true,
        &[json!({ "id": ANN, "name": "Ann", "identity_masked": true })],
        ME,
        THREAD,
        "Attendee",
        "Attendee (%1)",
    );
    let mut v = json!({ "text": "ann.lee, ann@contoso.com, ann_contoso_com" });
    m.scrub(&mut v, false);
    assert_eq!(v["text"], "ann.lee, ann@contoso.com, ann_contoso_com");
}
