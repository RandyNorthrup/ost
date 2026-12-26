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

#[test]
fn a_policy_refusal_drops_the_sockets_pushes_until_the_same_account_signs_in() {
    let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    *SHOWN_FOR.lock().unwrap_or_else(|e| e.into_inner()) = None;
    assert_eq!(
        load_begins(Some(&A_OID.to_ascii_uppercase())),
        LoadBegins::Go
    );
    PUSHES_DROPPED.store(false, Ordering::SeqCst);
    assert!(!pushes_dropped());
    // Refused by the organization's policy: nobody is signed in.
    drop_pushes();
    assert!(pushes_dropped(), "dropped from the refusal");
    // Another account: OST restarts, and they stay dropped until it does.
    assert_eq!(after_sign_in(Some(B_OID)), AfterSignIn::Restart);
    assert!(pushes_dropped(), "still dropped while it restarts");
    // The same account again: they flow again, no restart, and the outbox
    // the dropped connects would have replayed is replayed (resumed).
    assert_eq!(
        after_sign_in(Some(A_OID)),
        AfterSignIn::Go { resumed: true }
    );
    assert!(!pushes_dropped(), "the same account's pushes flow again");
    // A sign-in with nothing dropped (an ended session renewed): as before.
    assert_eq!(
        after_sign_in(Some(A_OID)),
        AfterSignIn::Go { resumed: false }
    );
    *SHOWN_FOR.lock().unwrap() = None;
}

#[test]
fn while_dropped_only_our_calls_events_go_on() {
    use CallPush::*;
    // (dropped, a call's event, what it is to our calls, a call we have)
    // -> taken
    let rows = [
        (
            "a refusal with a call up: a new call's invitation",
            (true, true, Invitation, true),
            false,
        ),
        (
            "a refusal with a call up: its end, roster or mute",
            (true, true, OfOurs, true),
            true,
        ),
        (
            "a refusal with only a held call: its end",
            (true, true, OfOurs, true),
            true,
        ),
        (
            "a refusal with a call up: another call's end",
            (true, true, OfAnother, true),
            false,
        ),
        (
            "a refusal with a call up: an event naming no call",
            (true, true, Unnamed, true),
            true,
        ),
        (
            "a refusal without a call: an event naming no call",
            (true, true, Unnamed, false),
            false,
        ),
        (
            "a refusal without a call: no ring",
            (true, true, Invitation, false),
            false,
        ),
        (
            "a refusal with a call up: a chat push",
            (true, false, Unnamed, true),
            false,
        ),
        (
            "a refusal without a call: no chat push",
            (true, false, Unnamed, false),
            false,
        ),
        // An ended session drops nothing: as in 0.6.6.
        (
            "no refusal: an invitation rings",
            (false, true, Invitation, false),
            true,
        ),
        (
            "no refusal: an invitation over a call",
            (false, true, Invitation, true),
            true,
        ),
        (
            "no refusal: a chat push",
            (false, false, Unnamed, false),
            true,
        ),
    ];
    for (row, (dropped, is_call, push, have_call), taken) in rows {
        assert_eq!(passes(dropped, is_call, push, have_call), taken, "{row}");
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
    // The restart: once, the call ended first, then the restart itself.
    let f = &src[src.find("fn restart_for_another_account(").unwrap()..];
    let f = &f[..f.find("\n    }\n").unwrap()];
    let once = f.find("begin_restart()").expect("once");
    let hang = f.find("c.hang_up()").expect("the call ended");
    let restart = f.find("RESTART.store(true").expect("restart");
    let quit = f.find("quit_application()").expect("quit");
    assert!(once < hang && hang < restart && restart < quit);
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
        .find("crate::account_restart::load_begins(oid.as_deref())")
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
        check.contains("(slot.push_of(&ev.json), slot.has_call())")
            && check.contains("passes(true, is_call, push, have_call)"),
        "our calls keep their events, by what each event is: {check}"
    );
    let fn_body = |name: &str| {
        let r = &src[src.find(name).unwrap()..];
        &r[..r.find("\n    }\n").unwrap()]
    };
    assert!(
        fn_body("pub(super) fn refuse_by_policy(")
            .contains("crate::account_restart::drop_pushes();"),
        "the policy refusal drops"
    );
    assert!(
        !fn_body("pub(super) fn refuse_second_personal(").contains("drop_pushes"),
        "a second personal account's refusal drops nothing"
    );
    assert_eq!(
        src.matches("crate::account_restart::drop_pushes();")
            .count(),
        1
    );
    // An ended session drops nothing: a call keeps its events, as in 0.6.6.
    let ended = src
        .find("\"the account's session ended: signing in again\"")
        .unwrap();
    assert!(!src[ended..ended + 600].contains("drop_pushes"));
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
    assert!(cmd.contains("if account_restart::restarting() {"));
    assert!(cmd.contains("cmd.env(account_restart::RESTARTED_ENV, \"1\");"));
    let src = include_str!("backend_qobject.rs");
    let start = &src[src.find("    pub fn start(").unwrap()..];
    let start = &start[..start.find("\n    }\n").unwrap()];
    let sign_in = start.rfind("self.as_mut().begin_sign_in();").unwrap();
    let why = start
        .find("restarted_for_another_account()")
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
        *SHOWN_FOR.lock().unwrap_or_else(|e| e.into_inner()) = None;
        PUSHES_DROPPED.store(false, Ordering::SeqCst);
        // A load begins for A (refresh).
        if records {
            assert_eq!(load_begins(Some(A_OID)), LoadBegins::Go, "{row}");
        }
        assert_eq!(after_sign_in(Some(now)), does, "{row}");
    }
    *SHOWN_FOR.lock().unwrap_or_else(|e| e.into_inner()) = None;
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
        *SHOWN_FOR.lock().unwrap_or_else(|e| e.into_inner()) = None;
        PUSHES_DROPPED.store(false, Ordering::SeqCst);
    };
    let recorded = || SHOWN_FOR.lock().unwrap_or_else(|e| e.into_inner()).clone();
    // A loaded, then a reload with B stored.
    fresh();
    assert_eq!(load_begins(Some(A_OID)), LoadBegins::Go, "A's first load");
    assert_eq!(
        load_begins(Some(B_OID)),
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
    assert_eq!(load_begins(Some(A_OID)), LoadBegins::Go);
    assert_eq!(
        load_begins(None),
        LoadBegins::Go,
        "A, then a reload unknown"
    );
    assert_eq!(
        recorded(),
        Some(Some(A_OID.to_string())),
        "the record stays A"
    );
    assert_eq!(
        after_sign_in(Some(B_OID)),
        AfterSignIn::Restart,
        "then B's completion"
    );
    // A loaded, a reload with A.
    fresh();
    assert_eq!(load_begins(Some(A_OID)), LoadBegins::Go);
    assert_eq!(
        load_begins(Some(&A_OID.to_ascii_uppercase())),
        LoadBegins::Go,
        "A, then A"
    );
    // The start's first load: nothing recorded, whoever it is.
    for first in [Some(B_OID), None] {
        fresh();
        assert_eq!(load_begins(first), LoadBegins::Go, "the start's first load");
    }
    fresh();
}
