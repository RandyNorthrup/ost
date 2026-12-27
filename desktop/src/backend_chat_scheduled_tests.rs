// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Scheduled messages' list and cancels (TASK-1178): a message still waiting
//! never looks gone. The list shown stays until the service answers, a read
//! that fails keeps it (marked as maybe out of date), another chat's never
//! shows; a cancel goes through a hold as Teams' does, kept per profile and
//! account, its row saying what it came to.

use super::super::chat_logic;
use crate::scheduled_cancels as cancels;
use serde_json::Value;
use teams_cli::api::{messages::MessageView, scheduled::Scheduled};

fn scheduled(id: &str, conversation: &str) -> Scheduled {
    Scheduled {
        id: id.into(),
        conversation: conversation.into(),
        send_at_ms: 1_798_300_800_000,
        message: MessageView::default(),
    }
}

fn rows(json: &str) -> Vec<Value> {
    serde_json::from_str(json).unwrap()
}

#[test]
fn rows_say_what_their_cancel_came_to_and_a_failed_read() {
    let _one = crate::user_actions::TEST_LOCK.blocking_lock();
    cancels::reset_for_test(None);
    let list = [
        scheduled("1", "19:a@thread.v2"),
        scheduled("2", "19:b@thread.v2"),
    ];
    let shown = rows(&chat_logic::scheduled_json(
        &list,
        Some("19:a@thread.v2"),
        &[],
        false,
    ));
    assert_eq!(shown.len(), 1);
    assert_eq!(shown[0]["id"], "1");
    assert!(shown[0].get("cancel").is_none() && shown[0].get("stale").is_none());

    // A read that failed: the same rows, said to be maybe out of date.
    let json = chat_logic::scheduled_json(&list, Some("19:a@thread.v2"), &[], false);
    let stale = rows(&chat_logic::redecorated(
        &json,
        Some("19:a@thread.v2"),
        &[],
        true,
    ));
    assert_eq!(stale.len(), 1);
    assert_eq!(stale[0]["stale"], true);

    // A cancel on its way, then sent first: its row stays in its chat.
    cancels::add(cancels::Pending {
        id: "1".into(),
        conversation: "19:a@thread.v2".into(),
        send_at_ms: 1_798_300_800_000,
        account: "8:orgid:me".into(),
        row: shown[0].clone(),
        edit: None,
    });
    let json = chat_logic::redecorated(&json, Some("19:a@thread.v2"), &[], false);
    assert_eq!(rows(&json)[0]["cancel"], "cancelling");
    cancels::settle("1", Some(cancels::State::SentFirst));
    let after = rows(&chat_logic::scheduled_json(
        &[],
        Some("19:a@thread.v2"),
        &[],
        false,
    ));
    assert_eq!(after.len(), 1);
    assert_eq!(after[0]["cancel"], "sent");
    // (Redrawn again, it's still there once, never twice.)
    let again = rows(&chat_logic::redecorated(
        &serde_json::to_string(&after).unwrap(),
        Some("19:a@thread.v2"),
        &[],
        false,
    ));
    assert_eq!(again.len(), 1);
    assert!(
        rows(&chat_logic::scheduled_json(
            &[],
            Some("19:b@thread.v2"),
            &[],
            false
        ))
        .is_empty()
    );
    assert!(cancels::dismiss("1"));
    assert!(
        rows(&chat_logic::scheduled_json(
            &[],
            Some("19:a@thread.v2"),
            &[],
            false
        ))
        .is_empty()
    );
    cancels::reset_for_test(None);
}

fn body<'a>(src: &'a str, start: &str) -> &'a str {
    let at = src.find(start).unwrap_or_else(|| panic!("no {start}"));
    let rest = &src[at..];
    let end = rest[1..]
        .find("\n    pub fn ")
        .or_else(|| rest[1..].find("\n    fn "))
        .map_or(rest.len(), |e| e + 1);
    let next_pub = rest[1..]
        .find("\n    pub(super) fn ")
        .map_or(rest.len(), |e| e + 1);
    &rest[..end.min(next_pub)]
}

