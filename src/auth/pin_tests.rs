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

/// What reads the sign-in itself, with no client and no minted token: a
/// call, a meeting ID, a meeting's captcha and roster, the token of the
/// pictures, and what an embedded app is told. None of it goes by another
/// account's than the window's, and nothing is sent.
#[tokio::test]
async fn what_reads_the_sign_in_itself_never_goes_by_another_accounts() {
    use crate::calling::{join_checks, live_roster::LiveRoster, outgoing};
    const CONV: &str = "https://api.flightproxy.teams.microsoft.com/api/v2/ep/conv/1";
    let server = MockServer::start();
    stored_as(&server, Some(ME_OID));
    assert!(load_begins(Some(ME_OID), 1));
    let told = crate::auth::broker::stored_account().unwrap();
    assert_eq!(told.oid, ME_OID);
    stored_as(&server, Some(OTHER_OID));
    assert!(crate::auth::broker::stored_account().is_none());
    let never = || tokio::sync::oneshot::channel().1;
    let link = outgoing::MeetingLink {
        thread_id: "19:meeting_x@thread.v2".into(),
        message_id: "0".into(),
        organizer_id: None,
        tenant_id: None,
        meeting_data: None,
    };
    let refused: [(&str, anyhow::Result<()>); 8] = [
        (
            "a call",
            outgoing::place_call_tagged("19:c@thread.v2", "8:orgid:x", "tag", never())
                .await
                .map(|_| ()),
        ),
        (
            "a meeting's conversation after its call",
            outgoing::keep_conversation("https://teams.microsoft.com/l/meetup-join/x", &link, CONV)
                .await
                .map(|_| ()),
        ),
        (
            "a test call",
            outgoing::start_test_call(never()).await.map(|_| ()),
        ),
        (
            "a voicemail greeting",
            outgoing::call_own_voicemail(never()).await.map(|_| ()),
        ),
        (
            "a call to the attendant",
            outgoing::call_personal_attendant(never()).await.map(|_| ()),
        ),
        (
            "a meeting ID",
            outgoing::resolve_meeting_id("123 456 789", "abc")
                .await
                .map(|_| ()),
        ),
        (
            "a captcha",
            join_checks::fetch_captcha_signed_in(join_checks::CaptchaKind::Visual, "en-us")
                .await
                .map(|_| ()),
        ),
        (
            "a roster",
            LiveRoster::subscribe("19:chat@thread.v2", CONV, "call-1")
                .await
                .map(|_| ()),
        ),
    ];
    for (what, r) in refused {
        let e = r.expect_err(what);
        assert!(e.is::<AnotherAccount>(), "{what}: {e:#}");
    }
    // (A personal account's token of the pictures is its own primary one:
    // read, not minted.)
    let mut c = signed_in_config();
    c.set_identity(crate::identity::AccountIdentity {
        kind: crate::identity::AccountKind::Personal,
        mri: "8:live:.cid.abc".into(),
        object_id: OTHER_OID.into(),
        tenant_id: None,
        display_name: None,
        upn: None,
    });
    server.sign_in_with(c);
    let e = crate::api::directory::middle_tier_token()
        .await
        .unwrap_err();
    assert!(e.is::<AnotherAccount>(), "{e:#}");
    assert!(server.requests().is_empty(), "{:?}", server.requests());
}

/// The Rust sources under `dir` (of the repository) but the tests', as
/// (path, text); each file's test modules are cut out.
fn sources(dir: &str) -> Vec<(String, String)> {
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
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    rs(&root.join(dir), &mut files);
    assert!(files.len() > 100, "{dir}: {}", files.len());
    files.sort();
    files
        .iter()
        .map(|p| {
            let name = p.strip_prefix(root).unwrap().to_string_lossy();
            (name.into_owned(), std::fs::read_to_string(p).unwrap())
        })
        .filter(|(name, _)| !name.ends_with("_tests.rs") && !name.ends_with("test_support.rs"))
        .map(|(name, text)| {
            let mut kept = String::new();
            let mut lines = text.lines().peekable();
            while let Some(line) = lines.next() {
                if line.starts_with("#[cfg(") && line.contains("test") {
                    while lines.next_if(|l| l.starts_with("#[")).is_some() {}
                    if lines
                        .peek()
                        .is_some_and(|l| l.contains("mod ") && l.ends_with('{'))
                    {
                        lines.by_ref().find(|l| *l == "}");
                        continue;
                    }
                }
                kept.push_str(line);
                kept.push('\n');
            }
            (name, kept)
        })
        .collect()
}

