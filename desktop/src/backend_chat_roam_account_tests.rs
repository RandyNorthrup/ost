// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Roamed drafts go and come only with their own account's sign-in
//! (TASK-1153): between another account's sign-in and the restart, none of
//! the account before's drafts is sent, changed or deleted with the new
//! account's tokens, and a drafts list read for it isn't taken in for the
//! next.

use super::{chat_logic, draft_roams_as, drafts_list_still_ours, my_mri};
use serde_json::json;
use teams_cli::identity::{AccountIdentity, AccountKind};
use teams_cli::test_support::{MockServer, signed_in_config};

const A: &str = "0000000a-0000-0000-0000-00000000000a";
const B: &str = "0000000b-0000-0000-0000-00000000000b";

fn work(oid: &str) -> AccountIdentity {
    AccountIdentity::work(oid, Some("t".into()), None, None)
}

/// The part of backend_chat.rs from `from` up to `to`.
fn body(from: &str, to: &str) -> &'static str {
    let src = include_str!("backend_chat.rs");
    let start = src.find(from).unwrap_or_else(|| panic!("{from} is there"));
    let len = src[start..]
        .find(to)
        .unwrap_or_else(|| panic!("{to} follows {from}"));
    &src[start..start + len]
}

fn at(body: &str, what: &str) -> usize {
    body.find(what).unwrap_or_else(|| panic!("{what} is there"))
}

#[test]
fn a_roamed_draft_goes_only_with_its_own_accounts_sign_in() {
    let a = work(A);
    let writer = format!("8:orgid:{A}");
    assert!(
        draft_roams_as(Some(&a), &writer, false),
        "A's draft, A signed in"
    );
    assert!(
        draft_roams_as(Some(&a), &writer.to_ascii_uppercase(), false),
        "the case aside"
    );
    // Nothing that can't be told goes: the draft stays as it is here.
    let untold = AccountIdentity {
        object_id: String::new(),
        ..a.clone()
    };
    assert!(
        !draft_roams_as(Some(&untold), &writer, false),
        "a sign-in that can't be told sends nothing"
    );
    assert!(
        !draft_roams_as(None, &writer, false),
        "no sign-in read: nothing goes"
    );
    assert!(
        !draft_roams_as(Some(&a), "", false),
        "the window's account not known yet: nothing goes"
    );
    let early = AccountIdentity {
        kind: AccountKind::Personal,
        mri: "8:live:.cid.ca2738c364862c6".into(),
        object_id: "00000000-0000-0000-0ca2-738c364862c6".into(),
        tenant_id: None,
        display_name: None,
        upn: None,
    };
    assert!(
        !draft_roams_as(Some(&early), "8:live:someone", false),
        "a personal account's Skype ID not told yet: nothing goes"
    );
    // Another account's sign-in, or the drafts sealed: nothing goes.
    assert!(
        !draft_roams_as(Some(&work(B)), &writer, false),
        "A's draft with B signed in"
    );
    assert!(!draft_roams_as(Some(&a), &writer, true), "sealed");
}

/// The check comes after every wait, last before the request, for a new
/// draft, a changed one and a delete alike.
#[test]
fn the_roam_asks_after_every_wait_last_before_the_request() {
    let f = body("pub(super) fn roam_draft(", "pub(super) fn apply_roamed(");
    assert!(
        at(f, "let writer = my_mri()") < at(f, "runtime().spawn("),
        "the writer is the window's account when the draft is saved"
    );
    let guard = "draft_roams_as(client.identity(), &writer, drafts_sealed())";
    assert_eq!(
        f.matches(guard).count(),
        1,
        "the roam asks whose sign-in it has"
    );
    let sleep = at(f, "tokio::time::sleep(");
    let turn = at(f, "busy.lock().await");
    let client = at(f, "TeamsClient::new().await?");
    let asked = at(f, guard);
    assert!(
        sleep < turn && turn < client && client < asked,
        "after every wait"
    );
    for request in [
        "api::drafts::delete(",
        "api::drafts::update(",
        "api::drafts::create(",
    ] {
        assert!(asked < at(f, request), "asked before {request}");
    }
}

/// A drafts list is read only with the window's account's sign-in, and
/// taken in only if that account is still the one signed in when it comes.
#[test]
fn a_drafts_list_is_read_and_taken_in_only_for_the_windows_account() {
    let f = body(
        "pub(super) fn sync_roamed_drafts(",
        "pub fn resolve_draft_conflict(",
    );
    assert!(
        at(f, "let reader = my_mri()") < at(f, "runtime().spawn("),
        "the reader is the window's account"
    );
    let read = "draft_roams_as(client.identity(), &reader, drafts_sealed())";
    assert!(
        f.contains(read) && at(f, "TeamsClient::new().await?") < at(f, read),
        "read only with the window's account's sign-in"
    );
    assert!(
        at(f, read) < at(f, "api::drafts::page("),
        "asked before it's read"
    );
    let taken = "if drafts_list_still_ours(&reader, drafts_sealed()) {";
    assert!(
        at(f, "qt.queue(") < at(f, taken),
        "asked again, by the sign-in stored now, before it's taken in"
    );
    assert_eq!(
        f.matches("apply_roamed(").count(),
        1,
        "taken in at one place"
    );
    assert!(
        at(f, taken) < at(f, "this.apply_roamed(&page)"),
        "taken in only after it"
    );
}