// The chat's list isn't emptied before the service answers: only another
// chat's goes at once; a failed read keeps it and marks it; a cancel goes
// through the hold-waiting cancel, never the bare one, and kept cancels are
// looked at against the whole list, before it's narrowed to the chat.
#[test]
fn the_list_stays_until_answered_and_a_cancel_waits_out_a_hold() {
    let src = include_str!("backend_chat.rs");
    let load = body(src, "    pub(super) fn load_scheduled(mut self");
    assert!(
        load.contains("if self.rust().scheduled_chat != chat {"),
        "{load}"
    );
    let select_clear = src
        .match_indices("set_scheduled_json(QString::from(\"[]\"))")
        .count();
    assert_eq!(select_clear, 2);
    assert_eq!(
        src.matches("if self.rust().scheduled_chat != id {").count(),
        1
    );
    let read = body(src, "    fn load_scheduled_for(mut self");
    let failed = read.find("scheduled messages unavailable").unwrap();
    assert!(read[failed..].contains("scheduled_stale = true"));
    assert!(read[failed..].contains("redecorate_scheduled()"));
    let resumed = read.find("resume_cancels(&page)").unwrap();
    assert!(resumed < read.find("list.retain(").unwrap());
    let run = body(src, "    fn run_cancel(self");
    assert!(run.contains("api::scheduled::cancel_waiting("), "{run}");
    // (In the one runner of what is kept, TASK-1204, whose wait ends when
    // the cancel's account is no longer signed in.)
    assert!(run.contains("crate::user_actions::run_cancel(account, id,"));
    assert!(run.contains("let still = crate::user_actions::still_in(account);"));
    assert!(!src.contains("api::scheduled::cancel(&client"));
    // An unsaved edit of the message (TASK-1001's) waits with the cancel,
    // out of the kept edits, and every answer goes through `answer` (back
    // if the cancel failed for good, else forgotten).
    let click = body(src, "    pub fn cancel_scheduled(");
    assert!(
        click.contains("edit: crate::edit_drafts::take_scheduled("),
        "{click}"
    );
    assert!(!click.contains("drop_scheduled("));
    assert!(
        run.contains("answer(&p.id, Some(State::Failed), edit_session)"),
        "{run}"
    );
    assert!(!run.contains("settle("));
    let resume = body(src, "    fn resume_cancels(");
    assert!(!resume.contains("scheduled_cancels::settle("), "{resume}");
    let backend = include_str!("backend.rs");
    let function = |sig: &str| {
        let at = backend.find(sig).unwrap_or_else(|| panic!("{sig}"));
        &backend[at..at + backend[at..].find("\n}\n").unwrap()]
    };
    assert!(function("fn forget_what_is_held(").contains("crate::scheduled_cancels::clear();"));
    // (A sign-out and another account in its place: the one list, TASK-0967.)
    for way in [
        "pub(crate) fn forget_signed_out_account_state(",
        "pub(crate) fn forget_another_accounts_state(",
    ] {
        assert!(
            function(way).contains("forget_what_is_held(outbox());"),
            "{way}"
        );
    }
    // (And a sign-out made elsewhere, at the next start: what it kept on disk.)
    for kept in [
        "crate::timeline_cache::clear();",
        "forget_kept_listings_everywhere();",
        "remove_profile_state_files();",
    ] {
        assert!(
            function("pub fn wipe_web_storage_if_signed_out(").contains(kept),
            "{kept}"
        );
    }
    // (Another account's state files go at its sign-in here, this too:
    // the engine's one list, which removes this file, TASK-1222.)
    assert!(
        backend.contains("pub(crate) const CANCELS_STEM: StateFile = StateFile::ScheduledCancels;")
    );
    assert!(teams_cli::profile_state::File::ScheduledCancels.removed_at_sign_out());
}