/// Nothing in teams_cli records an account: the command line tool and the
/// terminal UI sign in as one account and then another in one process.
#[test]
fn only_the_desktop_records_an_account() {
    let calls: Vec<_> = sources("src")
        .into_iter()
        .filter(|(_, text)| text.contains("pin::load_begins("))
        .map(|(name, _)| name)
        .collect();
    assert!(calls.is_empty(), "{calls:?}");
}

/// Every function that reads the stored sign-in as it is, past
/// [`Config::of_window`], and why it needn't be this window's account's:
/// nothing of it goes into a request.
const AS_STORED: [(&str, &str, &str); 40] = [
    // The engine.
    (
        "src/api/client.rs",
        "as_stored",
        "only what is known of the account, for what is shown",
    ),
    ("src/api/presence.rs", "current", KIND),
    ("src/api/presence.rs", "signed_in_personal", KIND),
    ("src/auth/oauth.rs", "browser_renewal_due", RENEWAL),
    ("src/auth/oauth.rs", "browser_renewal_due_within", RENEWAL),
    ("src/auth/oauth.rs", "browser_session", KIND),
    ("src/auth/oauth.rs", "browser_sign_in", KIND),
    ("src/auth/oauth.rs", "clear_tokens", ENDS),
    ("src/auth/oauth.rs", "drop_refused_tokens", ENDS),
    ("src/auth/oauth.rs", "end_stored_sign_in", ENDS),
    (
        "src/auth/oauth.rs",
        "has_credentials",
        "whether anything is stored",
    ),
    ("src/auth/oauth.rs", "login", COMMAND_LINE),
    ("src/auth/oauth.rs", "logout", COMMAND_LINE),
    ("src/auth/oauth.rs", "personal_session", KIND),
    (
        "src/auth/oauth.rs",
        "save_license_details",
        "written only in the session the details were read in",
    ),
    ("src/auth/oauth.rs", "save_sign_in", SIGN_IN),
    (
        "src/auth/oauth.rs",
        "session_account",
        "whether the one whose tokens were refused is still stored",
    ),
    ("src/auth/oauth.rs", "status", COMMAND_LINE),
    ("src/auth/oauth.rs", "store_personal_sign_in", SIGN_IN),
    ("src/auth/oauth.rs", "store_sign_in", SIGN_IN),
    ("src/auth/pin.rs", "another_is_stored", "the check itself"),
    (
        "src/calling/call_account.rs",
        "store",
        "taken only when it is the call's own account's",
    ),
    ("src/calling/call_test.rs", "run_call_test", COMMAND_LINE),
    ("src/calling/consumer.rs", "is_personal", KIND),
    (
        "src/config/mod.rs",
        "load_without_held",
        "taken only when it is the same account's (stored_instead)",
    ),
    (
        "src/config/mod.rs",
        "load_without_held",
        "the same, with what was held for the keyring let go",
    ),
    (
        "src/config/mod.rs",
        "set_allow_token_file",
        "a setting of this device",
    ),
    ("src/trouter/mod.rs", "listen_with", KIND),
    // The desktop.
    ("desktop/src/backend.rs", "account_policy_refusal", SIGN_IN),
    (
        "desktop/src/backend.rs",
        "config_self_mri",
        "compared with whose the kept views are",
    ),
    (
        "desktop/src/backend.rs",
        "forget_another_accounts_state",
        SIGN_IN,
    ),
    (
        "desktop/src/backend.rs",
        "signed_in_account",
        "compared with whose a kept cancel is; its client is checked",
    ),
    (
        "desktop/src/backend_chat.rs",
        "drafts_list_still_ours",
        "compared with whose the drafts read are",
    ),
    (
        "desktop/src/backend_qobject.rs",
        "refresh",
        "whom the load that begins is for: recorded, or a restart",
    ),
    (
        "desktop/src/backend_qobject.rs",
        "refresh",
        "compared with who signed out: another one's masking stays closed",
    ),
    (
        "desktop/src/backend_qobject.rs",
        "refuse_second_personal",
        SIGN_IN,
    ),
    (
        "desktop/src/backend_qobject.rs",
        "restart_for_another_account",
        SIGN_IN,
    ),
    ("desktop/src/backend_qobject.rs", "sign_out", ENDS),
    (
        "desktop/src/backend_qobject.rs",
        "start",
        "nothing is loaded yet",
    ),
    (
        "desktop/src/backend_qobject.rs",
        "token_storage_json",
        "a setting of this device",
    ),
];
const KIND: &str = "which kind of account: what it leads to takes its token from a checked read";
const RENEWAL: &str = "when the stored sign-in's renewal is due";
const ENDS: &str = "the stored sign-in ends, whose ever it is";
const COMMAND_LINE: &str = "the command line: no window";
const SIGN_IN: &str = "a sign-in stored or checked: it is about the new account";

