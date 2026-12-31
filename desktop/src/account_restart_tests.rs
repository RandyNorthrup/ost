// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

use super::*;
use teams_cli::identity::AccountIdentity;

/// The statics are the process's: the tests that change them take turns.
static TURN: Mutex<()> = Mutex::new(());

/// An unsigned JWT with `claims` (the identity code reads claims only).
fn jwt(claims: &str) -> String {
    fn b64(bytes: &[u8]) -> String {
        const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
        let mut out = String::new();
        for c in bytes.chunks(3) {
            let n = c
                .iter()
                .enumerate()
                .fold(0u32, |n, (i, b)| n | (u32::from(*b) << (16 - 8 * i)));
            for i in 0..=c.len() {
                out.push(char::from(A[((n >> (18 - 6 * i)) & 63) as usize]));
            }
        }
        out
    }
    format!(
        "{}.{}.sig",
        b64(br#"{"alg":"none"}"#),
        b64(claims.as_bytes())
    )
}

const A_OID: &str = "0a0a0a0a-0000-4000-8000-00000000000a";
const B_OID: &str = "0b0b0b0b-0000-4000-8000-00000000000b";
const HOME: &str = "11111111-1111-4111-8111-111111111111";
const RESOURCE: &str = "22222222-2222-4222-8222-222222222222";

/// A work (or guest) sign-in's object ID, as config's `object_id` gives it.
fn work(claims: &str) -> Option<String> {
    AccountIdentity::from_work_token(&jwt(claims)).map(|i| i.object_id)
}

#[test]
fn the_same_account_signing_in_again_is_known_and_the_same_on_both_sides() {
    // (account, its first sign-in, its sign-in again)
    let personal = |exp: u32| {
        AccountIdentity::from_personal_id_token(&jwt(&format!(
            r#"{{"oid":"00000000-0000-0000-0ca2-738c364862c6","name":"P","preferred_username":"p@outlook.com","exp":{exp}}}"#
        )))
        .unwrap()
    };
    let rows = [
        (
            "work",
            work(&format!(
                r#"{{"oid":"{A_OID}","tid":"{HOME}","upn":"a@x.example","exp":1}}"#
            )),
            work(&format!(
                r#"{{"oid":"{A_OID}","tid":"{HOME}","upn":"a@x.example","name":"A again","exp":2}}"#
            )),
        ),
        (
            "work, its oid in capitals",
            work(&format!(r#"{{"oid":"{A_OID}","tid":"{HOME}"}}"#)),
            work(&format!(
                r#"{{"oid":"{}","tid":"{HOME}"}}"#,
                A_OID.to_ascii_uppercase()
            )),
        ),
        (
            // A guest's token is the resource tenant's: its oid there.
            "guest",
            work(&format!(
                r#"{{"oid":"{A_OID}","tid":"{RESOURCE}","idp":"https://sts.windows.net/{HOME}/","unique_name":"live.com#a@x.example","exp":1}}"#
            )),
            work(&format!(
                r#"{{"oid":"{A_OID}","tid":"{RESOURCE}","idp":"https://sts.windows.net/{HOME}/","unique_name":"live.com#a@x.example","exp":2}}"#
            )),
        ),
        (
            "personal",
            Some(personal(1).object_id),
            Some(personal(2).object_id),
        ),
        (
            // Its Skype token's id (an old Skype name) changes the MRI, not
            // the account.
            "personal, with its Skype name",
            Some(personal(1).object_id),
            Some(personal(2).with_skype_id("live:oldname").object_id),
        ),
    ];
    for (what, first, again) in &rows {
        assert!(
            first.is_some() && again.is_some(),
            "{what}: known on both sides"
        );
        let mut shown = Some(first.clone());
        // (as load_begins keeps it)
        if let Some(Some(o)) = &mut shown {
            *o = o.to_ascii_lowercase();
        }
        assert!(
            !restart_for(shown.as_ref().map(|p| p.as_deref()), again.as_deref()),
            "{what}: the same account never restarts"
        );
    }
    // Why the object ID and not the MRI: the personal row's MRI changes,
    // and compared, it would restart the same person.
    let (mri, mri_again) = (
        personal(1).mri,
        personal(2).with_skype_id("live:oldname").mri,
    );
    assert!(restart_for(
        Some(Some(mri.as_str())),
        Some(mri_again.as_str())
    ));
    assert_ne!(
        personal(1).mri,
        personal(2).with_skype_id("live:oldname").mri
    );
}

/// (what, the account the window was loaded for, the one signing in, a
/// restart)
type RestartRow<'a> = (&'a str, Option<Option<&'a str>>, Option<&'a str>, bool);

#[test]
fn another_or_an_unknown_account_restarts_and_nothing_before_a_load() {
    let a = work(&format!(r#"{{"oid":"{A_OID}","tid":"{HOME}"}}"#));
    let b = work(&format!(r#"{{"oid":"{B_OID}","tid":"{HOME}"}}"#));
    // A work token without an object ID that is a GUID: not known.
    let unknown = work(&format!(r#"{{"oid":"not-a-guid","tid":"{HOME}"}}"#));
    assert_eq!(unknown, None);
    let guest_home = work(&format!(r#"{{"oid":"{B_OID}","tid":"{HOME}"}}"#));
    let guest_there = work(&format!(r#"{{"oid":"{A_OID}","tid":"{RESOURCE}"}}"#));
    let rows: [RestartRow; 8] = [
        (
            "nothing loaded yet, another account",
            None,
            b.as_deref(),
            false,
        ),
        ("nothing loaded yet, unknown", None, None, false),
        ("A, then B", Some(a.as_deref()), b.as_deref(), true),
        ("A, then unknown", Some(a.as_deref()), None, true),
        ("unknown, then A", Some(None), a.as_deref(), true),
        ("unknown, then unknown", Some(None), None, true),
        (
            "a guest there, then its home account",
            Some(guest_there.as_deref()),
            guest_home.as_deref(),
            true,
        ),
        ("A, then A", Some(a.as_deref()), a.as_deref(), false),
    ];
    for (row, shown, now, restarts) in rows {
        assert_eq!(restart_for(shown, now), restarts, "{row}");
    }
}

/// An urgent message's reminders come from a timer, not over the socket
/// (TASK-1069): a refusal, which keeps the tokens until its restart, ends
/// them too, and so does the sign-in's end.
#[test]
fn a_refused_accounts_urgent_reminders_end_before_its_restart() {
    let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    PUSHES_DROPPED.store(false, Ordering::SeqCst);
    let sign_in = teams_cli::auth::sign_in();
    assert!(still_notifies(sign_in), "signed in");
    assert!(!still_notifies(sign_in.wrapping_sub(1)), "an earlier one's");
    drop_pushes();
    assert_eq!(teams_cli::auth::sign_in(), sign_in, "its tokens are there");
    assert!(!still_notifies(sign_in), "refused");
    PUSHES_DROPPED.store(false, Ordering::SeqCst);
    // The reminders ask it, on the Qt thread, before they notify.
    let src = include_str!("backend_chat.rs");
    let at = src.find("fn schedule_urgent_repeats(").unwrap();
    let body = &src[at..at + src[at..].find("\n}\n").unwrap()];
    let asked = body
        .find("let due = crate::account_restart::still_notifies(sign_in)\n                    && urgent_reminder_due(")
        .expect("asked first");
    let notified = body.find(".maybe_notify(again,").expect("the reminder");
    assert!(body[asked..notified].contains("if due {"), "{body}");
}

#[test]
fn a_policy_refusal_drops_the_sockets_pushes_until_the_same_account_signs_in() {
    let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    pin::forget_for_tests();
    assert_eq!(
        load_begins(Some(&A_OID.to_ascii_uppercase()), 1),
        LoadBegins::Go
    );
    PUSHES_DROPPED.store(false, Ordering::SeqCst);
    assert!(!pushes_dropped());
    // Refused by the organization's policy: nobody is signed in.
    drop_pushes();
    assert!(pushes_dropped(), "dropped from the refusal");
    // Another account: OST restarts, and they stay dropped until it does.
    assert_eq!(after_sign_in(Some(B_OID), 1), AfterSignIn::Restart);
    assert!(pushes_dropped(), "still dropped while it restarts");
    // The same account again: they flow again, no restart, and the outbox
    // the dropped connects would have replayed is replayed (resumed).
    assert_eq!(
        after_sign_in(Some(A_OID), 1),
        AfterSignIn::Go { resumed: true }
    );
    assert!(!pushes_dropped(), "the same account's pushes flow again");
    // A sign-in with nothing dropped (an ended session renewed): as before.
    assert_eq!(
        after_sign_in(Some(A_OID), 1),
        AfterSignIn::Go { resumed: false }
    );
    pin::forget_for_tests();
}

#[test]
fn while_dropped_only_the_calls_we_have_go_on() {
    // (dropped, a call's event, a new call, a call we have) -> taken
    let rows = [
        (
            "a refusal with a call: a new call's invitation",
            (true, true, true, true),
            false,
        ),
        (
            "a refusal with a call (on, held, waiting, answering): its events",
            (true, true, false, true),
            true,
        ),
        (
            "a refusal without a call: no ring",
            (true, true, true, false),
            false,
        ),
        (
            "a refusal without a call: no call's event",
            (true, true, false, false),
            false,
        ),
        (
            "a refusal with a call: a chat push",
            (true, false, false, true),
            false,
        ),
        (
            "a refusal without a call: no chat push",
            (true, false, false, false),
            false,
        ),
        // An ended session drops nothing: as in 0.6.6.
        (
            "no refusal: an invitation rings",
            (false, true, true, false),
            true,
        ),
        (
            "no refusal: an invitation over a call",
            (false, true, true, true),
            true,
        ),
        (
            "no refusal: a chat push",
            (false, false, false, false),
            true,
        ),
    ];
    for (row, (dropped, is_call, new_call, have_call), taken) in rows {
        assert_eq!(
            passes(dropped, is_call, new_call, have_call),
            taken,
            "{row}"
        );
    }
}

#[test]
fn the_restart_is_once_per_process() {
    let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    RESTARTING.store(false, Ordering::SeqCst);
    assert!(begin_restart());
    assert!(restarting());
    assert!(!begin_restart(), "the second finds it under way");
    RESTARTING.store(false, Ordering::SeqCst);
}

/// Where the pieces stand in the backend (the Qt side can't run here).
#[test]
fn the_restart_comes_after_the_forgetting_and_before_the_load() {
    let src = include_str!("backend_qobject.rs");
    let order = [
        "refuse_second_personal()",
        "refuse_by_policy()",
        "forget_another_accounts_state();",
        "if this.as_mut().restart_for_another_account() {",
        "show_sign_out_notices();",
        "this.as_mut().refresh();",
    ];
    // Both completions: the device's and the browser's.
    for done in [
        "tracing::info!(\"device sign-in complete\");",
        "\"browser sign-in {}\",",
    ] {
        let at = src.find(done).unwrap_or_else(|| panic!("{done}"));
        // Within this completion's own function: up to the next one in the
        // file (else a step missing here is found in the other completion).
        let end = ["\n    pub fn ", "\n    fn ", "\n    pub(super) fn "]
            .iter()
            .filter_map(|f| src[at..].find(f))
            .min()
            .unwrap_or_else(|| panic!("{done}: its function's end"));
        let own = &src[at..at + end];
        let mut from = 0;
        for step in order {
            let i = own[from..]
                .find(step)
                .unwrap_or_else(|| panic!("{done}: {step}"))
                + from;
            from = i + step.len();
        }
        let restart = own.find("restart_for_another_account()").unwrap();
        let ret = &own[restart..restart + 120];
        assert!(
            ret.contains("return;"),
            "{done}: nothing loads after a restart"
        );
    }
    assert_eq!(
        src.matches("if this.as_mut().restart_for_another_account() {")
            .count(),
        2
    );
    // The restart: once, then the restart itself; its calls end as every
    // exit's do, at the event loop's return (call_teardown_tests).
    let f = &src[src.find("fn restart_for_another_account(").unwrap()..];
    let f = &f[..f.find("\n    }\n").unwrap()];
    let once = f.find("begin_restart()").expect("once");
    let restart = f.find("RESTART.store(true").expect("restart");
    // (The sign-in's number, not the session's, which a renewal moves on.)
    let read = f.find("c.object_id()").expect("the account");
    let asked = f
        .find("after_sign_in(now.as_deref(), teams_cli::auth::sign_in())")
        .expect("asked with the sign-in, read after its account");
    assert!(read < asked && asked < once);
    let quit = f.find("quit_application()").expect("quit");
    assert!(once < restart && restart < quit);
    assert!(
        !f.contains("hang_up()"),
        "no call of its own ended here: {f}"
    );
    // The account shown: where a load begins (refresh), once the policy
    // has let it in and the views of another have gone, the sign-in stored
    // then, before anything loads; never where the push socket starts.
    let load = load_start(src);
    let policy = load.find("refuse_by_policy()").expect("the policy first");
    let views = load.find("views_of_another_go();").expect("the views");
    let read = load
        .find("teams_cli::config::Config::load()")
        .expect("the sign-in stored now");
    let noted = load
        .find("crate::account_restart::load_begins(oid.as_deref(), teams_cli::auth::sign_in())")
        .expect("its account, asked and recorded");
    // Another account stored: the state kept for the one before goes, and
    // OST restarts, nothing loaded.
    let forget = load
        .find("forget_another_accounts_state();")
        .expect("the one before's state");
    let restart = load
        .find("if self.as_mut().restart_for_another_account() {")
        .expect("the restart");
    let ret = restart + load[restart..].find("return;").expect("nothing loads");
    let loads = load
        .find("self.as_mut().set_busy(true);")
        .expect("the load");
    assert!(policy < views && views < read && read < noted);
    assert!(noted < forget && forget < restart && restart < ret && ret < loads);
    assert_eq!(
        src.matches("crate::account_restart::load_begins(").count(),
        1,
        "recorded there only"
    );
    assert!(!socket_start(src).contains("account_restart::"));
    // The policy refusal's drop.
    let push = &src[src.find("pub(super) fn start_push(").unwrap()..];
    let dropped = push
        .find("if crate::account_restart::pushes_dropped() {")
        .expect("the check");
    let closed = push.find("Err(RecvError::Closed) => return,").unwrap();
    let first_use = push.find("if ev.kind == EventKind::Connected {").unwrap();
    assert!(closed < dropped && dropped < first_use);
    let check = &push[dropped..first_use];
    assert!(
        check.contains("call_slot().lock().await.has_call()")
            && check.contains("is_new_call(&ev.json)")
            && check.contains("passes(true, is_call, new_call, have_call)"),
        "a call we have keeps its events, a new one never comes: {check}"
    );
    let fn_body = |name: &str| {
        let r = &src[src.find(name).unwrap()..];
        &r[..r.find("\n    }\n").unwrap()]
    };
    // Every refusal goes one way (TASK-1188), which drops: a call we have
    // keeps its events (passes).
    assert!(
        fn_body("pub(super) fn refused(").contains("crate::account_restart::drop_pushes();"),
        "a refusal drops"
    );
    assert!(
        fn_body("pub(super) fn refuse_by_policy(").contains("self.as_mut().refused(why);"),
        "the policy refusal is one"
    );
    assert!(
        !fn_body("pub(super) fn refuse_second_personal(").contains(".refused(")
            && !fn_body("pub(super) fn refuse_second_personal(").contains("drop_pushes"),
        "a second personal account's refusal drops nothing"
    );
    assert_eq!(
        src.matches("crate::account_restart::drop_pushes();")
            .count(),
        1
    );
    // The same account back: the outbox is replayed.
    let restart = fn_body("fn restart_for_another_account(");
    let resumed = restart.find("if resumed {").expect("on resuming");
    assert!(restart[resumed..].contains("outbox().replay();"));
    assert!(
        restart[resumed..].find("outbox().replay();") < restart[resumed..].find("return false;")
    );
}

/// The restart's process says why it asks again; nothing it starts
/// inherits the mark.
#[test]
fn the_restarts_sign_in_screen_says_why() {
    let main = include_str!("main.rs");
    let shield = main.find("    qt_env::shield();").unwrap();
    let take = main
        .find("account_restart::take_restarted_env();")
        .expect("taken");
    assert!(shield < take, "before any thread");
    let cmd = &main[main.find("fn restart_command(").unwrap()..];
    let cmd = &cmd[..cmd.find("\n}\n").unwrap()];
    assert!(cmd.contains("if let Some(restart) = account_restart::decided() {"));
    assert!(cmd.contains("cmd.env(account_restart::RESTART_ENV, restart.env_value());"));
    let src = include_str!("backend_qobject.rs");
    let start = &src[src.find("    pub fn start(").unwrap()..];
    let start = &start[..start.find("\n    }\n").unwrap()];
    let sign_in = start.rfind("self.as_mut().begin_sign_in();").unwrap();
    let why = start
        .find("if let Some(restart) = crate::account_restart::restarted() {")
        .expect("the note");
    assert!(
        sign_in < why,
        "after begin_sign_in, which clears the status"
    );
}

/// `start_push_socket`, the one place the push socket starts.
fn socket_start(src: &str) -> &str {
    let f = &src[src
        .find("\nfn start_push_socket(")
        .expect("the socket's start")..];
    &f[..f.find("\n}\n").unwrap()]
}

/// `refresh`, where a load begins: its first lines, up to the load.
fn load_start(src: &str) -> &str {
    let f = &src[src.find("    pub fn refresh(").expect("refresh")..];
    &f[..f.find("self.as_mut().set_busy(true);").expect("the load") + 40]
}

/// The account shown decides, not the push socket: a load begun for A
/// (refresh) and another account signing in restarts OST, whether the
/// socket started early with the list's load (TASK-0944), only once the
/// list was shown, or never (its policy, or a sign-in before it). Each row
/// runs the steps as the backend has them: the load records its account
/// only where refresh's source does.
#[test]
fn the_account_shown_decides_whether_the_push_socket_started_or_not() {
    let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    let src = include_str!("backend_qobject.rs");
    let records = load_start(src).contains("crate::account_restart::load_begins(");
    // (what, the account signing in after A's load began, what it does)
    let rows = [
        (
            "the push socket never started, another account signs in",
            B_OID,
            AfterSignIn::Restart,
        ),
        (
            "another account signs in between the early connect and the shown list",
            B_OID,
            AfterSignIn::Restart,
        ),
        (
            "the same account signs in again",
            A_OID,
            AfterSignIn::Go { resumed: false },
        ),
    ];
    for (row, now, does) in rows {
        pin::forget_for_tests();
        PUSHES_DROPPED.store(false, Ordering::SeqCst);
        // A load begins for A (refresh).
        if records {
            assert_eq!(load_begins(Some(A_OID), 1), LoadBegins::Go, "{row}");
        }
        assert_eq!(after_sign_in(Some(now), 1), does, "{row}");
    }
    pin::forget_for_tests();
}

/// The window's first load didn't know its account (the config unreadable
/// for a moment). Another account signs in, and a reload finds it stored
/// before its completion is handled: OST restarts there, and at the
/// completion too should that come first. Recorded as the window's own,
/// as it once was, its completion found itself, OST went on, and the push
/// socket kept the first account's. Known later in the same sign-in, it is
/// the first load's account.
#[test]
fn an_unknown_first_load_never_becomes_another_sign_ins_account() {
    let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    let recorded = pin::shown;
    let unknown_first = || {
        pin::forget_for_tests();
        PUSHES_DROPPED.store(false, Ordering::SeqCst);
        assert_eq!(load_begins(None, 7), LoadBegins::Go, "the first load");
        assert_eq!(recorded(), Some(None));
    };
    unknown_first();
    assert_eq!(
        load_begins(Some(B_OID), 8),
        LoadBegins::Restart,
        "a reload after another sign-in"
    );
    assert_eq!(recorded(), Some(None), "not the window's own");
    assert_eq!(
        after_sign_in(Some(B_OID), 8),
        AfterSignIn::Restart,
        "its completion"
    );
    // A reload that doesn't know it either, in that sign-in: not taken for
    // the first load's.
    unknown_first();
    assert_eq!(load_begins(None, 8), LoadBegins::Go);
    assert_eq!(
        load_begins(Some(B_OID), 8),
        LoadBegins::Restart,
        "unknown twice, a sign-in between"
    );
    // The same sign-in: the first load's own account.
    unknown_first();
    assert_eq!(load_begins(Some(A_OID), 7), LoadBegins::Go);
    assert_eq!(recorded(), Some(Some(A_OID.to_string())));
    assert_eq!(
        after_sign_in(Some(A_OID), 7),
        AfterSignIn::Go { resumed: false },
        "it signs in again: no restart"
    );
    pin::forget_for_tests();
}

/// The first load didn't know its account, and a browser sign-in renews
/// itself (about once a day), which makes a new session of the same
/// sign-in: neither a reload nor the renewal's completion restarts OST
/// (TASK-1357). Another sign-in in between still does, at both.
#[test]
fn a_renewal_after_an_unknown_first_load_is_no_other_sign_in() {
    let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    let server = teams_cli::test_support::MockServer::start();
    let recorded = pin::shown;
    let unknown_first = || {
        pin::forget_for_tests();
        PUSHES_DROPPED.store(false, Ordering::SeqCst);
        let begins = load_begins(None, teams_cli::auth::sign_in());
        assert_eq!(begins, LoadBegins::Go, "the first load");
        teams_cli::auth::session()
    };
    let session = unknown_first();
    server.renew_sign_in();
    assert_ne!(teams_cli::auth::session(), session, "a new session");
    // The renewal's completion, then the load after it.
    let sign_in = teams_cli::auth::sign_in();
    assert_eq!(
        after_sign_in(Some(A_OID), sign_in),
        AfterSignIn::Go { resumed: false },
        "the renewal's completion"
    );
    assert_eq!(recorded(), Some(None), "recorded by a load only");
    assert_eq!(
        load_begins(Some(A_OID), sign_in),
        LoadBegins::Go,
        "a load after the renewal"
    );
    assert_eq!(recorded(), Some(Some(A_OID.to_string())));
    // The account still not known at the completion: nothing says whose.
    unknown_first();
    server.renew_sign_in();
    let sign_in = teams_cli::auth::sign_in();
    assert_eq!(after_sign_in(None, sign_in), AfterSignIn::Restart);
    assert_eq!(after_sign_in(Some(" "), sign_in), AfterSignIn::Restart);
    // Signed out and in again, or in as another: a new sign-in.
    unknown_first();
    server.sign_out();
    let sign_in = teams_cli::auth::sign_in();
    assert_eq!(
        after_sign_in(Some(B_OID), sign_in),
        AfterSignIn::Restart,
        "another sign-in's completion"
    );
    assert_eq!(
        load_begins(Some(B_OID), sign_in),
        LoadBegins::Restart,
        "a load after another sign-in"
    );
    pin::forget_for_tests();
}

/// A load asks before it records (refresh's load_begins): a reload with
/// another account stored than the one the window was loaded for (its
/// sign-in stored before the completion was handled, or by another process
/// in this profile) restarts OST and records nothing; one that can't read
/// the account keeps the record, so the completion still restarts; the
/// same account loads. The start's first load records and never restarts.
#[test]
fn a_reload_with_another_account_stored_restarts_and_an_unknown_one_keeps_the_record() {
    let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    let fresh = || {
        pin::forget_for_tests();
        PUSHES_DROPPED.store(false, Ordering::SeqCst);
    };
    let recorded = pin::shown;
    // A loaded, then a reload with B stored.
    fresh();
    assert_eq!(
        load_begins(Some(A_OID), 1),
        LoadBegins::Go,
        "A's first load"
    );
    assert_eq!(
        load_begins(Some(B_OID), 1),
        LoadBegins::Restart,
        "A, then a reload with B stored"
    );
    assert_eq!(
        recorded(),
        Some(Some(A_OID.to_string())),
        "nothing recorded"
    );
    // A loaded, a reload that can't read the account, then B's completion.
    fresh();
    assert_eq!(load_begins(Some(A_OID), 1), LoadBegins::Go);
    assert_eq!(
        load_begins(None, 1),
        LoadBegins::Go,
        "A, then a reload unknown"
    );
    assert_eq!(
        recorded(),
        Some(Some(A_OID.to_string())),
        "the record stays A"
    );
    assert_eq!(
        after_sign_in(Some(B_OID), 1),
        AfterSignIn::Restart,
        "then B's completion"
    );
    // A loaded, a reload with A.
    fresh();
    assert_eq!(load_begins(Some(A_OID), 1), LoadBegins::Go);
    assert_eq!(
        load_begins(Some(&A_OID.to_ascii_uppercase()), 1),
        LoadBegins::Go,
        "A, then A"
    );
    // The start's first load: nothing recorded, whoever it is.
    for first in [Some(B_OID), None] {
        fresh();
        assert_eq!(
            load_begins(first, 1),
            LoadBegins::Go,
            "the start's first load"
        );
    }
    fresh();
}

/// The new process gets codes only, never an account's name or a token:
/// each reason and window reads back as it went, and anything else (the
/// old "1", a code made up or cut short) is no restart.
#[test]
fn a_restarts_reason_is_codes_only_and_reads_back() {
    let reasons = [
        Reason::AnotherAccount,
        Reason::SessionEnded { personal: false },
        Reason::SessionEnded { personal: true },
        Reason::NeedsUser { personal: false },
        Reason::NeedsUser { personal: true },
        Reason::PolicyPersonal,
        Reason::PolicyTenant,
    ];
    for reason in reasons {
        for window in [Window::Shown, Window::Minimised, Window::Hidden] {
            let r = Restart { reason, window };
            let v = r.env_value();
            assert!(
                v.bytes()
                    .all(|b| b.is_ascii_lowercase() || b == b'-' || b == b':'),
                "{v}"
            );
            assert_eq!(Restart::from_env_value(&v), Some(r), "{v}");
        }
    }
    let codes: std::collections::HashSet<&str> = reasons.iter().map(|r| r.code()).collect();
    assert_eq!(codes.len(), reasons.len(), "one code each");
    for v in [
        "1",
        "",
        "session-ended",
        "session-ended:",
        ":shown",
        "policy:shown",
        "session-ended:maximised",
        "Session-Ended:shown",
        "session-ended:shown:x",
    ] {
        assert_eq!(Restart::from_env_value(v), None, "{v}");
    }
    // Main.qml's words for the window; anything else is shown.
    assert_eq!(Window::from_qml("hidden"), Window::Hidden);
    assert_eq!(Window::from_qml("minimised"), Window::Minimised);
    assert_eq!(Window::from_qml("shown"), Window::Shown);
    assert_eq!(Window::from_qml("fullscreen"), Window::Shown);
}

/// A refusal's restart keeps the first reason and the window as it was
/// then; another account signing in meanwhile makes it that account's;
/// the same account back calls it off, and a wait begun before ends (a
/// later refusal's restart has its own).
#[test]
fn a_refusals_restart_keeps_its_reason_and_the_same_account_calls_it_off() {
    let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    RESTARTING.store(false, Ordering::SeqCst);
    *DECIDED.lock().unwrap() = None;
    assert_eq!(decided(), None);
    window_is(Window::Hidden);
    assert!(begin_restart_for(Reason::SessionEnded { personal: false }));
    let hidden = |reason| {
        Some(Restart {
            reason,
            window: Window::Hidden,
        })
    };
    assert_eq!(decided(), hidden(Reason::SessionEnded { personal: false }));
    // A second refusal, or another account's restart, finds it under way;
    // its reason and window stay.
    window_is(Window::Shown);
    assert!(!begin_restart_for(Reason::PolicyTenant));
    assert!(!begin_restart());
    assert_eq!(decided(), hidden(Reason::SessionEnded { personal: false }));
    let begun = restart_now();
    assert!(still_restarting(begun));
    // Another account signs in while it waits: the new process starts
    // with that account's sign-in.
    another_account_meanwhile();
    assert_eq!(decided(), hidden(Reason::AnotherAccount));
    // The same account back: called off.
    cancel_restart();
    assert!(!restarting());
    assert_eq!(decided(), None);
    assert!(!still_restarting(begun));
    // A later refusal: its own restart, the window as it is now.
    assert!(begin_restart_for(Reason::NeedsUser { personal: true }));
    let again = restart_now();
    assert!(still_restarting(again));
    assert!(!still_restarting(begun), "the wait before stays ended");
    assert_eq!(
        decided(),
        Some(Restart {
            reason: Reason::NeedsUser { personal: true },
            window: Window::Shown,
        })
    );
    RESTARTING.store(false, Ordering::SeqCst);
    *DECIDED.lock().unwrap() = None;
}

/// What holds a refusal's restart besides a call: a clip rendering, a
/// recording saving, a download, an upload, as long as they last; the
/// outbox's send for 30 s from its start (the outbox keeps it on disk); a
/// send outside the outbox (nothing of it on disk) until 30 s after the
/// restart began to wait, however long ago it was pressed (Codex on #1074).
#[test]
fn what_holds_a_refusals_restart() {
    let t0 = Instant::now();
    let at = |s: u64| t0 + Duration::from_secs(s);
    assert!(!holds_restart(&[], t0, None));
    for kind in [
        HoldKind::Clip,
        HoldKind::Recording,
        HoldKind::Download,
        HoldKind::Upload,
    ] {
        assert!(
            holds_restart(&[(kind, t0)], at(3600), Some(at(1))),
            "{kind:?}"
        );
    }
    assert_eq!(SEND_HOLD_MAX, Duration::from_secs(30));
    // (kind, pressed at, the wait began at, now) -> holds
    let rows: [(HoldKind, u64, Option<u64>, u64, bool); 11] = [
        // A file pressed 5 minutes before the refusal, its wait begun 1 s
        // ago: it holds.
        (HoldKind::Unkept, 0, Some(299), 300, true),
        // 31 s into the wait: it doesn't (a stuck one never holds for good).
        (HoldKind::Unkept, 0, Some(269), 300, false),
        (HoldKind::Unkept, 0, Some(271), 300, true),
        (HoldKind::Unkept, 0, Some(270), 300, false),
        // Pressed during the wait: from the wait still.
        (HoldKind::Unkept, 290, Some(280), 300, true),
        (HoldKind::Unkept, 0, None, 3600, true),
        // The outbox's send: from its start, as before.
        (HoldKind::Send, 0, Some(299), 29, true),
        (HoldKind::Send, 0, Some(0), 30, false),
        (HoldKind::Send, 0, Some(299), 300, false),
        // A wait as long as a call (10 minutes): a file sent into the
        // meeting's chat 5 s before the call ends holds; one pressed 31 s
        // before doesn't.
        (HoldKind::Unkept, 595, Some(0), 600, true),
        (HoldKind::Unkept, 569, Some(0), 600, false),
    ];
    for (kind, pressed, waiting, now, want) in rows {
        assert_eq!(
            holds_restart(&[(kind, at(pressed))], at(now), waiting.map(at)),
            want,
            "{kind:?} pressed {pressed}, waiting since {waiting:?}, now {now}"
        );
    }
    assert!(holds_restart(
        &[(HoldKind::Send, t0), (HoldKind::Download, t0)],
        at(31),
        None
    ));
    // The wait begins with the restart's, and a send still open after its
    // time says so in one line, its kind only.
    let restart = include_str!("account_restart.rs");
    let now = restart.find("pub(crate) fn restart_now()").unwrap();
    assert!(restart[now..now + 200].contains("*WAIT_BEGAN"), "noted");
    let src = include_str!("backend_qobject.rs");
    let free = &src[src.find("fn restart_when_free(").unwrap()..];
    let open = free
        .find("crate::account_restart::unkept_open()")
        .expect("told");
    assert!(open < free.find("break;").unwrap());
    assert!(free[open..].contains("kind = \"unkept\","));
}

/// Who holds it: each download, upload, clip render and recording save the
/// person started, inside its own task (dropped as it ends or is
/// cancelled).
#[test]
fn every_download_upload_clip_and_recording_holds_the_restart() {
    let held = |src: &str, kind: &str| {
        src.matches(&format!(
            "let held = crate::account_restart::hold(crate::account_restart::HoldKind::{kind});"
        ))
        .count()
    };
    let files = include_str!("backend_files.rs");
    let chat = include_str!("backend_chat.rs");
    let qobject = include_str!("backend_qobject.rs");
    // (Downloads: through account_restart::download, below.)
    assert_eq!(held(files, "Download"), 0, "a download's own hold");
    assert_eq!(held(files, "Upload"), 1, "a Files tab's");
    assert_eq!(held(chat, "Upload"), 2, "an attachment's, a video clip's");
    for (src, at) in [
        (chat, "pub fn start_attach_upload("),
        (chat, "pub fn video_clip_upload("),
        (files, "pub fn upload_to("),
    ] {
        let f = &src[src.find(at).unwrap()..];
        let f = &f[..f.find("\n    }\n").unwrap()];
        let hold = f.find("HoldKind::Upload").unwrap_or_else(|| panic!("{at}"));
        let task = f[hold..].find("spawn(async move {").expect(at) + hold;
        assert!(
            f[task..]
                .trim_start_matches("spawn(async move {")
                .trim_start()
                .starts_with("let _held = held;"),
            "{at}"
        );
    }
    assert!(held(qobject, "Clip") + held(qobject, "Recording") >= 2);
}

/// A download holds the restart from its call until it has run, the
/// future's from before it is first polled (spawned or awaited later).
#[test]
fn a_download_holds_the_restart_until_it_has_run() {
    let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    let downloads = || {
        HOLDS
            .lock()
            .unwrap()
            .iter()
            .filter(|(_, k, _)| *k == HoldKind::Download)
            .count()
    };
    let none = downloads();
    let work = download(async { downloads() });
    assert_eq!(downloads(), none + 1, "held at the call");
    let rt = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    assert_eq!(rt.block_on(work), none + 1, "held while it runs");
    assert_eq!(downloads(), none, "let go once it has run");
    assert_eq!(download_now(downloads), none + 1);
    assert_eq!(downloads(), none);
}

/// Every file the desktop writes for the person (a file or a folder's
/// ZIP, a picture, a clip, a recording, an export, a report) is written
/// inside account_restart::download or download_now, so a refusal's
/// restart waits for it (Codex on #1074: a folder's ZIP and a chat file's
/// download went round the single holds). The writers are teams-cli's
/// functions that put a file in Downloads (through save_unique,
/// save_unique_stream or downloads::record), found in its source: a new
/// writer there, or a new caller here outside the two, is red.
#[test]
fn every_file_written_for_the_person_holds_the_restart() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let sources = |dir: &std::path::Path| -> Vec<(String, String)> {
        let mut v: Vec<(String, String)> = std::fs::read_dir(dir)
            .unwrap()
            .filter_map(|e| {
                let p = e.ok()?.path();
                let n = p.file_name()?.to_str()?.to_string();
                let m = n.strip_suffix(".rs").filter(|m| !m.ends_with("_tests"))?;
                Some((m.to_string(), std::fs::read_to_string(&p).unwrap()))
            })
            .collect();
        v.sort();
        v
    };
    let api = sources(&root.join("../src/api"));
    // (save_new: what save_unique and save_unique_private both write with.)
    let marks = [
        "save_new(",
        "save_unique(",
        "save_unique_stream(",
        "downloads::record(",
    ];
    let mut writers: Vec<String> = vec!["downloads::record(".into()];
    loop {
        let found = writers.len();
        for (m, src) in &api {
            for head in ["\npub fn ", "\npub async fn "] {
                for (at, _) in src.match_indices(head) {
                    let rest = &src[at + head.len()..];
                    let name: String = rest
                        .chars()
                        .take_while(|c| c.is_alphanumeric() || *c == '_')
                        .collect();
                    let key = format!("{m}::{name}(");
                    let body = &rest[..rest.find("\n}\n").unwrap_or(rest.len())];
                    let writes = marks.iter().any(|k| body.contains(k))
                        || writers.iter().any(|w| body.contains(w.as_str()));
                    if writes && !writers.contains(&key) {
                        writers.push(key);
                    }
                }
            }
        }
        if writers.len() == found {
            break;
        }
    }
    // (The search reads teams-cli as it is: these it must find.)
    for w in [
        "files::save_unique(",
        "files::save_unique_private(",
        "files::download(",
        "drive::download(",
        "zip_download::download(",
        "event_highlights::download(",
    ] {
        assert!(writers.iter().any(|x| x == w), "{w} not found: {writers:?}");
    }
    let openers = [
        "crate::account_restart::download(",
        "crate::account_restart::download_now(",
    ];
    let mut calls = 0;
    for (file, src) in sources(&root.join("src")) {
        if file == "account_restart" {
            continue;
        }
        // (Parentheses counted in the code only: one in a string, a
        // character or a comment made every later call look wrapped.)
        let code = code_only(&src);
        for w in &writers {
            for (at, _) in code.match_indices(w.as_str()) {
                if code[..at].ends_with(|c: char| c.is_alphanumeric() || c == '_') {
                    continue;
                }
                calls += 1;
                // (Inside one: an opener's parenthesis is among those still
                // open right here.)
                let inside = open_parens(&code[..at])
                    .iter()
                    .any(|&p| openers.iter().any(|o| code[..=p].ends_with(o)));
                assert!(
                    inside,
                    "{file}.rs:{}: {w} outside account_restart::download",
                    code[..at].lines().count()
                );
            }
        }
    }
    assert!(calls >= 14, "the writers' calls weren't found: {calls}");
}

/// Rust source with every string, raw string, byte string, character
/// literal and comment (nested block comments too) blanked to spaces,
/// lines and byte positions kept; a lifetime ('a) stays.
fn code_only(src: &str) -> String {
    let b = src.as_bytes();
    let mut out = b.to_vec();
    let at = |i: usize, p: &str| b[i..].starts_with(p.as_bytes());
    let find = |from: usize, p: &str| {
        (from..b.len())
            .find(|&k| b[k..].starts_with(p.as_bytes()))
            .map_or(b.len(), |k| k + p.len())
    };
    let word = |i: usize| i > 0 && (b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_');
    let mut i = 0;
    while i < b.len() {
        let end = if at(i, "//") {
            (i..b.len()).find(|&k| b[k] == b'\n').unwrap_or(b.len())
        } else if at(i, "/*") {
            let (mut depth, mut j) = (0, i);
            while j < b.len() {
                if at(j, "/*") {
                    depth += 1;
                    j += 2;
                } else if at(j, "*/") {
                    depth -= 1;
                    j += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    j += 1;
                }
            }
            j
        } else if !word(i) && (at(i, "r") || at(i, "br")) && {
            let r = i + if at(i, "br") { 2 } else { 1 };
            let q = (r..b.len()).find(|&k| b[k] != b'#').unwrap_or(b.len());
            q < b.len() && b[q] == b'"'
        } {
            // A raw string: r"..", r#".."#, br".." (a raw name r#x is no string).
            let r = i + if at(i, "br") { 2 } else { 1 };
            let q = (r..b.len()).find(|&k| b[k] != b'#').unwrap();
            find(q + 1, &format!("\"{}", "#".repeat(q - r)))
        } else if b[i] == b'"' {
            let mut j = i + 1;
            while j < b.len() && b[j] != b'"' {
                j += if b[j] == b'\\' { 2 } else { 1 };
            }
            j + 1
        } else if b[i] == b'\'' {
            // A character ('x', '\n', '\'', '\u{..}', 'é'), or a lifetime
            // ('a, 'static): no closing quote right after one character.
            if at(i + 1, "\\") {
                find(i + 3, "'")
            } else {
                let mut chars = src[i + 1..].char_indices().skip(1);
                match chars.next() {
                    Some((k, '\'')) => i + 1 + k + 1,
                    _ => i + 1,
                }
            }
        } else {
            i += 1;
            continue;
        };
        if end > i + 1 {
            for c in &mut out[i..end.min(b.len())] {
                if *c != b'\n' {
                    *c = b' ';
                }
            }
        }
        i = end.max(i + 1);
    }
    String::from_utf8(out).expect("only whole literals and comments blanked")
}

/// The byte positions of the parentheses still open at the end of `code`
/// (literals and comments already blanked).
fn open_parens(code: &str) -> Vec<usize> {
    let mut open = Vec::new();
    for (i, c) in code.bytes().enumerate() {
        match c {
            b'(' => open.push(i),
            b')' => {
                open.pop();
            }
            _ => {}
        }
    }
    open
}

/// The scan's own reading of Rust: a parenthesis in a string, a raw
/// string, a character or a comment counts for nothing; a lifetime is no
/// character; a call after a closed opener is outside it.
#[test]
fn the_restart_scan_reads_only_code() {
    let src = r##"fn f<'a>(x: &'a str) { let s = "(\"("; let r = r#"(("#; let c = '('; let e = '\''; /* ( /* é ( */ ( */ // – (
    let r#type = b'('; let n = '\u{28}'; let t: &'static str = br"("; g(x) }"##;
    let code = code_only(src);
    assert_eq!(code.len(), src.len());
    assert_eq!(code.lines().count(), src.lines().count());
    assert!(code.contains("fn f<'a>(x: &'a str)"), "{code}");
    assert_eq!(code.matches('(').count(), 2, "{code}");
    assert!(open_parens(&code).is_empty(), "{code}");
    let line = "crate::account_restart::download(async {}).await; let p = files::save_unique(";
    let open = open_parens(&code_only(line));
    assert_eq!(open, vec![line.len() - 1]);
    let wrapped = "crate::account_restart::download(files::save_unique(";
    let open = open_parens(&code_only(wrapped));
    assert!(
        open.iter()
            .any(|&p| wrapped[..=p].ends_with("crate::account_restart::download("))
    );
}

/// Every way a message leaves a compose box (chat, pop-out, reply, thread,
/// channel post, clip, files, pasted pictures and captioned stickers,
/// banner, scheduled, edit, forward, quick message, notification reply):
/// into the outbox (on disk at once: it survives the restart), or through
/// a step that holds the restart from the press until its answer is shown
/// or its message is back in its box (Codex on #1074: a reply with a file
/// or a pasted picture died in the restart with its box emptied). A new
/// sender in backend_chat.rs is red here until it is listed.
#[test]
fn every_way_a_message_leaves_its_box_goes_through_the_outbox_or_holds_the_restart() {
    let chat = include_str!("backend_chat.rs");
    let body = |name: &str| -> &str {
        // (The impl's own fn, not the bridge's declaration of it.)
        let at = [
            format!("\n    pub fn {name}("),
            format!("\n    pub(super) fn {name}("),
            format!("\n    pub(super) fn {name}<"),
            format!("\n    fn {name}("),
        ]
        .iter()
        .find_map(|s| chat.find(s.as_str()))
        .unwrap_or_else(|| panic!("{name}"));
        &chat[at..at + 1 + chat[at + 1..].find("\n    }\n").unwrap()]
    };
    // The steps outside the outbox: each holds (a send's hold, capped at
    // SEND_HOLD_MAX: a stuck one never holds it for good), from before its
    // task until its completion on the Qt thread has run.
    let held = [
        "send_files_in",
        "upload_compose_pictures_or",
        "schedule_outgoing",
        "submit_outgoing_back",
        "forward_ids",
        "send_quick_message",
        "message_action_kept",
        "edit_scheduled",
    ];
    let hold = "let held = crate::account_restart::hold(crate::account_restart::HoldKind::Unkept);";
    for name in held {
        let f = body(name);
        let h = f.find(hold).unwrap_or_else(|| panic!("{name}: no hold"));
        let task = h + f[h..].find("runtime().spawn(async move {").expect(name);
        let done = task + f[task..].find("qt.queue(move |").expect(name);
        let open = done + f[done..].find('{').unwrap();
        let first = f[open + 1..]
            .lines()
            .map(str::trim)
            .find(|l| !l.is_empty() && !l.starts_with("//"))
            .unwrap_or_default();
        assert!(
            first == "let _held = held;",
            "{name}: held until its completion has run"
        );
    }
    assert_eq!(chat.matches(hold).count(), held.len());
    // Every way in, and where it goes: the outbox, a held step, or
    // another way listed here.
    let ways: [(&str, &[&str]); 29] = [
        ("send_message", &["send_composed("]),
        (
            "send_composed",
            &["submit_outgoing_back(", "schedule_outgoing("],
        ),
        ("send_rich", &["send_rich_media("]),
        ("send_rich_media", &["send_rich_as("]),
        (
            "send_rich_as",
            &[
                "upload_compose_pictures_or(",
                "submit_outgoing_back(",
                "schedule_outgoing(",
            ],
        ),
        ("send_chat_window_message", &["send_rich_as("]),
        ("send_chat_window_files", &["send_files_in("]),
        ("send_chat_window_files_html", &["send_chat_files_html_as("]),
        ("send_files", &["send_files_in("]),
        ("send_files_html", &["send_chat_files_html_as("]),
        (
            "send_chat_files_html_as",
            &["upload_compose_pictures_or(", "send_files_in("],
        ),
        ("send_thread_files", &["send_files_in("]),
        ("send_thread_files_html", &["send_thread_files_html_as("]),
        (
            "send_thread_files_html_as",
            &["upload_compose_pictures_or(", "send_files_in("],
        ),
        ("send_thread_reply", &["send_thread_reply_with("]),
        ("send_thread_clip", &["send_thread_reply_with("]),
        ("send_thread_reply_with", &["send_thread_reply_as("]),
        (
            "send_thread_reply_as",
            &[
                "upload_compose_pictures_or(",
                "outbox()",
                "schedule_outgoing(",
            ],
        ),
        ("send_reply", &["enqueue("]),
        ("enqueue", &["submit_outgoing("]),
        ("submit_outgoing", &["submit_outgoing_back("]),
        ("banner_reply", &["submit_outgoing("]),
        ("send_channel_post", &["send_channel_post_as("]),
        ("send_channel_clip_post", &["send_channel_post_as("]),
        ("send_channel_post_as", &["submit_outgoing("]),
        ("send_with_clip", &["send_clip("]),
        ("send_with_clip_to", &["send_clip("]),
        (
            "send_clip",
            &["upload_compose_pictures_or(", "send_composed("],
        ),
        ("forward_message", &["forward_ids("]),
    ];
    let more: [(&str, &[&str]); 4] = [
        ("forward_messages", &["forward_ids("]),
        ("edit_message", &["message_action_kept("]),
        ("edit_message_rich", &["message_action_kept("]),
        ("edit_message_with", &["message_action_kept("]),
    ];
    for (name, goes) in ways.iter().chain(more.iter()) {
        let f = body(name);
        let f = &f[f.find('{').unwrap()..];
        for to in *goes {
            assert!(f.contains(to), "{name} goes on by {to}");
            let next = to.trim_end_matches('(');
            assert!(
                *to == "outbox()"
                    || held.contains(&next)
                    || ways.iter().chain(more.iter()).any(|(n, _)| *n == next),
                "{name}: {to} is listed"
            );
        }
    }
    // Every sender's name in backend_chat.rs is one of these (send_refusal
    // only asks whether a send may go; send_next_as sends nothing: it sets
    // the id a held message goes under, for the Send right after it in the
    // same call, which is one of the ways above. The held message stays in
    // its account's file until the outbox has it, or its files are posted:
    // Conversation.heldWent, TASK-1083).
    let listed = |n: &str| {
        n == "send_refusal"
            || n == "send_next_as"
            || held.contains(&n)
            || ways.iter().chain(more.iter()).any(|(w, _)| *w == n)
    };
    for line in chat.lines() {
        let Some(rest) = line
            .strip_prefix("    pub fn ")
            .or_else(|| line.strip_prefix("    pub(super) fn "))
        else {
            continue;
        };
        let name: String = rest
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();
        let sender = [
            "send_",
            "forward_",
            "edit_message",
            "edit_scheduled",
            "banner_reply",
            "schedule_outgoing",
            "submit_outgoing",
            "enqueue",
        ]
        .iter()
        .any(|p| name.starts_with(p));
        assert!(
            !sender || listed(&name),
            "{name}: a new sender, listed nowhere"
        );
    }
}

/// Codex on #1074: a message given back while the drafts are sealed is in
/// its drafts file before the hold of the completion that gives it back
/// goes. That completion runs on the Qt thread, its hold its first binding
/// (above): the write happens there and then, in given_back_aside, never
/// handed on to run later; and both ways back ask it first.
#[test]
fn a_message_given_back_under_the_seal_is_in_its_file_before_its_hold_goes() {
    let chat = include_str!("backend_chat.rs");
    let body = |head: &str| -> &str {
        let at = chat.find(head).unwrap_or_else(|| panic!("{head}"));
        &chat[at..at + 1 + chat[at + 1..].find("\n    }\n").unwrap()]
    };
    let aside = body("\n    fn given_back_aside(");
    for later in ["spawn", "queue(", "qt_thread", "Timer", "invoke"] {
        assert!(
            !aside.contains(later),
            "written before the completion ends, so before its hold goes: {later}"
        );
    }
    let keep = aside
        .find("match aside.keep(&back.chat, back.draft.clone()) {")
        .expect("the file written in given_back_aside");
    // A box still on its chat (a call's meeting chat, kept through the
    // refusal) takes it too: else its save once the same account signs in
    // again writes over the merged draft with what it held alone.
    assert!(
        aside[..keep].contains("self.as_mut().hand_back(&back.chat, &back.draft);"),
        "a box still on its chat takes it too"
    );
    // (Taken, it is in that box, the file written or not.)
    assert!(
        aside[keep..].contains("Some(if taken {\n                    Returned::Box\n                } else {\n                    Returned::Nowhere\n                })"),
        "a box that took it says so, the file written or not"
    );
    assert!(aside[keep..].contains("InFile::Written => Some(Returned::File),"));
    for way in [
        "\n    pub(super) fn give_back_to(",
        "\n    pub(super) fn rich_failed(",
    ] {
        let f = body(way);
        let ask = f
            .find("given_back_aside(&back)")
            .unwrap_or_else(|| panic!("{way}"));
        for after in [
            "hand_back(",
            "save_drafts(",
            "drafts_mut()",
            "keep_returned_files(",
        ] {
            assert!(
                f.find(after).is_none_or(|i| i > ask),
                "{way}: asked before {after}"
            );
        }
    }
}

/// After asking to drop the refused sign-in: a sign-in stored since the
/// refusal calls the restart off (its own callback goes on; Codex on
/// #1074). Dropped, the restart goes.
#[test]
fn a_sign_in_stored_since_the_refusal_calls_the_restart_off() {
    assert!(!restart_goes(false, true));
    assert!(restart_goes(true, false), "dropped");
}

/// The session moved on by a sign-out or another end of the sign-in, and
/// nothing stored: nothing left to lose, the restart goes (a sign-in
/// stored a moment later the new process loads).
#[test]
fn a_session_moved_on_with_nothing_stored_still_restarts() {
    assert!(restart_goes(false, false));
}

/// A hold lasts while it lives: each one's drop ends only its own.
#[test]
fn a_hold_lasts_while_it_lives() {
    let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    assert!(!held_now());
    let a = hold(HoldKind::Download);
    let b = hold(HoldKind::Clip);
    assert!(held_now());
    drop(a);
    assert!(held_now(), "the clip's still");
    drop(b);
    assert!(!held_now());
    let s = hold(HoldKind::Send);
    assert!(held_now(), "a send just begun");
    drop(s);
    assert!(!held_now());
}

/// Only an account loaded restarts at a refusal: a refusal before any load
/// shows the sign-in page in this process.
#[test]
fn a_refusal_restarts_only_once_an_account_was_loaded() {
    let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    pin::forget_for_tests();
    assert!(!loaded());
    assert_eq!(load_begins(Some(A_OID), 1), LoadBegins::Go);
    assert!(loaded());
    pin::forget_for_tests();
    // (An account not known counts: something of it was loaded.)
    assert_eq!(load_begins(None, 1), LoadBegins::Go);
    assert!(loaded());
    pin::forget_for_tests();
}

/// Where the refusal's pieces stand in the backend (the Qt side can't run
/// here): one way for every refusal; the restart only after a load, once;
/// it waits for a call and what else holds it, drops the refused sign-in's
/// tokens, then restarts through main's exec; the same account back calls
/// it off, another account loads nothing meanwhile.
#[test]
fn a_refusal_goes_one_way_and_restarts_once_nothing_holds_it() {
    let src = include_str!("backend_qobject.rs");
    let fn_body = |name: &str| {
        let r = &src[src.find(name).unwrap_or_else(|| panic!("{name}"))..];
        &r[..r.find("\n    }\n").unwrap()]
    };
    // Every refusal: the ended session, the renewal that needs you (its
    // one decision, renewal_failed), the policy.
    assert_eq!(
        src.matches(".refused(crate::account_restart::Reason::NeedsUser {")
            .count(),
        1
    );
    assert_eq!(
        src.matches(".refused(crate::account_restart::Reason::SessionEnded {")
            .count(),
        2,
        "refresh's, and the harness's"
    );
    let refused = fn_body("pub(super) fn refused(");
    let loaded = refused
        .find("crate::account_restart::refusal_may_restart_now()")
        .expect("asked first");
    let drop = refused.find("drop_pushes();").expect("the pushes");
    let views = refused
        .find("a_refused_accounts_windows_go();")
        .expect("the views go, drafts sealed");
    let decided = refused
        .find("may_restart && crate::account_restart::begin_restart_for(reason)")
        .expect("only after a load, once");
    let words = refused
        .find("refusal_words(reason)")
        .expect("the page says why");
    // (The refused sign-in's session, read before the sign-in page can
    // store another: its tokens alone go at the restart.)
    let session = refused
        .find("let refused = teams_cli::auth::session();")
        .expect("the refused session");
    let page = refused.find("self.as_mut().begin_sign_in();").unwrap();
    let wait = refused
        .find("self.restart_when_free(refused, true);")
        .expect("the restart waits");
    assert!(loaded < drop && drop < views && views < decided && decided < words && words < wait);
    assert!(views < session && session < page);
    assert!(refused[..wait].contains("if restart {"));
    // The wait: a call, a send, what else holds it; ended by a cancel.
    assert!(
        fn_body("fn restart_when_free(")
            .contains("self.restart_once_free(refused, begun, call_holds);")
    );
    let free = fn_body("fn restart_once_free(");
    let still = free
        .find("still_restarting(begun)")
        .expect("ends when called off");
    let send = free.find("outbox().sending()").expect("a send");
    let call = free
        .find("call_slot().lock().await.has_call()")
        .expect("a call");
    let held = free.find("held_now()").expect("the rest");
    // (Its tokens only: what the desktop keeps of the account stays set
    // aside for its sign-in, never a sign-out's wipe. Codex on #1074.)
    assert!(!free.contains("auth::sign_out()"), "not a sign-out");
    let gone = free
        .find("match teams_cli::auth::drop_refused_sign_in(refused) {")
        .expect("the refused sign-in's tokens go, its session's only");
    let restart = free.find("RESTART.store(true").expect("the restart");
    let quit = free.find("quit_application();").expect("main's exec");
    assert!(still < send && send < call && call < held && held < gone);
    assert!(gone < restart && restart < quit);
    // Held between the wait's last look and the restart (a download
    // clicked meanwhile): it waits on, before anything goes.
    let decided = free.find("let Some(decided) = decided else {").unwrap();
    let again = free
        .find("if crate::account_restart::held_now() {\n")
        .expect("held since the last look");
    assert!(decided < again && again < gone);
    assert!(
        free[again..gone].contains("this.as_mut().restart_once_free(refused, begun, call_holds);")
    );
    let arm = |head: &str| {
        let kept = &free[gone..restart];
        let at = kept.find(head).unwrap_or_else(|| panic!("{head}"));
        let end = kept[at..].find("return;").expect("no restart");
        &kept[at..at + end]
    };
    // Not dropped: a sign-in stored since the refusal (Codex on #1074) keeps
    // its tokens, no restart, and its own callback goes on (no words of the
    // refusal's); with nothing stored the restart goes (restart_goes).
    let since = arm("Ok(dropped) => {");
    assert!(
        since.contains("let stored = !dropped && teams_cli::auth::has_credentials();"),
        "{since}"
    );
    assert!(
        since.contains("if !crate::account_restart::restart_goes(dropped, stored) {"),
        "{since}"
    );
    assert!(
        since.contains("crate::account_restart::cancel_restart();"),
        "{since}"
    );
    assert!(!since.contains("refusal_words("), "{since}");
    // Tokens that couldn't go: no restart (the new process would be
    // refused again), this one stays on the sign-in page.
    let failed = arm("Err(e) => {");
    assert!(
        failed.contains("crate::account_restart::cancel_restart();"),
        "{failed}"
    );
    assert!(
        failed.contains("refusal_words(decided.reason)"),
        "the page says why again: nothing runs any more"
    );
    // The page's words say what it waits for: the call's only with a call.
    assert!(
        free.contains("let waits = if call {"),
        "a call, or something else"
    );
    assert!(free.contains("crate::account_restart::waits_for(Some(waits));"));
    assert!(free.contains("restart_waits_words(waits)"));
    assert!(!src.contains("call_holds_words"));
    assert!(
        free[..gone].contains("decided.reason != crate::account_restart::Reason::AnotherAccount"),
        "another account's sign-in, stored meanwhile, stays"
    );
    // A sign-in while it waits.
    let after = fn_body("fn restart_for_another_account(");
    let go = after.find("AfterSignIn::Go { resumed }").unwrap();
    let off = after
        .find("crate::account_restart::cancel_restart();")
        .expect("the same account: called off");
    let begin = after
        .find("if !crate::account_restart::begin_restart() {")
        .unwrap();
    let other = after
        .find("crate::account_restart::another_account_meanwhile();")
        .expect("another account: the restart stays");
    assert!(go < off && off < begin && begin < other);
    assert!(
        after[other..].contains("restart_waits_words(crate::account_restart::waiting_for())"),
        "the words for what it waits for"
    );
    // Another account's restart ends no call itself: every exit's calls end
    // at the event loop's return (call_teardown_tests).
    assert!(after[other..].contains("return true;"));
    assert!(
        !after.contains("hang_up()"),
        "no call of its own ended here: {after}"
    );
    // The new process: why, and one note for a refusal.
    let start = fn_body("    pub fn start(");
    let why = start
        .find("refusal_words(restart.reason)")
        .expect("the words");
    let note = start.find("self.sign_in_note();").expect("the note");
    assert!(why < note);
    assert!(start[why..note].contains("!= crate::account_restart::Reason::AnotherAccount"));
    assert!(
        start[why..note].contains("restart.window != crate::account_restart::Window::Shown"),
        "only for a window not seen"
    );
    assert_eq!(src.matches("self.sign_in_note();").count(), 1);
    assert_eq!(
        src.matches("crate::notify_bus::withdraw_sign_in_note();")
            .count(),
        1,
        "withdrawn once signed in"
    );
    // A finished load is where a later refusal may restart again.
    let signed_in = src.find("this.as_mut().set_signed_in(true);\n").unwrap();
    let finished = src
        .find("crate::account_restart::load_finished();")
        .expect("marked");
    assert_eq!(
        src.matches("crate::account_restart::load_finished();")
            .count(),
        1
    );
    assert!(signed_in < finished && src[signed_in..finished].lines().count() <= 5);
    let words = fn_body("fn restart_waits_words(");
    let call = words.find("Waits::Call =>").unwrap();
    let other = words.find("Waits::Other =>").unwrap();
    assert!(words[call..other].contains("when your call ends"));
    assert!(
        !words[other..].contains("call"),
        "no call in the other words"
    );
}

/// No restart loop: a process that is itself a refusal's restart restarts
/// for another refusal only once a load has finished in it; one that
/// another account's sign-in restarted, or a first start, as before.
#[test]
fn a_refusals_restart_restarts_again_only_after_a_finished_load() {
    let refusal = Some(Reason::NeedsUser { personal: false });
    // (loaded, restarted for, a load finished) -> restarts
    let rows = [
        (false, None, false, false),
        (true, None, false, true),
        (true, refusal, false, false),
        (true, refusal, true, true),
        (false, refusal, true, false),
        (true, Some(Reason::PolicyTenant), false, false),
        (
            true,
            Some(Reason::SessionEnded { personal: true }),
            false,
            false,
        ),
        (true, Some(Reason::AnotherAccount), false, true),
    ];
    for (loaded, restarted_for, finished, want) in rows {
        assert_eq!(
            refusal_may_restart(loaded, restarted_for, finished),
            want,
            "{loaded} {restarted_for:?} {finished}"
        );
    }
}

/// A start without a stored sign-in opens another signed-in account's
/// window only when it is a plain start of the first account, never a
/// restart of ours: a refusal's restart of the default profile, with a
/// second account set up, shows its own sign-in page and why (Codex on
/// #1074), and so does another account's, and #1070's audio start's restart
/// of either (it hands the value on).
#[test]
fn only_a_plain_start_opens_another_accounts_window_never_a_restart_of_ours() {
    let refused = Restart {
        reason: Reason::NeedsUser { personal: false },
        window: Window::Hidden,
    };
    let ended = Restart {
        reason: Reason::SessionEnded { personal: false },
        window: Window::Shown,
    };
    let other = Restart {
        reason: Reason::AnotherAccount,
        window: Window::Shown,
    };
    // (stored, first account, arguments, restarted) -> opens another's
    let rows: [(bool, bool, usize, Option<Restart>, bool); 11] = [
        // A plain start of the first account, signed out: as Teams.
        (false, true, 1, None, true),
        (false, true, 0, None, true),
        // Signed in, another profile, or arguments (a link): never.
        (true, true, 1, None, false),
        (false, false, 1, None, false),
        (false, true, 2, None, false),
        // A restart of ours: its own sign-in page with the reason.
        (false, true, 1, Some(refused), false),
        (false, true, 1, Some(ended), false),
        (false, true, 1, Some(other), false),
        // The audio start's restart of a refusal's restart: the value
        // handed on (main.rs, audio_restart_command), still ours.
        (
            false,
            true,
            1,
            Restart::from_env_value(&refused.env_value()),
            false,
        ),
        // The audio start's restart of a plain start: as a plain start.
        (false, true, 1, None, true),
        (true, true, 1, Some(refused), false),
    ];
    for (stored, first, args, restarted, want) in rows {
        assert_eq!(
            opens_another_accounts_window(stored, first, args, restarted),
            want,
            "{stored} {first} {args} {restarted:?}"
        );
    }
    // The start's branch asks it, with this process's restart.
    let src = include_str!("backend_qobject.rs");
    let at = src
        .find("first account signed out: opening another account's window")
        .unwrap();
    let branch = &src[src[..at].rfind("        if ").unwrap()..at];
    assert!(
        branch.contains("crate::account_restart::opens_another_accounts_window(")
            && branch.contains("crate::account_restart::restarted(),"),
        "the start asks the decision, with the restart: {branch}"
    );
}

/// The engine refuses this window's requests while another account's
/// sign-in is stored (teams_cli::auth::pin, TASK-1205). The restart's new
/// process has nothing recorded and loads that account: nothing of it is
/// refused, and only a third account's sign-in would restart it again,
/// though it says it is a restart of ours.
#[test]
fn the_process_after_the_restart_is_the_new_accounts() {
    use teams_cli::test_support::{MockServer, signed_in_config};
    const C_OID: &str = "0c0c0c0c-0000-4000-8000-00000000000c";
    let server = MockServer::start();
    let stored = |oid: &str| {
        let mut c = signed_in_config();
        c.set_identity(AccountIdentity::work(oid, None, None, None));
        server.sign_in_with(c);
    };
    stored(A_OID);
    assert_eq!(load_begins(Some(A_OID), 1), LoadBegins::Go);
    assert_eq!(shown_for().as_deref(), Some(A_OID));
    assert!(!pin::another_is_stored());
    stored(B_OID);
    assert!(pin::another_is_stored());
    let restart = Restart {
        reason: Reason::AnotherAccount,
        window: Window::Shown,
    };
    // The new process.
    let restarted = Restart::from_env_value(&restart.env_value());
    assert_eq!(restarted, Some(restart));
    pin::forget_for_tests();
    assert!(!pin::another_is_stored(), "before its first load");
    assert_eq!(load_begins(Some(B_OID), 1), LoadBegins::Go);
    assert!(!pin::another_is_stored(), "its own account");
    stored(C_OID);
    assert!(pin::another_is_stored(), "a third one's");
}

/// A request refused while a sign-in of this window is between its store
/// and its checks: no restart before they are through, however long they
/// take, and none at all when they refuse it. One that never gets there
/// holds the restart for 30 s.
#[test]
fn a_restart_waits_until_this_windows_sign_in_is_checked() {
    use teams_cli::test_support::{MockServer, signed_in_config};
    let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    let server = MockServer::start();
    let stored = |oid: Option<&str>| {
        let mut c = signed_in_config();
        c.identity = oid.map(|o| AccountIdentity::work(o, None, None, None));
        server.sign_in_with(c);
    };
    let clock = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .start_paused(true)
        .build()
        .unwrap();
    // (what, this window's sign-in: how long its checks take and whether
    // they refuse it; the seconds until it settled; a restart then)
    let rows = [
        ("signed in by another process", None, 2, true),
        ("checked within the 2 s", Some((1, false)), 2, true),
        ("checks that take 5 s", Some((5, false)), 5, true),
        (
            "checks that take 5 s and refuse it",
            Some((5, true)),
            5,
            false,
        ),
        ("checks that don't end", Some((100, false)), 30, true),
    ];
    for (what, check, settles_after, restarts) in rows {
        RESTARTING.store(false, Ordering::SeqCst);
        pin::forget_for_tests();
        stored(Some(A_OID));
        assert_eq!(load_begins(Some(A_OID), 1), LoadBegins::Go, "{what}");
        stored(Some(B_OID));
        let (after, goes) = clock.block_on(async {
            let began = tokio::time::Instant::now();
            let checks = async {
                let Some((secs, refuses)) = check else {
                    return;
                };
                let here = sign_in_here();
                tokio::time::sleep(Duration::from_secs(secs)).await;
                if refuses {
                    stored(None);
                }
                drop(here);
            };
            let restart = async {
                sign_in_settles().await;
                (began.elapsed().as_secs(), pin::another_is_stored())
            };
            tokio::join!(checks, restart).1
        });
        assert_eq!((after, goes), (settles_after, restarts), "{what}");
        assert!(!sign_in_open(), "{what}");
    }
    // A check that panics is through as well.
    let ended: std::thread::Result<()> = std::panic::catch_unwind(|| {
        let _here = sign_in_here();
        assert!(sign_in_open());
        std::panic::resume_unwind(Box::new("a check"));
    });
    assert!(ended.is_err());
    assert!(!sign_in_open());
}

/// Where the pieces of a refused request stand in the backend (the Qt side
/// can't run here): told at once and quiet at once; the sign-in settles;
/// then, still stored and no restart under way, one restart, which a
/// message being sent holds and a call doesn't; what is kept of the first
/// account goes just before it. Called off, errors show again.
#[test]
fn a_refused_request_is_quiet_and_restarts_once() {
    let src = include_str!("backend_qobject.rs");
    let fn_body = |name: &str| {
        let r = &src[src.find(name).unwrap_or_else(|| panic!("{name}"))..];
        &r[..r.find("\n    }\n").unwrap()]
    };
    let in_order = |body: &str, steps: &[&str]| {
        let mut from = 0;
        for s in steps {
            from += body[from..]
                .find(s)
                .unwrap_or_else(|| panic!("{s}, in this order: {body}"))
                + s.len();
        }
    };
    // Heard of from the start on, before anything of the account is asked.
    in_order(
        fn_body("    pub fn start("),
        &[
            "QT_THREAD.set(self.qt_thread());",
            "teams_cli::auth::pin::on_refused(another_account_refused);",
            "self.refresh();",
        ],
    );
    let backend = include_str!("backend.rs");
    let told = &backend[backend.find("fn another_account_refused() {").unwrap()..];
    assert!(
        told[..told.find("\n}\n").unwrap()]
            .contains("qt.queue(|this| this.another_accounts_sign_in_stored())")
    );
    in_order(
        fn_body("pub(super) fn another_accounts_sign_in_stored("),
        &[
            "if *self.errors_quiet() {",
            "return;",
            "self.as_mut().set_errors_quiet(true);",
            "if crate::account_restart::restarting() {",
            "return;",
            "crate::account_restart::sign_in_settles().await;",
            "this.restart_for_the_stored_account()",
        ],
    );
    // Both sign-ins of this window hold it from before their store until
    // their completion is done, whichever way it ends.
    for (finish, call) in [
        ("pub fn begin_device_sign_in(", "finish_sign_in(pending)"),
        (
            "pub fn sign_in_navigated(",
            "finish_browser_sign_in(&pending, &code)",
        ),
    ] {
        in_order(
            fn_body(finish),
            &[
                "let here = crate::account_restart::sign_in_here();\n            let result = teams_cli::auth::",
                call,
                "let _ = qt.queue(move |mut this| {",
                "let _here = here;",
                "refuse_second_personal()",
                "refuse_by_policy()",
                "restart_for_another_account()",
            ],
        );
    }
    assert_eq!(src.matches("teams_cli::auth::finish_").count(), 2);
    let stored = fn_body("fn restart_for_the_stored_account(");
    in_order(
        stored,
        &[
            "if crate::account_restart::restarting() {",
            "return;",
            "if !teams_cli::auth::pin::another_is_stored() {",
            "self.errors_speak();",
            "return;",
            "if self.as_mut().refuse_second_personal() || self.as_mut().refuse_by_policy() {",
            "self.errors_speak();",
            "return;",
            "if !crate::account_restart::begin_restart() {",
            "return;",
            ".say_restart(",
            "self.restart_when_free(teams_cli::auth::session(), false);",
        ],
    );
    assert!(!stored.contains("quit_application"), "{stored}");
    // The wait's end: only a refusal's waits for a call.
    let free = fn_body("fn restart_once_free(");
    assert!(free.contains("let call = call_holds && call_slot().lock().await.has_call();"));
    in_order(
        free,
        &[
            "if crate::account_restart::held_now() {",
            "Reason::AnotherAccount {",
            "drop_refused_sign_in(refused)",
            "} else {",
            "views_of_another_go();",
            "forget_another_accounts_state();",
            "RESTART.store(true",
        ],
    );
    // A restart in this window for its own sign-in says only that, too.
    in_order(
        fn_body("fn restart_for_another_account("),
        &[
            "begin_restart()",
            "self.as_mut().set_errors_quiet(true);",
            ".say_restart(",
            "RESTART.store(true",
        ],
    );
    // Every restart called off ends the quiet.
    let off: Vec<_> = src
        .split("crate::account_restart::cancel_restart();\n")
        .skip(1)
        .map(|after| after.lines().next().unwrap_or_default().trim())
        .collect();
    assert_eq!(off.len(), 3);
    for next in off {
        assert!(next.ends_with(".as_mut().errors_speak();"), "{next}");
    }
    // The window: its status line, its sign-in page and its toasts.
    let main = include_str!("../qml/Main.qml");
    for shown in main.lines().filter(|l| l.contains("backend.statusText")) {
        assert!(shown.contains("backend.errorsQuiet"), "{shown}");
    }
    let toast = &main[main.find("    function showToast(d) {").unwrap()..];
    in_order(
        &toast[..toast.find("\n    }\n").unwrap()],
        &[
            "if (backend.errorsQuiet && d.intent === \"error\") return",
            "toast.toastData = d",
        ],
    );
}
