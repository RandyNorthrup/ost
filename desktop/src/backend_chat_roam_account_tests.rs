// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Roamed drafts go and come only with their own account's sign-in
//! (TASK-1153): between another account's sign-in and the restart, none of
//! the account before's drafts is sent, changed or deleted with the new
//! account's tokens, and a drafts list read for it isn't taken in for the
//! next.

use super::draft_roams_as;
use teams_cli::identity::{AccountIdentity, AccountKind};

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
    let taken = "if draft_roams_as(signed, &reader, drafts_sealed()) {";
    assert!(
        f.contains(taken)
            && at(f, "Config::load()") < at(f, "let signed = stored")
            && at(f, "let signed = stored") < at(f, taken),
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
    let stems = &backend[at(backend, "const PROFILE_STATE_STEMS")..];
    assert!(at(stems, "DRAFT_DELETES_STEM,") < at(stems, "];"));
}