/// The client of the sign-in as it is stored could send with its tokens. Its
/// one caller only asks it what is known (whether Seen is shown); another
/// one makes its client with `TeamsClient::new`.
#[test]
fn a_client_as_stored_is_only_asked_what_is_known() {
    let calls: Vec<_> = sources("src")
        .into_iter()
        .map(|(name, text)| (name, text.matches("::as_stored(").count()))
        .filter(|(_, n)| *n > 0)
        .collect();
    assert_eq!(calls, [("src/api/receipts_policy.rs".to_string(), 1)]);
}

/// A read of the stored sign-in that isn't on the list, or a second one in
/// a function that is, is red: it reads [`Config::of_window`], or says here
/// why it needn't.
#[test]
fn every_other_reader_of_the_stored_sign_in_says_why() {
    let name_of = |line: &str| -> Option<String> {
        let mut l = line.trim_start();
        if let Some(r) = l.strip_prefix("pub") {
            l = match r.strip_prefix('(') {
                Some(r) => r.split_once(") ")?.1,
                None => r.strip_prefix(' ')?,
            };
        }
        for word in ["const ", "async ", "unsafe "] {
            l = l.strip_prefix(word).unwrap_or(l);
        }
        let name = l.strip_prefix("fn ")?;
        Some(name.split(['(', '<']).next()?.to_string())
    };
    let mut found: Vec<(String, String)> = Vec::new();
    let mut checked = 0;
    for (file, text) in sources("src").into_iter().chain(sources("desktop/src")) {
        let mut function = String::new();
        for line in text.lines() {
            if let Some(name) = name_of(line) {
                function = name;
            }
            if line.trim_start().starts_with("//") {
                continue;
            }
            for _ in line
                .matches("Config::load()")
                .chain(line.matches("Config::shared()"))
            {
                found.push((file.clone(), function.clone()));
            }
            checked += line.matches("Config::of_window()").count();
        }
    }
    found.sort();
    let mut listed: Vec<(String, String)> = AS_STORED
        .iter()
        .map(|(file, function, why)| {
            assert!(!why.is_empty());
            (file.to_string(), function.to_string())
        })
        .collect();
    listed.sort();
    let new: Vec<_> = found.iter().filter(|f| !listed.contains(f)).collect();
    assert!(new.is_empty(), "read as stored, not on the list: {new:?}");
    assert_eq!(found, listed, "the list and the sources");
    // (The search sees the readers there are.)
    assert!(checked > 40, "{checked}");
}
