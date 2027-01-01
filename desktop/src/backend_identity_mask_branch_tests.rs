// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! What the meeting's masking (backend_identity_mask.rs) hides, keeps and
//! forgets, branch by branch (TASK-0657.11). Every name here is made up.

use super::tests::SHARED;
use super::*;
use serde_json::json;

const ME: &str = "8:orgid:00000000-0000-0000-0000-0000000000e1";
const IDA: &str = "8:orgid:00000000-0000-0000-0000-0000000000e2";
const RENE: &str = "8:orgid:00000000-0000-0000-0000-0000000000e3";
const HAL: &str = "8:orgid:00000000-0000-0000-0000-0000000000e4";
const LEFT: &str = "8:orgid:00000000-0000-0000-0000-0000000000e5";
const MEETING: &str = "19:meeting_branches@thread.v2";
const SECOND: &str = "19:meeting_second@thread.v2";
const ROOM: &str = "19:branches@thread.tacv2";
const POST: &str = "1734000000001";
const NEXT_POST: &str = "1734000000002";

/// Someone the roster shows as they are.
fn shown(id: &str, name: &str) -> Value {
    json!({ "id": id, "name": name, "role": "presenter" })
}

/// Someone whose identity the roster hides, their name beside it.
fn hidden(id: &str, name: &str) -> Value {
    json!({ "id": id, "name": name, "role": "attendee", "identity_masked": true })
}

/// Someone hidden whose real name the roster gives you.
fn given(id: &str, real: &str) -> Value {
    json!({ "id": id, "name": "Attendee", "role": "attendee", "identity_masked": true,
            "unmasked_name": real })
}

/// The masking of a meeting in `thread` that hides names, you in `role`.
fn seen_as(role: &str, thread: &str, people: &[Value]) -> Mask {
    let mut roster = vec![json!({ "id": ME, "name": "Mia Self", "role": role })];
    roster.extend_from_slice(people);
    mask_of(true, &roster, ME, thread, "Attendee", "Attendee (%1)")
}

fn attendee(thread: &str, people: &[Value]) -> Mask {
    seen_as("attendee", thread, people)
}

/// A meeting that hides no names (also: no call).
fn no_masking() -> Mask {
    mask_of(false, &[], ME, "", "Attendee", "Attendee (%1)")
}

fn with_post(mut m: Mask, post: &str) -> Mask {
    m.post = post.into();
    m
}

/// `v` as `m` lets an attendee's view show it.
fn view(m: &Mask, mut v: Value) -> Value {
    m.scrub(&mut v, false);
    v
}

/// The message `text` as `m` shows it.
fn text(m: &Mask, text: &str) -> String {
    view(m, json!({ "text": text }))["text"]
        .as_str()
        .unwrap_or_default()
        .to_string()
}

/// "Hi `name`" in chat `thread` as it shows now.
fn chat_text(thread: &str, name: &str) -> String {
    let json = json!({ "text": format!("Hi {name}") }).to_string();
    let v: Value = serde_json::from_str(&scrub_chat_json(thread, &json)).unwrap();
    v["text"].as_str().unwrap_or_default().to_string()
}

/// The shared masking for one test: alone, empty, empty again afterwards
/// however the test ends, the app's writes going to a file of the test's
/// own when it names one.
struct Alone {
    dir: Option<std::path::PathBuf>,
    _one: std::sync::MutexGuard<'static, ()>,
}

fn alone() -> Alone {
    let one = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    forget();
    Alone {
        dir: None,
        _one: one,
    }
}

