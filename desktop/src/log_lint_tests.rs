// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! What OST writes in its log at info and above (the file people attach
//! to bug reports) carries no account content: no file paths, titles,
//! names, typed text, answers' bodies or links with their query
//! (TASK-0995). A log line gets a length, a file type, a count or an id
//! instead. This test reads every `tracing::info!/warn!/error!` call in
//! both crates and fails on one that formats such a value; the calls
//! reviewed as safe (OST's own files and folders, fixed names, the
//! services' error codes) are counted below, so a new one fails until it's
//! reviewed. (Whitespace is ignored when matching.)

use crate::source_scan_tests::code_only;

/// What marks a value that can be account content.
const CONTENT: &[&str] = &[
    ".display()",
    "path=%",
    "%title",
    "title=%",
    "name=%",
    "query=%",
    "%text",
    "text=%",
    "answer=%",
    "body=%",
    "topic={",
    "%url",
    "url=%",
    "$search",
];

/// Reviewed: (file, mark, how many). OST's own state, cache and model
/// paths; fixed file names in Downloads; a Rooms device's or a room
/// remote command's name; the services' error texts and codes; a push's
/// endpoint (no body).
const REVIEWED: &[(&str, &str, usize)] = &[
    ("desktop/src/backend.rs", "%text", 3),
    ("desktop/src/backend.rs", ".display()", 6),
    ("desktop/src/backend.rs", "name=%", 1),
    ("desktop/src/backend.rs", "path=%", 1),
    ("desktop/src/backend_qobject.rs", "%title", 2),
    ("desktop/src/call_waiting.rs", "%text", 1),
    ("desktop/src/launcher_badge.rs", ".display()", 1),
    ("desktop/src/room_remote.rs", "name=%", 1),
    ("src/api/biometric.rs", "%text", 1),
    ("src/api/biometric.rs", "body=%", 1),
    ("src/api/calendar.rs", "%text", 1),
    ("src/api/calendar.rs", "answer=%", 1),
    ("src/api/meeting_notes.rs", "answer=%", 1),
    ("src/api/outbox.rs", ".display()", 1),
    ("src/auth/oauth.rs", ".display()", 1),
    ("src/calling/outgoing.rs", "body=%", 1),
    ("src/calling/recording.rs", ".display()", 2),
    ("src/calling/sign_detection.rs", ".display()", 3),
    ("src/calling/sign_detection.rs", "path=%", 3),
    ("src/calling/voice_isolation.rs", ".display()", 3),
    ("src/calling/voice_isolation.rs", "path=%", 3),
    ("src/policy.rs", ".display()", 1),
    ("src/private_fs.rs", ".display()", 3),
    // (The per-profile state files removed at sign-out: OST's own folder,
    // fixed names, TASK-1222; moved here from backend.rs and oauth.rs.)
    ("src/profile_state.rs", ".display()", 1),
    ("src/trouter/mod.rs", "url=%", 1),
    // (A kept Trouter endpoint's own file in OST's profile folder, removed
    // at sign-out: fixed names, TASK-0823.)
    ("src/trouter/v4c.rs", ".display()", 1),
];

fn rust_files(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            rust_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// Info and above: what the log file holds unless somebody asks for more.
const USUAL: &[&str] = &["tracing::info!(", "tracing::warn!(", "tracing::error!("];
const EVERY: &[&str] = &[
    "tracing::trace!(",
    "tracing::debug!(",
    "tracing::info!(",
    "tracing::warn!(",
    "tracing::error!(",
];

/// Each log call's text, whitespace removed. Where a call starts and ends
/// is read from the code alone (a parenthesis in its message ends nothing);
/// its text is the source's own, message and all.
fn log_calls(src: &str, macros: &[&str]) -> Vec<String> {
    let code = code_only(src);
    let mut calls = Vec::new();
    for mac in macros {
        for (k, _) in code.match_indices(mac) {
            let mut depth = 1;
            let args = k + mac.len();
            let end = code[args..]
                .bytes()
                .position(|c| {
                    match c {
                        b'(' => depth += 1,
                        b')' => depth -= 1,
                        _ => {}
                    }
                    depth == 0
                })
                .map_or(code.len(), |i| args + i + 1);
            calls.push(src[k..end].split_whitespace().collect());
        }
    }
    calls
}

/// Both crates' own code (no tests), each file with its path.
fn sources() -> Vec<(String, String)> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut files = Vec::new();
    rust_files(&root.join("src"), &mut files);
    rust_files(&root.join("desktop/src"), &mut files);
    files
        .iter()
        .map(|f| {
            let rel = f.strip_prefix(&root).unwrap().to_string_lossy();
            (rel.replace('\\', "/"), f)
        })
        .filter(|(rel, _)| !rel.contains("test"))
        .map(|(rel, f)| (rel, std::fs::read_to_string(f).unwrap()))
        .collect()
}