/// A stand-in chat service with one scheduled message in its drafts list.
fn with_a_list() -> MockServer {
    let server = MockServer::start();
    server.json(
        "GET",
        "https://amer.ng.msg.teams.microsoft.com/v1/users/ME/drafts",
        200,
        json!({ "drafts": [{
            "id": "7", "content": "<p>at nine</p>", "draftType": "ScheduledDraft",
        }] }),
    );
    server
}

fn signed_in(me: AccountIdentity) -> teams_cli::config::Config {
    let mut c = signed_in_config();
    c.set_identity(me);
    c
}

/// The account a list read now is for, as load_scheduled_for takes it.
async fn reader_of_a_list() -> String {
    let (client, page) = chat_logic::scheduled_page()
        .await
        .expect("the list is read");
    assert_eq!(page["drafts"][0]["id"], "7");
    client.self_mri().unwrap_or_default()
}

/// A drafts list is used only for the account it was asked for with
/// (TASK-1327): not once another one has signed in, or nobody is, by the
/// time it comes, nor while the drafts are sealed.
#[tokio::test]
async fn a_drafts_list_is_used_only_for_the_account_it_was_read_for() {
    let server = with_a_list();
    server.sign_in_with(signed_in(work(A)));
    let reader = reader_of_a_list().await;
    assert_eq!(reader, format!("8:orgid:{A}"), "the request's own account");
    assert!(drafts_list_still_ours(&reader, false), "A still signed in");
    assert!(!drafts_list_still_ours(&reader, true), "sealed");

    server.sign_in_with(signed_in(work(B)));
    assert!(
        !drafts_list_still_ours(&reader, false),
        "B signed in meanwhile"
    );
    server.sign_in_with(teams_cli::config::Config::default());
    assert!(
        !drafts_list_still_ours(&reader, false),
        "signed out meanwhile"
    );
    server.sign_in_with(signed_in(work(A)));
    assert!(drafts_list_still_ours(&reader, false), "A again");
}

/// A chat of the kept list can be open before the window knows its account
/// (my_mri): its scheduled messages come all the same (TASK-1327).
#[tokio::test]
async fn a_list_read_before_the_window_knows_its_account_is_used() {
    let server = with_a_list();
    server.sign_in_with(signed_in(work(A)));
    assert_eq!(my_mri(), None, "no overview yet");
    assert!(drafts_list_still_ours(&reader_of_a_list().await, false));
}

/// A personal account is told by its cid while its Skype ID isn't known,
/// also when that comes while the list is on its way.
#[tokio::test]
async fn a_personal_accounts_list_is_used_before_and_after_its_skype_id_is_known() {
    let server = with_a_list();
    let early = AccountIdentity {
        kind: AccountKind::Personal,
        mri: "8:live:.cid.ca2738c364862c6".into(),
        object_id: "00000000-0000-0000-0ca2-738c364862c6".into(),
        tenant_id: None,
        display_name: None,
        upn: None,
    };
    server.sign_in_with(signed_in(early.clone()));
    let reader = reader_of_a_list().await;
    assert!(drafts_list_still_ours(&reader, false), "still early");
    server.sign_in_with(signed_in(early.with_skype_id("live:pat")));
    assert!(drafts_list_still_ours(&reader, false), "told meanwhile");
}

/// The scheduled messages' reader asks on the Qt thread, before anything is
/// done with the list, and again after the wait for its texts in the app's
/// language; nothing else in this file reads a list but sync_roamed_drafts
/// (above). What is kept here is touched only while the drafts aren't sealed
/// too: its kept cancels are judged by the list, and another account's would
/// look gone. The rows need the account alone: a chat opened while the
/// window isn't told its account yet is sealed, and no list is read when
/// the seal goes.
#[test]
fn the_scheduled_messages_reader_asks_whose_list_it_is() {
    let f = body(
        "    fn load_scheduled_for(mut self",
        "pub(super) fn return_gone_scheduled_edits(",
    );
    let asks = "if !drafts_list_still_ours(&reader, false) {";
    let asked: Vec<usize> = f.match_indices(asks).map(|(i, _)| i).collect();
    assert_eq!(asked.len(), 2, "both times it shows them");
    let reader = at(f, "let reader = client.self_mri()");
    // (Maybe as kept for the chats' opens, by the same account; TASK-1099.)
    let read = "for_open(asked, chat_logic::scheduled_page()).await";
    assert!(at(f, read) < reader && reader < asked[0]);
    let unsealed = at(f, "                if !drafts_sealed() {\n");
    let shown = unsealed + at(&f[unsealed..], "\n                }\n");
    assert!(asked[0] < unsealed);
    for kept in [
        "apply_roamed(&page)",
        "return_gone_scheduled_edits(&page)",
        "forget_cancelled(&page,",
        "resume_cancels(&page)",
    ] {
        let used = at(f, kept);
        assert!(unsealed < used && used < shown, "{kept} only unsealed");
        assert_eq!(f.matches(kept).count(), 1);
    }
    for row in [
        "on_its_way::listed(read.mark);",
        "scheduled_stale = false",
        "show_window_scheduled(&list)",
        "show_chat_scheduled(id, &list)",
    ] {
        assert!(shown < at(f, row), "{row} sealed or not");
    }
    let waited = at(f, "localize_scheduled(&client, &mut list).await");
    assert!(waited < asked[1], "asked again after the wait");
    let again = &f[asked[1]..];
    at(again, "show_window_scheduled(&list)");
    at(again, "show_chat_scheduled(&id, &list)");
    assert_eq!(f[waited..asked[1]].matches("show_").count(), 0);
    let src = include_str!("backend_chat.rs");
    assert_eq!(src.matches("scheduled_page()").count(), 1);
    assert_eq!(src.matches("api::drafts::page(").count(), 1);
}