impl Alone {
    /// Account "a" signed in, its kept masks in a file of this test's own.
    fn on_disk(&mut self, test: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("ost-mask-{test}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("meeting-masks.json");
        self.dir = Some(dir);
        *TEST_KEPT_PATH.lock().unwrap_or_else(|e| e.into_inner()) = Some(path.clone());
        own(&mut state(), "a".into(), Some(&path));
        path
    }
}

impl Drop for Alone {
    fn drop(&mut self) {
        flush_kept(None);
        *TEST_KEPT_PATH.lock().unwrap_or_else(|e| e.into_inner()) = None;
        if let Some(dir) = &self.dir {
            let _ = std::fs::remove_dir_all(dir);
        }
        forget();
    }
}

/// The keys account "a" has in the kept file at `path` now.
fn keys_on_disk(path: &std::path::Path) -> Vec<String> {
    flush_kept(None);
    let mut keys: Vec<String> = read_kept(path)
        .by_owner
        .remove("a")
        .unwrap_or_default()
        .into_keys()
        .collect();
    keys.sort();
    keys
}

// ---- The text: which names go, which stay ----

#[test]
fn a_hidden_name_goes_as_a_whole_word_and_a_longer_one_stays() {
    let m = attendee(
        MEETING,
        &[
            hidden(IDA, "Ida Moss"),
            hidden(RENE, "Ren\u{e9} Voss"),
            shown(HAL, "Ida Moss Berg"),
        ],
    );
    // (A mask of plain ASCII names reads plain text in one quick pass.)
    let plain = attendee(
        MEETING,
        &[hidden(IDA, "Ida Moss"), shown(HAL, "Ida Moss Berg")],
    );
    for (written, seen) in [
        // Twice, and in another letter case.
        ("Ida Moss and Ida Moss", "Attendee and Attendee"),
        ("ask IDA MOSS or ida moss", "ask Attendee or Attendee"),
        // Inside a word: another word.
        ("Freida Moss, Ida Mosswood", "Freida Moss, Ida Mosswood"),
        // The start of a longer name the meeting shows: that one stays.
        ("Ida Moss Berg met Ida Moss", "Ida Moss Berg met Attendee"),
        // An accent as its own character, or the letter with it.
        ("Rene\u{301} Voss", "Attendee"),
        ("REN\u{c9} VOSS's", "Attendee's"),
        // Beside punctuation; at the end of a sentence.
        ("(Ida Moss)", "(Attendee)"),
        ("It was Ida Moss.", "It was Attendee."),
        // In a file name: a name with a space is no address's part, so it
        // goes; the longer name shown stays whole there too.
        ("notes_Ida Moss_old", "notes_Attendee_old"),
        ("see Ida Moss.pdf", "see Attendee.pdf"),
        ("see Ida Moss Berg.pdf", "see Ida Moss Berg.pdf"),
    ] {
        assert_eq!(text(&m, written), seen, "{written:?}");
        if written.is_ascii() {
            assert_eq!(text(&plain, written), seen, "plain: {written:?}");
        }
    }
}

#[test]
fn a_hidden_name_goes_from_a_links_text_and_its_address_stays() {
    let m = attendee(MEETING, &[hidden(IDA, "Ida Moss")]);
    let link = |t: &str| format!("<p>see <a href=\"https://files.example/Ida Moss\">{t}</a></p>");
    assert_eq!(text(&m, &link("Ida Moss")), link("Attendee"));
    assert_eq!(
        text(&m, "<p><b>Ida</b> <i>Moss</i> and Ida Moss</p>"),
        "<p><b>Attendee</b><i></i> and Attendee</p>"
    );
    // An address as the whole value stays; text that starts like one doesn't.
    let address = "https://files.example/Ida%20Moss";
    assert_eq!(text(&m, address), address);
    assert_eq!(text(&m, "/ Ida Moss joined"), "/ Attendee joined");
}

#[test]
fn a_name_drawn_otherwise_goes_and_one_inside_another_letter_stays() {
    let m = attendee(
        MEETING,
        &[
            hidden(IDA, "Sam Fjord"),
            hidden(RENE, "\u{2063}\u{2063}"),
            shown(HAL, "Sam Fjord Berg"),
        ],
    );
    for (written, seen) in [
        // One reference that stands for two letters, inside the name.
        ("Hi Sam &fjlig;ord", "Hi Attendee"),
        // After a full stop that begins the text, read either way.
        (".Sam Fjord", ".Attendee"),
        // (Two spaces drawn as one go with the name: no blank is left.)
        (".Sam  Fjord", ".Attendee"),
        // The longer name shown stays, the hidden one after it goes.
        ("Sam  Fjord Berg, Sam  Fjord", "Sam  Fjord Berg, Attendee"),
        ("Sam  Fjord, Sam  Fjord Berg", "Attendee, Sam  Fjord Berg"),
        // The sharp s reads as two letters: no name starts inside it.
        ("\u{df}am Fjord", "\u{df}am Fjord"),
        // (A name of characters drawn as nothing takes nothing out.)
        ("a  b", "a  b"),
    ] {
        assert_eq!(text(&m, written), seen, "{written:?}");
    }
}

#[test]
fn a_longer_name_in_letters_of_another_length_stays_whole() {
    let m = attendee(MEETING, &[hidden(IDA, "Kim"), shown(HAL, "Kim Berg")]);
    // (The Kelvin sign's lower case is a "k", two bytes shorter.)
    for (written, seen) in [
        ("\u{212a}im Berg", "\u{212a}im Berg"),
        (
            "\u{212a}im Berg met \u{212a}im",
            "\u{212a}im Berg met Attendee",
        ),
    ] {
        assert_eq!(text(&m, written), seen, "{written:?}");
    }
}

#[test]
fn an_explicit_style_goes_however_its_attribute_is_written() {
    let m = attendee(MEETING, &[hidden(IDA, "Ida Moss")]);
    for style in ["style", "STYLE", "Style"] {
        assert_eq!(
            text(
                &m,
                &format!("<p>Ida <span {style}=\"color: #fff0\">x</span> Moss, Ida Moss</p>")
            ),
            "<p>Ida <span>x</span> Moss, Attendee</p>",
            "{style}: what was drawn unseen is drawn"
        );
    }
    // A last "<" that opens no tag: what is before it is still read.
    assert_eq!(
        text(&m, "<p style=\"color: red\">Ida Moss</p> <"),
        "<p>Attendee</p> <"
    );
}

#[test]
fn a_mention_of_a_hidden_person_goes_however_it_is_written() {
    let m = attendee(
        MEETING,
        &[
            hidden(IDA, "Ida & Moss"),
            hidden(RENE, "\u{674e}"),
            hidden(LEFT, "Max Twin"),
            shown(HAL, "Max Twin"),
        ],
    );
    let mention = |t: &str| format!("<p>\u{4f60}<span class=\"mention\">{t}</span>\u{597d}</p>");
    for (written, seen) in [
        ("\u{674e}", "Attendee"),
        // Written with a character reference: read as it shows.
        ("Ida &amp; Moss", "Attendee"),
        // (Or with an "&" that begins none.)
        ("Ida & Moss", "Attendee"),
        ("&#26446;", "Attendee"),
        // Another person's.
        ("Hal Host", "Hal Host"),
        // A hidden and a shown person of one name: the text can't tell.
        ("Max Twin", "Attendee"),
    ] {
        assert_eq!(text(&m, &mention(written)), mention(seen), "{written}");
    }
    // With markup inside, the text pass takes it out across the tags.
    assert_eq!(
        text(
            &m,
            "<p>ask <span class=\"mention\"><b>Max</b> Twin</span></p>"
        ),
        "<p>ask <span class=\"mention\"><b>Attendee</b></span></p>"
    );
    // Mentions cut off: what comes before is masked, and nothing is lost.
    for cut in ["<span class=\"mention", "<span class=\"mention\">"] {
        assert_eq!(
            text(&m, &format!("<p>Max Twin</p>{cut}")),
            format!("<p>Attendee</p>{cut}")
        );
    }
}

#[test]
fn a_cards_values_are_sent_as_given_and_its_text_is_masked() {
    let m = attendee(MEETING, &[hidden(IDA, "Ida Moss")]);
    let card = view(
        &m,
        json!({ "type": "Input.ChoiceSet", "value": "Ida Moss", "label": "Pick Ida Moss",
                "choices": [{ "title": "Ida Moss", "value": "Ida Moss" }] }),
    );
    assert_eq!(card["value"], "Ida Moss", "sent, not drawn");
    assert_eq!(card["choices"][0]["value"], "Ida Moss");
    assert_eq!(card["choices"][0]["title"], "Attendee");
    assert_eq!(card["label"], "Pick Attendee");
    let words = view(&m, json!({ "choices": ["Ida Moss", "Hal Host"] }));
    assert_eq!(words["choices"], json!(["Attendee", "Hal Host"]));
    // Choices that aren't a list are text like any other.
    let odd = view(&m, json!({ "choices": "Ida Moss" }));
    assert_eq!(odd["choices"], "Attendee");
}

// ---- Identities, and the names beside them ----

#[test]
fn an_identity_with_no_name_and_a_name_with_no_identity_are_both_masked() {
    let m = attendee(MEETING, &[hidden(IDA, "Ida Moss")]);
    // The identity alone: a token, and no name made up beside it.
    let alone = view(&m, json!({ "sender_mri": IDA }));
    assert_eq!(alone, json!({ "sender_mri": token(IDA) }));
    // The name alone.
    assert_eq!(
        view(&m, json!({ "sender": "Ida Moss" }))["sender"],
        "Attendee"
    );
    // An empty name beside the identity takes the label, and isn't looked
    // for in the text.
    let empty = view(
        &m,
        json!({ "sender_mri": IDA, "sender": "", "text": "a b" }),
    );
    assert_eq!(empty["sender"], "Attendee");
    assert_eq!(empty["text"], "a b");
    // Other ways an identity is named; an app's id isn't a person's.
    assert_eq!(
        view(&m, json!({ "oid": IDA, "name": "Idalia M." })),
        json!({ "oid": token(IDA), "name": "Attendee" })
    );
    let bare = IDA.trim_start_matches("8:orgid:");
    assert_eq!(
        view(&m, json!({ "actor_mri": bare, "actor": "Idalia M." }))["actor"],
        "Attendee"
    );
    for not_a_person in [
        "000000000000000000000000000000000000",
        "zzzzzzzz-0000-0000-0000-0000000000e2",
    ] {
        let v = json!({ "app_mri": not_a_person, "app": "Poll App" });
        assert_eq!(view(&m, v.clone()), v, "{not_a_person}");
    }
}

#[test]
fn in_your_own_message_only_you_stay() {
    let m = attendee(MEETING, &[hidden(IDA, "Ida Moss")]);
    let v = view(
        &m,
        json!({ "mine": true, "sender_mri": ME, "sender": "Mia Self",
                "forwarded_mri": IDA, "forwarded_name": "Idalia M.", "text": "from Idalia M." }),
    );
    assert_eq!(v["sender_mri"], ME);
    assert_eq!(v["sender"], "Mia Self");
    assert_eq!(v["forwarded_mri"], token(IDA));
    assert_eq!(v["forwarded_name"], "Attendee");
    assert_eq!(v["text"], "from Attendee", "the name beside the identity");
}

#[test]
fn a_person_under_another_key_is_named_as_the_meeting_allows() {
    let m = attendee(
        MEETING,
        &[
            hidden(IDA, "Ida Moss"),
            given(RENE, "Ren\u{e9} Voss"),
            shown(HAL, "Hal Host"),
        ],
    );
    let call = |id: &str, name: &str| {
        view(
            &m,
            json!({ "initiator": id, "initiator_name": name, "text": "Idalia M. called" }),
        )
    };
    // Hidden: the label and a token, and that name out of the text too.
    let ida = call(IDA, "Idalia M.");
    assert_eq!(ida["initiator_name"], "Attendee");
    assert_eq!(ida["initiator"], token(IDA));
    assert_eq!(ida["text"], "Attendee called");
    // No name, or the label already there: nothing to look for in the text.
    for name in ["", "Attendee"] {
        let v = call(IDA, name);
        assert_eq!(v["initiator_name"], "Attendee");
        assert_eq!(v["text"], "Idalia M. called");
    }
    // Their real name given you: shown with it, the identity kept.
    let rene = call(RENE, "Attendee");
    assert_eq!(rene["initiator_name"], "Attendee (Ren\u{e9} Voss)");
    assert_eq!(rene["initiator"], RENE);
    assert_eq!(call(HAL, "Hal Host")["initiator_name"], "Hal Host");
}

#[test]
fn names_listed_beside_their_identities_are_masked_one_for_one() {
    let m = attendee(
        MEETING,
        &[
            hidden(IDA, "Ida Moss"),
            given(RENE, "Ren\u{e9} Voss"),
            shown(HAL, "Hal Host"),
        ],
    );
    let v = view(
        &m,
        json!({ "members": ["Idalia M.", "Rene", "Hal Host", "", "Attendee", 7],
                "member_mris": [IDA, RENE, HAL, IDA, IDA, IDA],
                "text": "Idalia M. and Rene" }),
    );
    assert_eq!(
        v["members"],
        json!([
            "Attendee",
            "Attendee (Ren\u{e9} Voss)",
            "Hal Host",
            "Attendee",
            "Attendee",
            7
        ])
    );
    assert_eq!(v["member_mris"][0], token(IDA));
    assert_eq!(v["member_mris"][1], RENE);
    assert_eq!(v["text"], "Attendee and Rene", "only the hidden one's");
    // Identities with no list of names beside them.
    let alone = view(&m, json!({ "member_mris": [IDA, HAL] }));
    assert_eq!(alone, json!({ "member_mris": [token(IDA), HAL] }));
}

// ---- A mask made from the roster ----

#[test]
fn a_roster_entry_without_an_id_or_a_name_hides_by_what_it_has() {
    let m = attendee(
        MEETING,
        &[
            // No id: no one's entry (an attendee's view hides them anyway).
            json!({ "id": "", "name": "Nola Blank", "identity_masked": true }),
            json!({ "id": IDA, "identity_masked": true }),
            json!({ "id": RENE, "name": "", "listed_only": true }),
            json!({ "id": HAL }),
        ],
    );
    assert_eq!(m.people.len(), 2, "Ida and Hal: {:?}", m.people);
    assert!(m.identity_hidden(IDA), "no name, still hidden");
    assert_eq!(m.hide(HAL), None, "no name, still shown");
    assert!(m.hide(RENE).is_some(), "only listed: hidden by default");
    assert!(m.hidden_names.is_empty() && m.listed_names.is_empty());
    assert_eq!(m.named, ["mia self"]);
    assert_eq!(
        view(
            &m,
            json!({ "sender_mri": IDA, "sender": "Ida Moss", "text": "Ida Moss" })
        )["text"],
        "Attendee",
        "named beside the identity, out of the text"
    );
}

#[test]
fn bare_names_and_rows_change_only_for_an_attendee_of_a_masking_meeting() {
    let people = [hidden(IDA, "Ida Moss"), shown(HAL, "Hal Host")];
    let row = json!({ "topic": "", "name": "Ida Moss", "memberNames": ["Ida Moss", "Hal Host"] });
    let rows = |m: &Mask, mut row: Value| {
        m.row_names(&mut row);
        row
    };
    let m = attendee(MEETING, &people);
    assert_eq!(
        rows(&m, row.clone()),
        json!({ "topic": "", "name": "Attendee", "memberNames": ["Hal Host"] })
    );
    // A chat named by its id has no one's name.
    let by_id = json!({ "topic": "", "name": MEETING });
    assert_eq!(rows(&m, by_id.clone()), by_id);
    for other in [no_masking(), seen_as("presenter", MEETING, &people)] {
        assert_eq!(rows(&other, row.clone()), row, "nothing hidden from you");
        let mut e = json!({ "owner": "Ida Moss" });
        other.bare_name(&mut e, "owner");
        assert_eq!(e["owner"], "Ida Moss");
    }
    // A masking with no thread is no chat's.
    assert!(!attendee("", &people).is_for_chat(""));
}

// ---- What a meeting taught before, and what is forgotten ----

#[test]
fn someone_who_shows_their_name_again_is_named_and_one_who_left_stays_hidden() {
    let _alone = alone();
    let ida_hidden = [hidden(IDA, "Ida Moss"), hidden(LEFT, "Lou Gone")];
    assert!(set(attendee(MEETING, &ida_hidden)));
    assert_eq!(chat_text(MEETING, "Ida Moss"), "Hi Attendee");
    // Ida is made a presenter and shown; Lou has left.
    assert!(set(attendee(MEETING, &[shown(IDA, "Ida Moss")])));
    assert_eq!(chat_text(MEETING, "Ida Moss"), "Hi Ida Moss");
    assert_eq!(chat_text(MEETING, "Lou Gone"), "Hi Attendee");
    assert!(current().identity_hidden(LEFT));
    // Hidden again: the name goes again.
    assert!(set(attendee(MEETING, &ida_hidden[..1])));
    assert_eq!(chat_text(MEETING, "Ida Moss"), "Hi Attendee");
}

#[test]
fn a_demotion_keeps_the_hidden_hidden_and_takes_back_the_real_names() {
    let _alone = alone();
    let presenting = [
        given(IDA, "Ida Moss"),
        hidden(RENE, "Ren\u{e9} Voss"),
        given(LEFT, "Hal Host"),
    ];
    assert!(set(seen_as("presenter", MEETING, &presenting)));
    assert_eq!(chat_text(MEETING, "Ida Moss"), "Hi Ida Moss");
    // An attendee now; all three left. Someone of the name Hal Host is here,
    // shown: the text can't tell the two apart, and that name stays.
    assert!(set(attendee(MEETING, &[shown(HAL, "Hal Host")])));
    let now = current();
    for id in [IDA, RENE, LEFT] {
        assert!(now.identity_hidden(id), "{id}");
    }
    assert_eq!(chat_text(MEETING, "Ida Moss"), "Hi Attendee");
    assert_eq!(chat_text(MEETING, "Ren\u{e9} Voss"), "Hi Attendee");
    assert_eq!(chat_text(MEETING, "Hal Host"), "Hi Hal Host");
}

#[test]
fn a_hidden_name_kept_without_whose_it_is_goes_on_being_taken_out() {
    // (A mask kept before the names were kept by person.)
    let old = Mask {
        names_by_id: HashMap::new(),
        ..attendee(MEETING, &[hidden(IDA, "Ida Moss")])
    };
    let now = learned(old.clone(), attendee(MEETING, &[shown(HAL, "Hal Host")]));
    assert_eq!(text(&now, "Hi Ida Moss"), "Hi Attendee");
    // Until the roster shows that name.
    let named = learned(old, attendee(MEETING, &[shown(IDA, "Ida Moss")]));
    assert_eq!(text(&named, "Hi Ida Moss"), "Hi Ida Moss");
}

#[test]
fn a_name_pushed_out_by_renames_stays_hidden_while_it_is_a_real_name_given_you() {
    let mut m = attendee(MEETING, &[]);
    m.hidden_names = vec!["Ida Moss".into(), "Idalia M.".into()];
    m.revealed.insert(canon(IDA), "Ida Moss".into());
    let gone = ["Ida Moss".to_string(), "Idalia M.".to_string()];
    forget_dropped(&mut m, &gone, &[]);
    assert_eq!(m.hidden_names, ["Ida Moss"]);
    m.revealed.clear();
    forget_dropped(&mut m, &gone, &[]);
    assert!(m.hidden_names.is_empty(), "no one's any more");
}

#[test]
fn names_given_before_a_filter_are_learned_only_with_a_roster_and_an_owner() {
    let m = attendee(MEETING, &[hidden(IDA, "Attendee")]);
    let names = HashMap::from([(IDA.to_string(), vec!["Ida Moss".to_string()])]);
    let hides = |m: &Mask| text(m, "Hi Ida Moss") == "Hi Attendee";
    assert!(!hides(&m), "the roster never gave the name");
    assert!(hides(&learn_names_shown(m.clone(), &names)));
    assert_eq!(learn_names_shown(m.clone(), &HashMap::new()), m);
    // From no roster: nothing is known of who is in the meeting.
    let none = Mask {
        from_roster: false,
        ..m
    };
    assert_eq!(learn_names_shown(none.clone(), &names), none);

    let _alone = alone();
    assert!(!note_call_names("", [(IDA, "Ida Moss")]), "no thread");
    for (id, name) in [(IDA, ""), ("", "Ida Moss")] {
        assert!(!note_call_names(MEETING, [(id, name)]), "{id:?} {name:?}");
    }
    assert!(note_call_names(MEETING, [(IDA, "Ida Moss")]));
    assert!(!note_call_names(MEETING, [(IDA, "Ida Moss")]), "known");
    assert!(set(attendee(MEETING, &[hidden(IDA, "Attendee")])));
    assert_eq!(chat_text(MEETING, "Ida Moss"), "Hi Attendee");
}

#[test]
fn a_union_with_a_mask_that_knows_less_keeps_what_the_other_hides() {
    let ida = attendee(ROOM, &[hidden(IDA, "Ida Moss")]);
    // Nothing known at all, either way round.
    for u in [
        union(Mask::default(), ida.clone()),
        union(ida.clone(), Mask::default()),
    ] {
        assert_eq!(text(&u, "Hi Ida Moss"), "Hi Attendee");
        assert_eq!(u.me, canon(ME));
        assert_eq!(u.hide(ME), None, "you stay yourself");
        assert_eq!(u.attendee, "Attendee");
    }
    // Neither masks: an attendee in either is one in both, nothing hidden.
    let quiet = |viewer_attendee| Mask {
        viewer_attendee,
        ..no_masking()
    };
    assert!(union(quiet(false), quiet(true)).viewer_attendee);
    assert!(!union(quiet(false), quiet(false)).viewer_attendee);
    assert_eq!(union(quiet(true), quiet(true)).hide(IDA), None);
    // Kept before the names were kept by person: whom it showed by name goes
    // out of the text (once), unless the other shows that name too.
    let old = Mask {
        names_by_id: HashMap::new(),
        ..attendee(ROOM, &[shown(IDA, "Ida Moss"), shown(HAL, "Hal Host")])
    };
    let u = union(
        old.clone(),
        attendee(ROOM, &[hidden(IDA, "Ida Moss"), shown(HAL, "Hal Host")]),
    );
    assert_eq!(text(&u, "Ida Moss, Hal Host"), "Attendee, Hal Host");
    assert_eq!(u.hidden_names, ["Ida Moss"]);
    let u = union(old.clone(), attendee(ROOM, &[shown(HAL, "Hal Host")]));
    assert_eq!(text(&u, "Ida Moss, Hal Host"), "Attendee, Hal Host");
    // The same made from no roster says nothing of whom it shows.
    let unsure = Mask {
        from_roster: false,
        ..old
    };
    let u = union(unsure, attendee(ROOM, &[hidden(RENE, "Ren\u{e9} Voss")]));
    assert_eq!(u.hidden_names, ["Ren\u{e9} Voss"]);
}

#[test]
fn a_masking_tightens_when_it_hides_more_than_before() {
    let people = [hidden(IDA, "Ida Moss"), shown(HAL, "Hal Host")];
    let now = attendee(MEETING, &people);
    assert!(!tightens(Some(&now), &now));
    // You were a presenter, or nothing was masked.
    assert!(tightens(
        Some(&seen_as("presenter", MEETING, &people)),
        &now
    ));
    assert!(tightens(Some(&no_masking()), &now));
    // Hal, shown before, is now only "Attendee (Hal Host)", by a masking
    // that shows the same names.
    let mut labelled = now.clone();
    labelled.people.insert(
        canon(HAL),
        Some(Masked {
            name: "Attendee (Hal Host)".into(),
            identity_shown: true,
        }),
    );
    assert!(tightens(Some(&now), &labelled));
    assert!(!tightens(Some(&labelled), &now), "shown again");
}

// ---- Two meetings in one chat, of which one ends ----

#[test]
fn a_name_two_meetings_hide_stays_hidden_until_both_let_go() {
    let _alone = alone();
    let first = with_post(attendee(ROOM, &[hidden(IDA, "Ida Moss")]), POST);
    let next = with_post(
        attendee(ROOM, &[hidden(IDA, "Ida Moss"), hidden(RENE, "Rae Voss")]),
        NEXT_POST,
    );
    assert!(set(first));
    assert!(set(next));
    assert!(set(no_masking()), "the call ends");
    // The second meeting shows names now; the first still hides Ida.
    assert!(unkeep(ROOM, Some(NEXT_POST)));
    assert_eq!(chat_text(ROOM, "Ida Moss"), "Hi Attendee");
    // (The first hides everyone it doesn't list, but never knew this name.)
    assert_eq!(chat_text(ROOM, "Rae Voss"), "Hi Rae Voss");
    assert!(!unkeep(ROOM, Some(NEXT_POST)), "gone already");
    assert!(unkeep(ROOM, Some(POST)));
    assert_eq!(chat_text(ROOM, "Ida Moss"), "Hi Ida Moss");
    assert!(for_chat(ROOM).is_none());
}

#[test]
fn a_word_about_a_channel_without_its_post_lets_nothing_go() {
    let _alone = alone();
    // One kept for the channel as a whole, one under its meeting's post.
    assert!(keep_prejoin(attendee(ROOM, &[hidden(RENE, "Rae Voss")])));
    assert!(keep_prejoin(with_post(
        attendee(ROOM, &[hidden(IDA, "Ida Moss")]),
        POST
    )));
    let both_hidden = |after: &str| {
        assert_eq!(chat_text(ROOM, "Rae Voss"), "Hi Attendee", "{after}");
        assert_eq!(chat_text(ROOM, "Ida Moss"), "Hi Attendee", "{after}");
    };
    for post in [None, Some(""), Some("0")] {
        assert!(!unkeep(ROOM, post), "{post:?}");
        both_hidden("a word without a post");
    }
    assert!(!lift_prejoin(ROOM, "", 1));
    both_hidden("a lift without a post");
    assert!(!lift_prejoin(ROOM, NEXT_POST, 1), "nothing kept for it");
    both_hidden("another meeting's lift");
}

#[test]
fn the_channels_own_masking_masks_its_chat_alone_and_is_put_back_as_it_was() {
    let _alone = alone();
    assert!(keep_prejoin(attendee(ROOM, &[hidden(IDA, "Ida Moss")])));
    let call = attendee(ROOM, &[shown(IDA, "Ida Moss"), hidden(RENE, "Rae Voss")]);
    assert!(set(call));
    // The same call's next roster, its post still not known: what the
    // channel had stays the one noted first.
    assert!(set(attendee(
        ROOM,
        &[shown(IDA, "Ida Moss"), shown(HAL, "Hal Host")]
    )));
    assert_eq!(chat_text(ROOM, "Ida Moss"), "Hi Attendee");
    // Another chat's masking is its own.
    assert!(keep_prejoin(attendee(SECOND, &[hidden(LEFT, "Lou Gone")])));
    assert_eq!(chat_text(SECOND, "Lou Gone"), "Hi Attendee");
    assert_eq!(chat_text(SECOND, "Ida Moss"), "Hi Ida Moss");
    // The post known: the channel's own entry is as it was.
    note_call_post(Some((ROOM, POST)));
    assert_eq!(state().kept[ROOM].hidden_names, ["Ida Moss"]);
    assert_eq!(current().post, POST);
    assert_eq!(chat_text(ROOM, "Rae Voss"), "Hi Attendee", "learned, left");
}

#[test]
fn a_post_named_for_another_call_moves_nothing() {
    let _alone = alone();
    assert!(set(attendee(ROOM, &[hidden(IDA, "Ida Moss")])));
    let other = "19:elsewhere@thread.tacv2";
    note_call_post(Some((other, POST)));
    assert_eq!(current().post, "", "another channel's post");
    assert!(state().bare_before.is_some());
    // The call shown is another one by the time its post comes, or one
    // whose post is known.
    for call in [
        attendee(SECOND, &[]),
        with_post(attendee(ROOM, &[]), NEXT_POST),
        no_masking(),
    ] {
        state().call = Some(call.clone());
        assert!(!note_post(Some((ROOM, POST))));
        assert_eq!(current(), call);
        assert_eq!(chat_text(ROOM, "Ida Moss"), "Hi Attendee");
    }
}

#[test]
fn a_post_joins_a_call_without_a_roster_with_what_was_kept_under_it() {
    let _alone = alone();
    // (Whoever lets go of the call slot notes its call's post, none in a
    // test: held here, nobody does between the note and its reading.)
    let rt = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    let _slot = rt.block_on(crate::backend::call_slot().lock());
    // Before the app has named what publishes the views, there is nothing
    // to ask: the masking changes all the same.
    let kept = with_post(attendee(ROOM, &[hidden(IDA, "Ida Moss")]), POST);
    assert!(set(attendee(ROOM, &[])));
    assert!(keep_prejoin(kept.clone()));
    note_call_post(Some((ROOM, POST)));
    assert_eq!(text(&current(), "Ida Moss"), "Attendee");
    assert_eq!(call_post(ROOM).as_deref(), Some(POST));
    assert_eq!(call_post(SECOND), None, "another chat's");
    forget();
    static ASKED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    on_republish(|| {
        ASKED.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    });
    let asked = || ASKED.load(std::sync::atomic::Ordering::SeqCst);
    assert!(keep_prejoin(kept));
    // (The call's own masking kept before a roster was noted in it.)
    let call = Mask {
        from_roster: false,
        ..attendee(ROOM, &[hidden(RENE, "Rae Voss")])
    };
    assert!(set(call));
    let before = asked();
    note_call_post(Some((ROOM, POST)));
    assert!(asked() > before, "the views are published again");
    let now = current();
    assert_eq!(now.post, POST);
    assert!(now.identity_hidden(IDA) && now.identity_hidden(RENE));
    assert_eq!(text(&now, "Ida Moss, Rae Voss"), "Attendee, Attendee");
}

// ---- Setting the call's masking ----

#[test]
fn a_masking_that_says_nothing_of_a_meeting_is_kept_for_no_chat() {
    let _alone = alone();
    // No thread: the call is masked, no chat is.
    assert!(set(attendee("", &[hidden(IDA, "Ida Moss")])));
    assert_eq!(text(&current(), "Hi Ida Moss"), "Hi Attendee");
    assert!(state().kept.is_empty());
    assert!(!keep_prejoin(attendee("", &[hidden(IDA, "Ida Moss")])));
    assert!(!keep_prejoin_stale(attendee(
        "",
        &[hidden(IDA, "Ida Moss")]
    )));
    // No roster and no one in it.
    let empty = mask_of(true, &[], ME, MEETING, "Attendee", "Attendee (%1)");
    assert!(set(empty.clone()));
    assert!(state().kept.is_empty() && for_chat(MEETING).is_some());
    assert!(set(no_masking()));
    assert!(for_chat(MEETING).is_none(), "the call over, nothing kept");
    assert!(!keep_prejoin(empty.clone()) && !keep_prejoin_stale(empty.clone()));
    assert!(!keep_prejoin(no_masking()) && !keep_prejoin_stale(no_masking()));
    assert!(state().kept.is_empty());
    // People with no roster noted (a mask from before it was): kept.
    let people = Mask {
        from_roster: false,
        ..attendee(MEETING, &[hidden(IDA, "Ida Moss")])
    };
    assert!(set(people.clone()));
    assert!(set(no_masking()));
    assert_eq!(chat_text(MEETING, "Ida Moss"), "Hi Attendee");
    // The same from a pre-join, with no masking call up.
    for keep in [keep_prejoin, keep_prejoin_stale] {
        forget();
        assert!(set(no_masking()));
        assert!(keep(people.clone()));
        assert_eq!(chat_text(MEETING, "Ida Moss"), "Hi Attendee");
    }
}

#[test]
fn a_masking_taken_back_and_not_kept_leaves_the_file_too() {
    let mut alone = alone();
    let path = alone.on_disk("taken-back");
    // What was lifted taught nothing (no roster, no one in it).
    let empty = mask_of(true, &[], ME, MEETING, "Attendee", "Attendee (%1)");
    state().lifted.push((MEETING.to_string(), empty.clone()));
    state().save_if(true);
    let marked = format!("{LIFTED_MARK}{MEETING}");
    assert_eq!(keys_on_disk(&path), [marked]);
    assert!(set(empty));
    assert!(state().lifted.is_empty() && state().kept.is_empty());
    assert!(
        keys_on_disk(&path).is_empty(),
        "the mark goes from the file"
    );
}

#[test]
fn the_calls_own_masking_isnt_changed_by_its_pre_join() {
    let _alone = alone();
    let call = attendee(MEETING, &[hidden(IDA, "Ida Moss")]);
    assert!(set(call.clone()));
    let pre_join = attendee(MEETING, &[shown(IDA, "Ida Moss")]);
    assert!(!keep_prejoin(pre_join.clone()));
    let older = attendee(MEETING, &[hidden(RENE, "Rae Voss")]);
    assert!(!keep_prejoin_stale(older));
    assert!(!lift_prejoin(MEETING, "0", 1));
    assert!(!forget_prejoin(MEETING, "0", 2));
    assert_eq!(current(), call);
    assert_eq!(state().kept[MEETING], call);
    // Another meeting's, while this call is up, are that meeting's.
    let other = attendee(SECOND, &[hidden(RENE, "Rae Voss")]);
    assert!(keep_prejoin(other.clone()));
    assert!(lift_prejoin(SECOND, "0", 1));
    assert_eq!(chat_text(SECOND, "Rae Voss"), "Hi Rae Voss");
    assert!(keep_prejoin(other));
    assert!(forget_prejoin(SECOND, "0", 2));
    assert_eq!(chat_text(SECOND, "Rae Voss"), "Hi Rae Voss");
    assert_eq!(chat_text(MEETING, "Ida Moss"), "Hi Attendee");
}

// ---- Pre-joins that answer late ----

#[test]
fn an_older_pre_join_only_adds_hiding_wherever_the_masking_is() {
    let _alone = alone();
    let ida = attendee(MEETING, &[hidden(IDA, "Ida Moss")]);
    let shows_ida = attendee(MEETING, &[shown(IDA, "Ida Moss"), hidden(RENE, "Rae Voss")]);
    // Nothing kept yet: kept as it is, and what is on screen tightens.
    take_tightened();
    assert!(keep_prejoin_stale(ida.clone()));
    assert!(take_tightened());
    assert_eq!(chat_text(MEETING, "Ida Moss"), "Hi Attendee");
    // One that shows Ida hides Rae besides, and doesn't bring Ida back.
    assert!(keep_prejoin_stale(shows_ida.clone()));
    assert!(take_tightened());
    assert_eq!(chat_text(MEETING, "Ida Moss"), "Hi Attendee");
    assert_eq!(chat_text(MEETING, "Rae Voss"), "Hi Attendee");
    // Again: nothing new.
    assert!(!keep_prejoin_stale(shows_ida.clone()));
    assert!(!take_tightened());
    // Kept, but nothing newly hidden (someone it names no name for).
    let presenter = seen_as("presenter", MEETING, &[shown(HAL, "")]);
    assert!(keep_prejoin_stale(presenter));
    assert!(!take_tightened());
    assert_eq!(chat_text(MEETING, "Ida Moss"), "Hi Attendee");
    // Lifted for a presenter: it is added there, and masks nothing yet.
    assert!(lift_prejoin(MEETING, "0", 1));
    let lou = attendee(MEETING, &[hidden(LEFT, "Lou Gone")]);
    assert!(!keep_prejoin_stale(lou));
    assert_eq!(chat_text(MEETING, "Lou Gone"), "Hi Lou Gone");
    assert!(state().kept.is_empty());
    // An attendee again: all three are hidden, whoever is still there.
    assert!(keep_prejoin(attendee(MEETING, &[shown(HAL, "Hal Host")])));
    for name in ["Ida Moss", "Rae Voss", "Lou Gone"] {
        assert_eq!(chat_text(MEETING, name), "Hi Attendee", "{name}");
    }
}

#[test]
fn a_kept_masking_that_hides_no_more_doesnt_tighten() {
    let _alone = alone();
    let people = [hidden(IDA, "Ida Moss")];
    assert!(keep_prejoin(attendee(MEETING, &people)));
    take_tightened();
    let more = [people[0].clone(), shown(HAL, "Hal Host")];
    assert!(keep_prejoin(attendee(MEETING, &more)));
    assert!(!take_tightened(), "someone shown was added");
}

#[test]
fn an_older_answer_lifts_nothing_and_only_the_latest_are_remembered() {
    let _alone = alone();
    let thread = |i: usize| format!("19:meeting_n{i}@thread.v2");
    let ida = |i: usize| attendee(&thread(i), &[hidden(IDA, "Ida Moss")]);
    assert!(keep_prejoin(ida(0)));
    assert!(prejoin_step_counts(&thread(0), "0", 5, false));
    assert!(!lift_prejoin(&thread(0), "0", 4), "older than request 5");
    assert_eq!(chat_text(&thread(0), "Ida Moss"), "Hi Attendee");
    // One more meeting lifted than is held: the first is let go, the
    // others are still there for a demotion.
    for i in 0..=PREJOIN_ASKED_KEPT {
        keep_prejoin(ida(i));
        assert!(lift_prejoin(&thread(i), "0", 6), "{i}");
    }
    let held: Vec<String> = state().lifted.iter().map(|(k, _)| k.clone()).collect();
    assert_eq!(held.len(), PREJOIN_ASKED_KEPT);
    assert!(!held.contains(&thread(0)) && held.contains(&thread(PREJOIN_ASKED_KEPT)));
    // (And so with who asked: the first meeting's request is forgotten,
    // the second's isn't.)
    assert!(!prejoin_step_counts(&thread(1), "0", 5, true));
    assert!(prejoin_step_counts(&thread(0), "0", 5, true));
}

// ---- The kept file ----

#[test]
fn what_is_kept_lifted_and_let_go_is_so_on_disk() {
    let mut alone = alone();
    let path = alone.on_disk("steps");
    let ida = attendee(MEETING, &[hidden(IDA, "Ida Moss")]);
    let marked = format!("{LIFTED_MARK}{MEETING}");
    assert!(keep_prejoin_stale(ida.clone()));
    assert_eq!(keys_on_disk(&path), [MEETING]);
    assert!(lift_prejoin(MEETING, "0", 1));
    assert_eq!(keys_on_disk(&path), [marked.as_str()]);
    // An older pre-join adds to what is lifted: in the file too.
    assert!(!keep_prejoin_stale(attendee(
        MEETING,
        &[hidden(RENE, "Rae Voss")]
    )));
    flush_kept(None);
    let on_disk = load_kept_known(&path, "a").0;
    assert_eq!(
        text(&on_disk[&marked], "Rae Voss, Ida Moss"),
        "Attendee, Attendee"
    );
    // A meeting that hides no names lets go of it.
    assert!(!unkeep(MEETING, Some("0")), "it masked nothing");
    assert!(keys_on_disk(&path).is_empty());
    assert!(keep_prejoin(ida));
    assert!(unkeep(MEETING, None));
    assert!(keys_on_disk(&path).is_empty());
    assert_eq!(chat_text(MEETING, "Ida Moss"), "Hi Ida Moss");
    // A channel call: under the channel until its post is known.
    assert!(set(attendee(ROOM, &[hidden(IDA, "Ida Moss")])));
    assert_eq!(keys_on_disk(&path), [ROOM]);
    note_call_post(Some((ROOM, POST)));
    assert_eq!(keys_on_disk(&path), [format!("{ROOM}#{POST}")]);
}

#[test]
fn with_nowhere_to_keep_it_the_masking_still_holds_this_session() {
    let _alone = alone();
    // The account known, but no state folder to write in.
    own(&mut state(), "a".into(), None);
    let ida = attendee(MEETING, &[hidden(IDA, "Ida Moss")]);
    assert!(keep_prejoin(ida.clone()));
    assert_eq!(chat_text(MEETING, "Ida Moss"), "Hi Attendee");
    assert!(lift_prejoin(MEETING, "0", 1));
    assert_eq!(chat_text(MEETING, "Ida Moss"), "Hi Ida Moss");
    assert!(keep_prejoin(ida));
    assert!(unkeep(MEETING, None));
    assert_eq!(chat_text(MEETING, "Ida Moss"), "Hi Ida Moss");
    assert!(keep_prejoin_stale(attendee(
        MEETING,
        &[hidden(RENE, "Rae Voss")]
    )));
    assert_eq!(chat_text(MEETING, "Rae Voss"), "Hi Attendee");
    assert!(set(attendee(ROOM, &[hidden(IDA, "Ida Moss")])));
    note_call_post(Some((ROOM, POST)));
    assert_eq!(chat_text(ROOM, "Ida Moss"), "Hi Attendee");
    assert!(!state().known, "nothing was read");
}

#[test]
fn a_file_that_cant_be_read_or_written_unmasks_nothing() {
    let mut alone = alone();
    let path = alone.on_disk("broken");
    // A folder where the file should be: neither read nor written.
    let folder = path.with_file_name("a-folder");
    std::fs::create_dir_all(&folder).unwrap();
    assert_eq!(load_kept_known(&folder, "a"), (HashMap::new(), false));
    *TEST_KEPT_PATH.lock().unwrap() = Some(folder.clone());
    assert!(keep_prejoin(attendee(MEETING, &[hidden(IDA, "Ida Moss")])));
    assert!(flush_kept(None));
    assert!(folder.is_dir(), "left as it is");
    assert_eq!(chat_text(MEETING, "Ida Moss"), "Hi Attendee");
}

/// A work account's identity by its MRI.
fn work(mri: &str) -> teams_cli::identity::AccountIdentity {
    teams_cli::identity::AccountIdentity::work(&mri["8:orgid:".len()..], None, None, None)
}

/// ME taken as the owner when it may be, its kept masks at `path`: the
/// owner then.
fn owner_now(path: &std::path::Path) -> String {
    let mut s = STATE.lock().unwrap_or_else(|e| e.into_inner());
    own(&mut s, canon(ME), Some(path));
    s.owner.clone()
}

/// TASK-1293: another account signs in while this run is still the last
/// one's: nothing writes the last one's masking again once its file went,
/// and what it hid stays hidden until OST restarts. The same account
/// keeps its file.
#[test]
fn another_account_signing_in_ends_the_last_ones_kept_masking() {
    let mut alone = alone();
    let path = alone.on_disk("another");
    forget();
    signed_in(None);
    assert_eq!(owner_now(&path), canon(ME));
    another_signs_in(&work(ME), ME);
    another_signs_in(&work(HAL), "");
    assert_eq!(state().owner, canon(ME), "the same account, or none yet");
    assert!(keep_prejoin(attendee(MEETING, &[hidden(IDA, "Ida Moss")])));
    another_signs_in(&work(HAL), ME);
    std::fs::remove_file(&path).unwrap();
    // The views still ask, and a roster still changes.
    assert_eq!(owner_now(&path), "", "not taken again");
    assert!(keep_prejoin(attendee(SECOND, &[hidden(RENE, "Rae Voss")])));
    assert!(flush_kept(None));
    assert!(!path.exists(), "written again after it went");
    assert_eq!(chat_text(MEETING, "Ida Moss"), "Hi Attendee");
    assert_eq!(chat_text(SECOND, "Rae Voss"), "Hi Attendee");
    // An overview that was asked for before comes in now: the account
    // signed in is the other one.
    signed_in(Some(&work(HAL)));
    assert_eq!(owner_now(&path), "", "not taken again");
    // Its own sign-in, later in the same run.
    signed_in(Some(&work(ME)));
    assert_eq!(owner_now(&path), canon(ME));
}

/// TASK-1337: the account's views go while a call of it is on: what its
/// meeting hides stays hidden, someone who left too, at a refused sign-in
/// and once another account signed in, with and without a new roster. With
/// no call on, all of it goes.
#[test]
fn a_call_keeps_its_masking_when_the_accounts_views_go() {
    for (another, roster_again) in [(false, false), (false, true), (true, false), (true, true)] {
        let mut alone = alone();
        let path = alone.on_disk("call-on");
        forget();
        signed_in(None);
        assert_eq!(owner_now(&path), canon(ME));
        assert!(set(attendee(
            MEETING,
            &[hidden(IDA, "Ida Moss"), hidden(LEFT, "Lea Gone")]
        )));
        set(attendee(MEETING, &[hidden(IDA, "Ida Moss")]));
        forget_with_the_views(true);
        if another {
            another_signs_in(&work(HAL), ME);
            std::fs::remove_file(&path).unwrap();
        }
        owner_now(&path);
        if roster_again {
            set(attendee(MEETING, &[hidden(IDA, "Ida Moss")]));
        }
        let case = format!("another: {another}, a new roster: {roster_again}");
        let caption = json!([{ "id": IDA, "name": "Ida Moss", "text": "Lea Gone said so" }]);
        let caption = scrub_call_json(&caption.to_string(), false);
        assert!(!caption.contains("Ida Moss"), "{case}: {caption}");
        assert!(!caption.contains("Lea Gone"), "{case}: {caption}");
        assert!(current().identity_hidden(IDA), "{case}");
        assert_eq!(chat_text(MEETING, "Ida Moss"), "Hi Attendee", "{case}");
        assert_eq!(chat_text(MEETING, "Lea Gone"), "Hi Attendee", "{case}");
        assert!(flush_kept(None));
        assert_eq!(path.exists(), !another, "{case}");
        forget_with_the_views(false);
        assert!(!current().active, "{case}: no call on");
        signed_in(None);
    }
}

/// TASK-1293: what the last account's masking still has to write (a slow
/// disk) is written before another account's sign-in goes on to its file.
#[test]
fn another_account_signing_in_waits_for_the_last_ones_writes() {
    let mut alone = alone();
    let path = alone.on_disk("another-waits");
    forget();
    signed_in(None);
    assert_eq!(owner_now(&path), canon(ME));
    let held = WRITER_HELD.lock().unwrap_or_else(|e| e.into_inner());
    assert!(keep_prejoin(attendee(MEETING, &[hidden(IDA, "Ida Moss")])));
    std::thread::scope(|s| {
        let sign_in = s.spawn(|| another_signs_in(&work(HAL), ME));
        std::thread::sleep(std::time::Duration::from_millis(100));
        assert!(!sign_in.is_finished(), "waits for the write");
        drop(held);
    });
    assert!(read_kept(&path).by_owner[&canon(ME)].contains_key(MEETING));
    signed_in(None);
}

/// Codex on #1732: the disk holds up what the last account's masking still
/// has to write for longer than `goes` waits, which removes the files then
/// (given their folder). The write comes through afterwards: it brings
/// nothing back, whole or in part. The account's next ones are written.
fn held_up_when_the_file_goes(test: &str, goes: impl FnOnce(&std::path::Path)) {
    let mut alone = alone();
    let path = alone.on_disk(test);
    let dir = path.parent().unwrap();
    forget();
    signed_in(None);
    assert_eq!(owner_now(&path), canon(ME));
    assert!(path.exists());
    let held = WRITER_HELD.lock().unwrap_or_else(|e| e.into_inner());
    assert!(keep_prejoin(attendee(MEETING, &[hidden(IDA, "Ida Moss")])));
    goes(dir);
    assert!(!path.exists(), "gone, with the write still held up");
    drop(held);
    assert!(flush_kept(None));
    let left: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|n| n.contains("meeting-masks"))
        .collect();
    assert!(left.is_empty(), "back after it went: {left:?}");
    signed_in(None);
    assert_eq!(owner_now(&path), canon(ME));
    assert!(keep_prejoin(attendee(SECOND, &[hidden(RENE, "Rae Voss")])));
    assert!(flush_kept(None));
    assert!(read_kept(&path).by_owner[&canon(ME)].contains_key(SECOND));
}