#[test]
fn log_lines_carry_no_account_content() {
    let mut found = std::collections::BTreeMap::new();
    for (rel, src) in sources() {
        for call in log_calls(&src, USUAL) {
            for &mark in CONTENT {
                let n = call.matches(mark).count();
                if n > 0 {
                    *found.entry((rel.clone(), mark)).or_insert(0) += n;
                }
            }
        }
    }
    let reviewed: std::collections::BTreeMap<(String, &str), usize> = REVIEWED
        .iter()
        .map(|(f, m, n)| ((f.to_string(), *m), *n))
        .collect();
    let new: Vec<_> = found
        .iter()
        .filter(|(k, n)| reviewed.get(*k).is_none_or(|r| *n > r))
        .collect();
    assert!(
        new.is_empty(),
        "log lines that may carry account content (log a length, a file type or an id instead, or review and count it in REVIEWED): {new:?}"
    );
}

/// The check itself: a path, a title and typed text are seen.
#[test]
fn the_check_sees_what_it_looks_for() {
    let src = r#"tracing::info!(path = %p.display(), "saved"); tracing::warn!(%title, q = 1); tracing::info!(
        query = %q,
        "x"
    ); tracing::info!(len = t.len(), "fine");"#;
    let calls = log_calls(src, USUAL);
    assert_eq!(calls.len(), 4);
    let marked = |c: &String| CONTENT.iter().any(|m| c.contains(m));
    assert_eq!(calls.iter().filter(|c| marked(c)).count(), 3);
}