/// A save holds the drafts lists back from before its wait until its answer
/// is in the chat's draft, failed or not, and what it deletes is known from
/// its turn on; the lists are read through that alone (TASK-1381).
#[test]
fn a_save_holds_the_lists_back_until_its_answer_is_in() {
    let f = body("pub(super) fn roam_draft(", "pub(super) fn apply_roamed(");
    let steps = [
        "slot.begin()",
        "runtime().spawn(",
        "busy.lock().await",
        "s.turn(form.is_some())",
        "TeamsClient::new().await?",
        "api::drafts::create(",
        "slot.saved(&chat, &writer, id.as_deref(), ",
        "r.synced = synced;",
        "slot.answered(generation)",
    ];
    for pair in steps.windows(2) {
        assert!(
            at(f, pair[0]) < at(f, pair[1]),
            "{} before {}",
            pair[0],
            pair[1]
        );
    }
    let read = body(
        "pub(super) fn apply_roamed(",
        "pub(super) fn sync_roamed_drafts(",
    );
    assert!(read.contains("drafts_read(page, &roam_slots().lock().unwrap())"));
    assert!(!read.contains("roamed_from("), "nowhere past it");
    // A conflict's draft deleted from here, back only if that fails.
    let f = body("pub fn resolve_draft_conflict(", "pub fn send_refusal(");
    assert!(
        at(f, ".discard(&id, false);") < at(f, "runtime().spawn(")
            && at(f, "Err(e) =>") < at(f, "slot.discard(&id, true)")
    );
}

/// What is sent is kept to be deleted before anything waits, as of then, and
/// until the answer; every list decides about it, before that list is taken
/// in, and has it deleted only with its own account's sign-in (TASK-1381).
#[test]
fn a_sent_draft_is_kept_from_the_send_and_deleted_after_a_start() {
    let f = body("pub(super) fn roam_draft(", "pub(super) fn apply_roamed(");
    let steps = [
        "let now = teams_cli::clock::now_ms();",
        "slot.sent = form.is_none().then_some(now);",
        "slot.keep_delete(&chat, &writer)",
        "slot.begin()",
        "runtime().spawn(",
        "s.turn(form.is_some())",
        "api::drafts::delete(",
        "api::drafts::create(",
        "slot.saved(&chat, &writer, id.as_deref(), ",
    ];
    for pair in steps.windows(2) {
        assert!(at(f, pair[0]) < at(f, pair[1]), "{pair:?}");
    }
    let read = body(
        "pub(super) fn apply_roamed(",
        "pub(super) fn sync_roamed_drafts(",
    );
    assert!(at(read, "resume_draft_deletes(page);") < at(read, "drafts_read(page"));
    let resume = body("fn resume_draft_deletes(", "pub fn send_refusal(");
    let steps = [
        "self.as_mut().drafts_mut();",
        "deletes_by_list(kept(), &list, &mut roam_slots().lock().unwrap());",
        "runtime().spawn(",
        "busy.lock().await",
        "TeamsClient::new().await?",
        "draft_roams_as(client.identity(), &k.account, drafts_sealed())",
        "still_to_delete(&k, &kept(), &roam_slots().lock().unwrap());",
        "if ours {",
        "api::drafts::delete(&client, &k.id)",
        "slot.deleted(&k.id, matches!(result, Ok(true)))",
    ];
    for pair in steps.windows(2) {
        assert!(at(resume, pair[0]) < at(resume, pair[1]), "{pair:?}");
    }
    let backend = include_str!("backend.rs");
    at(
        backend,
        "const DRAFT_DELETES_STEM: StateFile = StateFile::DraftDeletes;",
    );
    assert!(teams_cli::profile_state::File::DraftDeletes.removed_at_sign_out());
}