// The kept cancels are read before a list read starts, so their rows say
// "Cancelling…" from the first list, also one whose read fails; a deleted
// message's row goes by a read started after its DELETE's answer. A cancel
// has one worker; each try takes its client from cancel_client, whose account
// check reads the client's own sign-in; a wait a new session stopped is
// judged back on the Qt thread by the sign-in's own account; a resume is once
// per session, by that account, past a worker still on its way (TASK-1178).
#[test]
fn kept_cancels_show_from_the_first_list_and_a_renewal_sends_them_again() {
    let src = include_str!("backend_chat.rs");
    let read = body(src, "    fn load_scheduled_for(mut self");
    let found = |s: &str, what: &str| s.find(what).unwrap_or_else(|| panic!("no {what} in:\n{s}"));
    let spawned = found(read, "runtime().spawn(");
    assert!(
        found(
            read,
            "crate::scheduled_cancels::open(state_file(USER_ACTIONS_STEM));"
        ) < spawned,
        "{read}"
    );
    assert!(
        found(read, "let started = crate::scheduled_cancels::tick();") < spawned,
        "{read}"
    );
    assert!(
        found(read, "scheduled_cancels::forget_cancelled(") < found(read, "list.retain("),
        "{read}"
    );
    let run = body(src, "    fn run_cancel(self");
    for line in [
        "if !crate::scheduled_cancels::start_running(&p.id) {",
        "let renew = move || cancel_client(account);",
        "this.restart_stopped_cancel(p)",
        "crate::scheduled_cancels::stop_running(&p.id);",
        "answer(&p.id, Some(cancelled_now()), edit_session)",
    ] {
        assert!(run.contains(line), "no {line} in:\n{run}");
    }
    let restart = body(src, "    fn restart_stopped_cancel(");
    for line in [
        "stop_running(&p.id);",
        "let me = signed_in_account();",
        "when_stopped(cancelling(&p.id), me.as_deref(), &p.account)",
        "Stopped::Again => self.run_cancel(p, false)",
        "Stopped::Later => self.as_mut().rust_mut().cancels_resumed = None",
    ] {
        assert!(restart.contains(line), "no {line} in:\n{restart}");
    }
    let resume = body(src, "    fn resume_cancels(");
    for line in [
        "if self.rust().cancels_resumed == Some(session) {",
        "let Some(account) = signed_in_account() else {",
        "if crate::scheduled_cancels::running(&p.id) {",
    ] {
        assert!(resume.contains(line), "no {line} in:\n{resume}");
    }
    assert!(!resume.contains("my_mri()"), "{resume}");
    let click = body(src, "    pub fn cancel_scheduled(");
    assert!(click.contains("signed_in_account()"), "{click}");
    let backend = include_str!("backend.rs");
    let at = found(backend, "pub(crate) async fn cancel_client(");
    let client = &backend[at..at + backend[at..].find("\n}\n").unwrap()];
    let built = found(client, "let client = TeamsClient::new().await?;");
    assert!(built < found(client, ".self_mri()"), "{client}");
    assert!(client.contains("user_action::Stopped"), "{client}");
}

/// Another account's sign-in, its Skype token "other-skype".
fn other_account() -> teams_cli::config::Config {
    use teams_cli::identity::AccountIdentity;
    let mut c = teams_cli::test_support::signed_in_config();
    c.set_identity(AccountIdentity::work(
        "99999999-8888-7777-6666-555555555555",
        Some(teams_cli::test_support::TENANT.into()),
        Some("Other User".into()),
        Some("other.user@example.test".into()),
    ));
    c.set_skype_token("other-skype".into(), Some(3600));
    c
}