/// A parenthesis in a call's message, a character or a comment beside it
/// neither ends the call early, hiding what follows, nor carries it on into
/// the next; a call that only stands in a string or a comment is none.
#[test]
fn a_parenthesis_in_a_message_hides_nothing_behind_it() {
    let cases: [(&str, &[&str]); 8] = [
        (
            r#"tracing::info!("a :) b", x = 1, title = %t);"#,
            &[r#"tracing::info!("a:)b",x=1,title=%t)"#],
        ),
        (
            r#"tracing::warn!(n = 1, "open ( here"); f(%text);"#,
            &[r#"tracing::warn!(n=1,"open(here")"#],
        ),
        (
            "tracing::error!(/* ) */ query = %q);",
            &["tracing::error!(/*)*/query=%q)"],
        ),
        (
            "tracing::info!(n = 2 // (\n); f(%text);",
            &["tracing::info!(n=2//()"],
        ),
        (
            "tracing::info!(c = ')', title = %t);",
            &["tracing::info!(c=')',title=%t)"],
        ),
        (
            "tracing::info!(c = '('); f(%text);",
            &["tracing::info!(c='(')"],
        ),
        (r#"let s = "tracing::info!(%title)";"#, &[]),
        ("f(); // tracing::info!(%title)", &[]),
    ];
    let wrong: Vec<&str> = cases
        .iter()
        .filter(|(src, calls)| log_calls(src, USUAL) != *calls)
        .map(|(src, _)| *src)
        .collect();
    assert!(wrong.is_empty(), "read wrong: {wrong:#?}");
}

/// Modules of src/api that ask SharePoint: when it refuses, their errors
/// carry its own words (`sharing::Refusal`), which can name files, sites
/// and people. A log line gets its status and error code
/// (`client::log_error`, `Refusal::for_log`, `files_logic::log_failure`),
/// at every level (TASK-1248).
const SHAREPOINT: [&str; 16] = [
    "sharing",
    "share_members",
    "copy_jobs",
    "create_files",
    "quick_access",
    "recent_files",
    "shared_files",
    "recommended",
    "list_rows",
    "item_details",
    "versions",
    "playlists",
    "zip_download",
    "cloud_attach",
    "live_share",
    "loop_page",
];

/// Functions elsewhere that pass such an error on.
const PASS_ON: &[&str] = &[
    "drive_place(",
    "drive::by_people(",
    "drive::favorite_ids(",
    "drive::favorites(",
    "drive::listed_favorite(",
    "drive::recent(",
    "drive::set_favorite(",
    "drive::set_favorite_by_url(",
    "drive::shared_with_me(",
    "files::upload_for_chat(",
    "files::upload_opened_for_chat(",
];

/// Reviewed: (file, how many) errors of other services, logged as they are
/// by a function that also asks SharePoint.
const OTHER_SERVICES: &[(&str, usize)] = &[
    ("desktop/src/backend.rs", 1),
    ("desktop/src/backend_app_host.rs", 7),
    ("desktop/src/backend_files.rs", 1),
    ("desktop/src/backend_qobject.rs", 11),
    ("src/api/live_share.rs", 1),
    ("src/api/loop_page.rs", 1),
];

/// Whether a line of code opens a function.
fn opens_function(code: &str) -> bool {
    let mut rest = code;
    if let Some(r) = rest.strip_prefix("pub") {
        let after = r.strip_prefix('(').and_then(|r| r.split_once(')'));
        rest = after.map_or(r, |(_, r)| r).trim_start();
    }
    for word in ["const ", "async ", "unsafe "] {
        rest = rest.strip_prefix(word).unwrap_or(rest);
    }
    rest.starts_with("fn ")
}

/// `src` cut at each function that isn't inside another one.
fn functions(src: &str) -> Vec<&str> {
    let mut starts = Vec::new();
    let mut at = 0;
    for line in src.split_inclusive('\n') {
        let code = line.trim_start();
        if line.len() - code.len() <= 4 && opens_function(code) {
            starts.push(at);
        }
        at += line.len();
    }
    starts.push(src.len());
    starts.windows(2).map(|w| &src[w[0]..w[1]]).collect()
}

/// Whether `function` calls a function of one of [`SHAREPOINT`]'s modules,
/// or one of [`PASS_ON`].
fn asks_sharepoint(function: &str) -> bool {
    PASS_ON.iter().any(|f| function.contains(f))
        || SHAREPOINT.iter().any(|m| {
            let path = format!("{m}::");
            function.match_indices(&path).any(|(i, _)| {
                let before = function[..i].chars().next_back();
                let name = function[i + path.len()..].trim_start_matches(|c: char| {
                    c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'
                });
                before.is_none_or(|c| !c.is_alphanumeric() && c != '_')
                    && name.len() < function.len() - i - path.len()
                    && name.starts_with('(')
            })
        })
}

/// Whether a log call writes an error in its own words.
fn quotes_an_error(call: &str) -> bool {
    let word = |c: char| c.is_alphanumeric() || c == '_';
    [
        "short_error(",
        "display_error(",
        "{e}",
        "{e:",
        "{err}",
        "{err:",
        "{:#}",
    ]
    .iter()
    .any(|m| call.contains(m))
        || ["%e", "?e", "%err", "?err"]
            .iter()
            .any(|m| call.split(m).skip(1).any(|rest| !rest.starts_with(word)))
}

/// The log calls of a file that may write SharePoint's own words.
fn sharepoints_words(rel: &str, src: &str) -> Vec<String> {
    let own = SHAREPOINT.iter().any(|m| rel == format!("src/api/{m}.rs"));
    functions(src)
        .into_iter()
        .filter(|f| own || asks_sharepoint(f))
        .flat_map(|f| log_calls(f, EVERY))
        .filter(|c| quotes_an_error(c))
        .collect()
}

#[test]
fn sharepoints_own_words_stay_out_of_the_log() {
    let sources = sources();
    let new: Vec<_> = sources
        .iter()
        .map(|(rel, src)| (rel, sharepoints_words(rel, src)))
        .filter(|(rel, calls)| {
            let reviewed = OTHER_SERVICES.iter().find(|(f, _)| f == rel);
            calls.len() > reviewed.map_or(0, |(_, n)| *n)
        })
        .collect();
    assert!(
        new.is_empty(),
        "log lines that may carry what SharePoint said (log client::log_error, or review and count them in OTHER_SERVICES when no error of theirs is SharePoint's): {new:#?}"
    );
}

/// The check itself: an error in its own words is seen, at any level, in a
/// function that asks SharePoint and in its modules; a status and code, and
/// other functions, are left alone.
#[test]
fn the_sharepoint_check_sees_what_it_looks_for() {
    let asks = "api::sharing::get(&url).await";
    let body = |ask: &str, log: &str| {
        format!(
            "impl X {{\n    pub(crate) async fn one() {{\n        let r = {ask};\n        {log};\n    }}\n}}\n"
        )
    };
    let seen = |ask: &str, log: &str| sharepoints_words("desktop/src/x.rs", &body(ask, log)).len();
    for log in [
        "tracing::warn!(\"rows: {e:#}\")",
        "tracing::debug!(\"rows: {}\", short_error(&e))",
        "tracing::info!(error = %e, \"rows\")",
    ] {
        assert_eq!(seen(asks, log), 1, "{log}");
        assert_eq!(seen("drive_place(&view).await", log), 1, "{log}");
        assert_eq!(seen("api::chat::list(&url).await", log), 0, "{log}");
        assert_eq!(seen("xsharing::get(&url).await", log), 0, "{log}");
        let own = body("post(&url).await", log);
        assert_eq!(sharepoints_words("src/api/sharing.rs", &own).len(), 1);
    }
    for log in [
        "tracing::warn!(\"rows: {}\", api::client::log_error(&e, 200))",
        "tracing::warn!(?event, \"rows\")",
        "tracing::warn!(rows = list.len(), \"rows\")",
    ] {
        assert_eq!(seen(asks, log), 0, "{log}");
    }
    // One function's request doesn't taint the next one's log line.
    let two = body(asks, "ok()") + &body("ok()", "tracing::warn!(\"rows: {e:#}\")");
    assert_eq!(sharepoints_words("desktop/src/x.rs", &two).len(), 0);
}