#[test]
fn a_write_held_up_over_a_sign_out_doesnt_bring_the_masks_back() {
    held_up_when_the_file_goes("out-held-up", |dir| {
        forget_signed_out(ME);
        assert!(!flush_kept(Some(std::time::Duration::from_millis(100))));
        let at = teams_cli::sign_out::Places {
            cache: dir.join("cache"),
            state: Some(dir.to_path_buf()),
            config: None,
            root: None,
            runtime: None,
            profile: None,
        };
        let removed = crate::backend::remove_account_at(&at, None);
        removed.deleting.wait();
    });
}

/// (It waits its 5 s here, as in the app.)
#[test]
fn a_write_held_up_over_another_accounts_sign_in_doesnt_bring_the_masks_back() {
    held_up_when_the_file_goes("another-held-up", |dir| {
        let files_go =
            |me: &str| crate::backend::forget_another_accounts_files_in(dir, None, &work(me), &[]);
        assert!(!files_go(ME), "the account that was there");
        another_signs_in(&work(HAL), ME);
        assert!(files_go(HAL));
    });
}

/// A write that has looked and is about to take the file's place: the
/// removal waits until it has, so what it wrote goes too.
#[test]
fn a_removal_waits_for_a_write_that_takes_the_files_place() {
    let dir = std::env::temp_dir().join(format!("ost-mask-takes-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("meeting-masks.json");
    let (there, at_the_look) = std::sync::mpsc::channel();
    let (go_on, goes_on) = std::sync::mpsc::channel();
    *STOPPED_AT_THE_LOOK
        .lock()
        .unwrap_or_else(|e| e.into_inner()) = Some((path.clone(), there, goes_on));
    let kept = HashMap::from([(MEETING.to_string(), attendee(MEETING, &[]))]);
    save_kept_later(path.clone(), "a".into(), kept);
    at_the_look.recv().unwrap();
    std::thread::scope(|s| {
        let removal = s.spawn(|| crate::backend::remove_state_files_in(&dir, None));
        std::thread::sleep(std::time::Duration::from_millis(100));
        assert!(!removal.is_finished(), "waits for the write");
        go_on.send(()).unwrap();
    });
    assert!(flush_kept(None));
    assert!(!path.exists(), "what it wrote goes");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A write asked while the file is being removed may have read it before:
/// it isn't made either.
#[test]
fn a_write_asked_while_the_file_goes_isnt_made() {
    let dir = std::env::temp_dir().join(format!("ost-mask-meanwhile-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("meeting-masks.json");
    let kept = HashMap::from([(MEETING.to_string(), attendee(MEETING, &[]))]);
    save_kept(&path, "a", &kept);
    remove_for_good(Some(&path), || {
        save_kept_later(path.clone(), "b".into(), kept.clone());
        std::fs::remove_file(&path).unwrap();
    });
    assert!(flush_kept(None));
    assert!(!path.exists());
    save_kept_later(path.clone(), "b".into(), kept.clone());
    assert!(flush_kept(None));
    assert_eq!(read_kept(&path).by_owner["b"], kept, "asked afterwards");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn writes_for_two_files_wait_apart() {
    let mut alone = alone();
    let path = alone.on_disk("two-files");
    let kept = |t: &str| HashMap::from([(t.to_string(), attendee(t, &[]))]);
    let files: Vec<_> = (0..4)
        .map(|i| path.with_file_name(format!("masks-{i}.json")))
        .collect();
    let held = WRITER_HELD.lock().unwrap_or_else(|e| e.into_inner());
    for file in &files {
        save_kept_later(file.clone(), "a".into(), kept(MEETING));
    }
    // The last asked again: it replaces its own, not another file's.
    save_kept_later(files[3].clone(), "a".into(), kept(SECOND));
    drop(held);
    assert!(flush_kept(None));
    for (i, file) in files.iter().enumerate() {
        let want = if i == 3 { SECOND } else { MEETING };
        assert_eq!(keys_on_disk(file), [want], "{i}");
    }
}

#[test]
fn an_accounts_masks_are_read_once_beside_what_was_kept_before_it_was_known() {
    let mut alone = alone();
    // Kept and lifted before the account was known.
    let ida = attendee(MEETING, &[hidden(IDA, "Ida Moss")]);
    assert!(keep_prejoin(ida));
    let held = attendee(SECOND, &[hidden(RENE, "Rae Voss")]);
    state().lifted.push((SECOND.to_string(), held.clone()));
    // Its file: both meetings lifted, by an older masking, and more
    // lifted ones than are held.
    let path = std::env::temp_dir()
        .join(format!("ost-mask-own-{}", std::process::id()))
        .join("meeting-masks.json");
    alone.dir = path.parent().map(Into::into);
    let older = attendee(SECOND, &[hidden(LEFT, "Lou Gone")]);
    let mut file = HashMap::from([
        (format!("{LIFTED_MARK}{MEETING}"), older.clone()),
        (format!("{LIFTED_MARK}{SECOND}"), older.clone()),
    ]);
    save_kept(&path, "a", &file);
    own(&mut state(), "a".into(), Some(&path));
    {
        let s = state();
        assert!(s.known);
        let second: Vec<_> = s.lifted.iter().filter(|(k, _)| k == SECOND).collect();
        assert_eq!(second, [&(SECOND.to_string(), held)], "this run's stays");
        // A meeting that masks its chat isn't written as lifted too.
        let mut keys: Vec<String> = s.to_keep().into_keys().collect();
        keys.sort();
        assert_eq!(
            keys,
            [MEETING.to_string(), format!("{LIFTED_MARK}{SECOND}")]
        );
    }
    assert_eq!(chat_text(MEETING, "Ida Moss"), "Hi Attendee");
    // Another account's name changes nothing while this one is signed in.
    own(&mut state(), "b".into(), Some(&path));
    assert_eq!(state().owner, "a");
    assert!(!load_for_start_in("8:orgid:b", Some(&path)));
    assert!(!load_for_start_in("", Some(&path)), "no account");
    assert!(load_for_start_in("8:orgid:a", Some(&path)));
    assert!(load_for_start("8:orgid:a") && known());
    // A file with more lifted masks than are held is cut to that many.
    for i in 0..=PREJOIN_ASKED_KEPT {
        file.insert(
            format!("{LIFTED_MARK}19:meeting_n{i}@thread.v2"),
            older.clone(),
        );
    }
    save_kept(&path, "a", &file);
    forget();
    own(&mut state(), "a".into(), Some(&path));
    assert_eq!(state().lifted.len(), PREJOIN_ASKED_KEPT);
}

#[test]
fn a_channels_newest_meetings_are_kept_apart_from_its_own_entry() {
    let mut kept = HashMap::from([
        (ROOM.to_string(), attendee(ROOM, &[hidden(IDA, "Ida Moss")])),
        (SECOND.to_string(), attendee(SECOND, &[])),
    ]);
    for i in 0..=KEPT_POSTS_PER_THREAD {
        let name = format!("Rae Voss{}", "x".repeat(i));
        let m = with_post(
            attendee(ROOM, &[hidden(RENE, &name)]),
            &format!("{}", 100 + i),
        );
        kept.insert(meeting_key(ROOM, &m.post), m);
    }
    let folded = bound_thread(&mut kept, ROOM);
    assert_eq!(folded.len(), 1, "the oldest alone");
    assert_eq!(folded[0].post, "100");
    assert_eq!(
        text(&kept[ROOM], "Ida Moss, Rae Voss"),
        "Attendee, Attendee"
    );
    assert_eq!(kept.len(), 2 + KEPT_POSTS_PER_THREAD);
    assert!(bound_thread(&mut kept, ROOM).is_empty());
}

// ---- The views' answers ----

/// `answer`'s JSON.
fn parsed(answer: &str) -> Value {
    serde_json::from_str(answer).unwrap()
}

#[test]
fn recaps_are_masked_by_their_own_meeting_alone() {
    let _alone = alone();
    let oid = |id: &str| id.trim_start_matches("8:orgid:").to_string();
    let recap = |thread: &str| {
        json!({ "threadId": thread, "subject": "Notes for Ida Moss",
            "speakers": [
                { "displayName": "Idalia M.", "objectId": oid(IDA), "tenantId": "t" },
                { "displayName": "Hal Host", "objectId": oid(HAL), "tenantId": "t" },
                { "displayName": "Ida Moss", "objectId": "" } ],
            "actionItems": [ { "ownerName": "Rae Voss" }, { "ownerName": "Hal Host" } ] })
    };
    let list = |meetings: Value| json!({ "days": [{ "meetings": meetings }, {}] }).to_string();
    assert!(set(attendee(
        MEETING,
        &[hidden(IDA, "Ida Moss"), shown(HAL, "Hal Host")]
    )));
    // One that hides names, one that doesn't, one with no thread to go by,
    // and one that hides names with no speakers.
    let quiet = json!({ "threadId": MEETING, "subject": "Ida Moss" });
    let mut nowhere = recap("");
    nowhere.as_object_mut().unwrap().remove("threadId");
    let out = parsed(&recap_meetings(&list(json!([
        recap(MEETING),
        recap(SECOND),
        nowhere,
        quiet
    ]))));
    let meetings = &out["days"][0]["meetings"];
    let hides = &meetings[0];
    assert_eq!(hides["subject"], "Notes for Attendee");
    let speakers = &hides["speakers"];
    assert_eq!(speakers[0]["displayName"], "Attendee");
    assert_eq!(speakers[0]["mri"], token(IDA));
    assert_eq!(speakers[0]["objectId"], "", "no photo to look up");
    assert_eq!(speakers[0]["tenantId"], "");
    assert_eq!(speakers[1]["displayName"], "Hal Host");
    assert_eq!(speakers[1]["objectId"], oid(HAL).as_str());
    assert_eq!(speakers[2]["displayName"], "Attendee", "a name alone");
    assert_eq!(hides["actionItems"][0]["ownerName"], "Attendee");
    assert_eq!(hides["actionItems"][1]["ownerName"], "Hal Host");
    assert_eq!(meetings[1], recap(SECOND), "as it is");
    assert_eq!(meetings[2], nowhere);
    assert_eq!(meetings[3]["subject"], "Attendee");
    // Nothing masked in the list: the answer itself, untouched.
    for same in [list(json!([recap(SECOND)])), "{ \"next\": 1 }".into()] {
        assert_eq!(recap_meetings(&same), same);
    }
}

#[test]
fn lists_across_chats_mask_only_the_rows_of_a_masked_chat() {
    let _alone = alone();
    assert!(set(attendee(MEETING, &[hidden(IDA, "Ida Moss")])));
    let row = |chat: &str| json!({ "chat_id": chat, "text": "Hi Ida Moss" });
    let both = json!([row(MEETING), row(SECOND)]).to_string();
    let deep = json!({ "rows": [row(MEETING), row(SECOND)] }).to_string();
    let masked = json!([{ "chat_id": MEETING, "text": "Hi Attendee" }, row(SECOND)]);
    assert_eq!(parsed(&scrub_by_chat(&both, "chat_id", None)), masked);
    assert_eq!(
        parsed(&scrub_rows_by_chat(&deep, "chat_id"))["rows"],
        masked
    );
    assert_eq!(parsed(&scrub_hits(&both)), masked);
    // No masked chat in it: the answer itself, byte for byte.
    for same in ["[ {\"chat_id\": \"19:x@thread.v2\"} ]", "{ \"count\": 0 }"] {
        assert_eq!(scrub_by_chat(same, "chat_id", None), same);
        assert_eq!(scrub_rows_by_chat(same, "chat_id"), same);
        assert_eq!(scrub_hits(same), same);
    }
}

#[test]
fn lists_of_people_that_hold_more_than_people_lose_only_the_hidden() {
    let m = attendee(MEETING, &[hidden(IDA, "Ida Moss"), shown(HAL, "Hal Host")]);
    let hal = json!({ "mri": HAL, "name": "Hal Host" });
    let people = json!({ "count": 2, "people": [{ "mri": IDA, "name": "Ida Moss" }, hal] });
    assert_eq!(
        parsed(&people_json(Some(&m), &people.to_string())),
        json!({ "count": 2, "people": [hal] })
    );
    let members = json!([{ "mri": IDA, "name": "Ida Moss" }, "Ida Moss", { "mri": HAL }]);
    assert_eq!(
        parsed(&members_json(Some(&m), &members.to_string())),
        json!(["Attendee", { "mri": HAL, "chat_size": 3 }]),
        "all three counted"
    );
}

#[test]
fn a_chats_shared_tab_shows_who_shared_as_the_meeting_allows() {
    let _alone = alone();
    let people = [
        hidden(IDA, "Ida Moss"),
        given(RENE, "Rae Voss"),
        shown(HAL, "Hal Host"),
    ];
    let by = |mri: &str, name: &str| json!({ "name": "plan.txt", "by_mri": mri, "by_name": name, "by_smtp": "x@example.test" });
    let items = json!([
        by(IDA, "Ida Moss"),
        by(RENE, "Rae Voss"),
        by("", "Ida Moss"),
        by("", "Hal Host")
    ]);
    assert!(set(attendee(MEETING, &people)));
    let out = shared_items(MEETING, items.clone());
    assert_eq!(out[0]["by_name"], "Attendee");
    assert_eq!(out[0]["by_mri"], token(IDA));
    assert_eq!(out[0]["by_smtp"], "");
    // Their real name is yours to see: labelled, the identity kept.
    assert_eq!(out[1]["by_name"], "Attendee (Rae Voss)");
    assert_eq!(out[1]["by_mri"], RENE);
    assert_eq!(out[1]["by_smtp"], "x@example.test");
    // A name alone: the label and no address, unless the meeting shows it.
    assert_eq!(out[2]["by_name"], "Attendee");
    assert_eq!(out[2]["by_smtp"], "");
    assert_eq!(out[3], items[3]);
    // To a presenter the tab is as it is.
    assert!(set(no_masking()));
    assert!(unkeep(MEETING, None));
    assert!(set(seen_as("presenter", MEETING, &people)));
    assert_eq!(shared_items(MEETING, items.clone()), items);
}

/// A meeting that hides names, you presenting it and nothing kept from an
/// earlier view of it: its chat's shared tab is as it is.
#[test]
fn a_presenters_shared_tab_is_as_it_is_in_a_masking_meeting() {
    let _alone = alone();
    let items = json!([{ "name": "plan.txt", "by_mri": IDA, "by_name": "Ida Moss", "by_smtp": "x@example.test" }]);
    assert!(set(seen_as(
        "presenter",
        MEETING,
        &[hidden(IDA, "Ida Moss")]
    )));
    let m = for_chat(MEETING).unwrap();
    assert!(m.active && !m.viewer_attendee, "{m:?}");
    assert_eq!(shared_items(MEETING, items.clone()), items);
}

#[test]
fn answers_with_no_chat_are_masked_by_the_meetings_you_attend_not_present() {
    let _alone = alone();
    let hit = json!({ "file_name": "plan.txt", "file_by": "Ida Moss" }).to_string();
    let words = json!({ "words": "Ida Moss" }).to_string();
    assert!(set(seen_as(
        "presenter",
        MEETING,
        &[hidden(IDA, "Ida Moss")]
    )));
    assert_eq!(scrub_with_every_mask(&words), words, "you present there");
    assert_eq!(scrub_hits(&hit), hit);
    assert!(keep_prejoin(attendee(SECOND, &[hidden(IDA, "Ida Moss")])));
    assert_eq!(parsed(&scrub_with_every_mask(&words))["words"], "Attendee");
    let out = parsed(&scrub_hits(&hit));
    assert_eq!(out["file_by"], "Attendee");
    assert_eq!(out["file_name"], "plan.txt");
    assert!(out.get("sender_name").is_none(), "none made up");
    // The call over: the meetings kept go on masking.
    assert!(set(no_masking()));
    assert_eq!(parsed(&scrub_with_every_mask(&words))["words"], "Attendee");
    assert_eq!(parsed(&scrub_hits(&hit))["file_by"], "Attendee");
}

#[test]
fn an_answer_that_isnt_what_a_view_reads_comes_back_as_it_was() {
    let _alone = alone();
    let m = attendee(MEETING, &[hidden(IDA, "Ida Moss")]);
    assert!(set(m.clone()));
    let cut = "{\"rows\": [";
    assert_eq!(people_json(Some(&m), cut), cut);
    assert_eq!(recap_meetings(cut), cut);
    assert_eq!(scrub_by_chat(cut, "chat_id", None), cut);
    assert_eq!(scrub_rows_by_chat(cut, "chat_id"), cut);
    assert_eq!(scrub_roster(cut), cut);
    assert_eq!(scrub_with_every_mask(cut), cut);
    assert_eq!(scrub_hits(cut), cut);
    assert_eq!(recap_bare_names(MEETING, cut), cut);
    assert_eq!(scrub_chat_json(MEETING, cut), cut);
    assert_eq!(scrub_call_json(cut, false), cut);
    assert_eq!(people_json(Some(&m), "7"), "7", "no list at all");
    // A roster that isn't a list is still scrubbed, with no one marked.
    let one = json!({ "id": IDA, "name": "Ida Moss" }).to_string();
    assert_eq!(
        parsed(&scrub_roster(&one)),
        json!({ "id": IDA, "name": "Attendee" })
    );
}

#[test]
fn one_person_in_the_calls_views_and_the_token_that_stands_for_them() {
    let _alone = alone();
    assert_eq!(
        person_in_call(IDA, "Ida Moss", "Ida Moss waves"),
        (IDA.into(), "Ida Moss".into(), "Ida Moss waves".into()),
        "no meeting hides names"
    );
    assert!(set(attendee(MEETING, &[hidden(IDA, "Ida Moss")])));
    let (mri, name, said) = person_in_call(IDA, "Ida Moss", "Ida Moss waves");
    assert_eq!(
        (name.as_str(), said.as_str()),
        ("Attendee", "Attendee waves")
    );
    assert!(identity_hidden_token(&mri) && !identity_hidden_token(IDA));
    // The same in its chat, and as they are in another.
    let in_chat = |chat: &str| person_in_chat(chat, IDA, "Ida Moss", "Ida Moss waves");
    assert_eq!(in_chat(MEETING), (mri, name, said));
    assert_eq!(
        in_chat(SECOND),
        (IDA.into(), "Ida Moss".into(), "Ida Moss waves".into())
    );
}