// Another account signs in while a cancel waits out a hold: the try after the
// wait takes the stored sign-in (cancel_client, the cancel's `renew`), finds
// its account isn't the cancel's and sends nothing, not even once with the
// other account's token; the cancel's own sign-in stored gives a client with
// its own token (TASK-1178).
#[tokio::test]
async fn a_cancel_never_goes_with_another_accounts_sign_in() {
    use teams_cli::api::client::{chat_gate, user_action};
    use teams_cli::test_support::{MockServer, Reply, signed_in_config};
    let server = MockServer::start();
    let a = signed_in_config();
    let me = a.self_mri().unwrap().to_ascii_lowercase();
    let b = other_account();
    let client = server.sign_in_with(a);
    // The cancel's own sign-in stored: a client with its token.
    let mine = crate::backend::cancel_client(&me).await.unwrap();
    assert_eq!(mine.skype_token_value().unwrap(), "test-skype");
    // B signs in during the hold, right before the try after it.
    let id = "1798000011788";
    let url = format!("https://amer.ng.msg.teams.microsoft.com/v1/users/ME/drafts/{id}");
    server.on("DELETE", &url, |_| Reply::status(200));
    chat_gate::note(&url, 429, Some(std::time::Duration::from_secs(3)));
    let (srv, other, account) = (&server, &b, me.as_str());
    let renew = move || {
        let _ = srv.sign_in_with(other.clone());
        crate::backend::cancel_client(account)
    };
    let later = teams_cli::clock::now_ms() + 3_600_000;
    let r = teams_cli::api::scheduled::cancel_waiting(&client, renew, id, later, || true).await;
    assert!(
        server.requests_to(&url).is_empty(),
        "a DELETE went with the other account's sign-in: {r:?}"
    );
    assert!(r.as_ref().err().is_some_and(user_action::stopped), "{r:?}");
    tokio::time::sleep(chat_gate::remaining(&url)).await;
    chat_gate::note(&url, 200, None);
}

// A message is scheduled as the account it was written in, with that
// account's sign-in as it is when it goes: the token it began with run out
// and renewed meanwhile, with the new one; another account's stored by then,
// not at all. An edit of a scheduled one takes its sign-in the same way
// (TASK-1002).
#[tokio::test]
async fn a_message_is_scheduled_only_with_its_own_accounts_sign_in() {
    use teams_cli::api::client::user_action;
    use teams_cli::test_support::{MockServer, signed_in_config};
    let drafts = "https://amer.ng.msg.teams.microsoft.com/v1/users/ME/drafts";
    let server = MockServer::start();
    let made = serde_json::json!({ "id": "1798000011789" });
    server.json("POST", drafts, 201, made);
    let mut run_out = signed_in_config();
    run_out.set_skype_token("run-out".into(), Some(0));
    let client = server.sign_in_with(run_out);
    let o = super::new_outgoing(
        &cxx_qt_lib::QString::default(),
        "19:renewed-1002@thread.v2",
        "19:renewed-1002@thread.v2".into(),
        "<p>at two</p>".into(),
        String::new(),
        None,
        String::new(),
    );
    let later = teams_cli::clock::now_ms() + 3_600_000;
    let _ = server.sign_in_with(signed_in_config());
    let id = super::schedule_as(&client, &o, later).await.unwrap();
    assert_eq!(id, "1798000011789");
    let sent = server.requests_to(drafts);
    assert_eq!(sent.len(), 1);
    assert_eq!(
        sent[0].header("authentication"),
        Some("skypetoken=test-skype")
    );
    let _ = server.sign_in_with(other_account());
    let r = super::schedule_as(&client, &o, later).await;
    assert!(r.as_ref().err().is_some_and(user_action::stopped), "{r:?}");
    assert_eq!(server.requests_to(drafts).len(), 1, "nothing more went");

    let edit = body(
        include_str!("backend_chat.rs"),
        "    pub fn edit_scheduled(",
    );
    let renew = edit.find("let renew = move || cancel_client(account);");
    let put = edit.find("api::scheduled::edit_draft(");
    assert!(renew.is_some() && renew < put, "{edit}");
}
