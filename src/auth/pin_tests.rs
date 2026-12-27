// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Which sign-ins a request of this window takes ([`Config::of_window`]).
//! What takes them: client_net_tests (a client) and oauth_pin_net_tests
//! (minted tokens, a refresh, and the sign-ins themselves).

use super::*;
use crate::test_support::{ME_OID, MockServer, signed_in_config};

const OTHER_OID: &str = "99999999-2222-3333-4444-555555555555";

fn stored_as(server: &MockServer, oid: Option<&str>) {
    let mut c = signed_in_config();
    c.identity = oid.map(|o| crate::identity::AccountIdentity::work(o, None, None, None));
    server.sign_in_with(c);
}

#[test]
fn only_surely_another_accounts_sign_in_is_refused() {
    let server = MockServer::start();
    let upper = ME_OID.to_ascii_uppercase();
    // (what, what loads began for, the account stored, taken)
    type Row<'a> = (&'a str, &'a [Option<&'a str>], Option<&'a str>, bool);
    let rows: [Row; 7] = [
        (
            "nothing loaded (the command line)",
            &[],
            Some(OTHER_OID),
            true,
        ),
        ("the same account", &[Some(ME_OID)], Some(ME_OID), true),
        (
            "the same, written otherwise",
            &[Some(upper.as_str())],
            Some(ME_OID),
            true,
        ),
        ("another", &[Some(ME_OID)], Some(OTHER_OID), false),
        ("one that can't be told", &[Some(ME_OID)], None, true),
        (
            "told by a later load",
            &[None, Some(ME_OID)],
            Some(OTHER_OID),
            false,
        ),
        (
            "a later load that can't tell keeps the first",
            &[Some(ME_OID), None],
            Some(OTHER_OID),
            false,
        ),
    ];
    for (what, loads, stored, taken) in rows {
        forget_for_tests();
        for l in loads {
            assert!(load_begins(*l, 1), "{what}");
        }
        stored_as(&server, stored);
        match Config::of_window() {
            Ok(c) => {
                assert!(taken, "{what}: taken");
                assert_eq!(c.object_id().as_deref(), stored, "{what}");
            }
            Err(e) => {
                assert!(!taken, "{what}: refused");
                assert!(e.is::<AnotherAccount>(), "{what}: {e:#}");
            }
        }
        assert_eq!(another_is_stored(), !taken, "{what}");
    }
}

/// The first load couldn't tell its account (TASK-1322): one stored since
/// is its own in the same sign-in, renewed too (TASK-1357), and another's
/// in a new one, for which the desktop restarts whoever it is; so no
/// request goes out with it.
#[test]
fn after_a_load_that_couldnt_tell_only_the_same_sign_in_is_taken() {
    let server = MockServer::start();
    let sign_in = crate::auth::sign_in;
    // (Tests alongside sign in too: asked again where the sign-in moved on
    // in between.)
    let mut same = None;
    for _ in 0..1000 {
        let at = sign_in();
        forget_for_tests();
        assert!(load_begins(None, at));
        // (Its silent renewal: a new session of the same sign-in.)
        server.renew_sign_in();
        stored_as(&server, Some(ME_OID));
        let (taken, another) = (Config::of_window().is_ok(), another_is_stored());
        let own = first_loads_own(Some(ME_OID), sign_in());
        if sign_in() == at {
            same = Some((taken, another, own));
            break;
        }
    }
    assert_eq!(same, Some((true, false, true)), "the same sign-in");
    assert!(!first_loads_own(None, sign_in()), "nobody known");
    let at = sign_in();
    forget_for_tests();
    assert!(load_begins(None, at));
    crate::auth::oauth::sign_out_on_this_thread();
    stored_as(&server, None);
    assert!(Config::of_window().is_ok(), "one that can't be told");
    assert!(!another_is_stored());
    stored_as(&server, Some(ME_OID));
    let e = Config::of_window().unwrap_err();
    assert!(e.is::<AnotherAccount>(), "{e:#}");
    assert!(another_is_stored(), "a new sign-in");
    assert!(!first_loads_own(Some(ME_OID), sign_in()));
    // And a load then restarts, recording nothing.
    assert!(!load_begins(Some(ME_OID), sign_in()));
    assert_eq!(shown(), Some(None));
    // A load that knew its account asks no sign-in's number.
    forget_for_tests();
    assert!(load_begins(Some(ME_OID), sign_in()));
    assert!(!first_loads_own(Some(ME_OID), sign_in()));
}

/// A load for another account records nothing: the window stays the first
/// account's, whose sign-in is still the one taken.
#[test]
fn a_load_for_another_account_isnt_recorded() {
    let server = MockServer::start();
    stored_as(&server, Some(ME_OID));
    assert_eq!(shown(), None);
    assert!(load_begins(Some(ME_OID), 1));
    assert!(!load_begins(Some(OTHER_OID), 1));
    assert_eq!(shown(), Some(Some(ME_OID.to_string())));
    assert!(Config::of_window().is_ok());
}

/// One error, which names no account, and the desktop told each time
/// before it is returned.
#[test]
fn a_refusal_tells_the_desktop_and_names_nobody() {
    thread_local! {
        static TOLD: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    }
    on_refused(|| TOLD.with(|t| t.set(t.get() + 1)));
    let server = MockServer::start();
    stored_as(&server, Some(ME_OID));
    assert!(load_begins(Some(ME_OID), 1));
    assert!(Config::of_window().is_ok());
    assert_eq!(TOLD.with(std::cell::Cell::get), 0);
    stored_as(&server, Some(OTHER_OID));
    let e = Config::of_window().unwrap_err();
    assert_eq!(TOLD.with(std::cell::Cell::get), 1);
    assert_eq!(
        format!("{e:#}"),
        "Another account signed in here: OST is restarting for it"
    );
    assert!(Config::of_window().is_err());
    assert_eq!(TOLD.with(std::cell::Cell::get), 2);
    // The first account back: its requests go again.
    stored_as(&server, Some(ME_OID));
    assert!(Config::of_window().is_ok());
    assert_eq!(TOLD.with(std::cell::Cell::get), 2);
}

/// Nothing in teams_cli records an account: the command line tool and the
/// terminal UI sign in as one account and then another in one process.
#[test]
fn only_the_desktop_records_an_account() {
    fn rs(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        for e in std::fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                rs(&p, out);
            } else if p.extension().is_some_and(|x| x == "rs") {
                out.push(p);
            }
        }
    }
    let mut files = Vec::new();
    rs(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut files,
    );
    assert!(files.len() > 100, "{}", files.len());
    let calls: Vec<_> = files
        .iter()
        .filter(|p| !p.to_string_lossy().contains("_tests"))
        .filter(|p| {
            std::fs::read_to_string(p)
                .unwrap()
                .contains("pin::load_begins(")
        })
        .collect();
    assert!(calls.is_empty(), "{calls:?}");
}
