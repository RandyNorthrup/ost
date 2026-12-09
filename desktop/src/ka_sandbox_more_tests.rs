// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! ka_sandbox's host side with stand-in children (`sh`): how a sandbox
//! that misbehaves or can't start is reported, and its exit wording.

use super::*;
use std::os::unix::process::ExitStatusExt;

fn bounds() -> Bounds {
    Bounds {
        max_calls: 10,
        parallel: 2,
        call_timeout: Duration::from_secs(5),
    }
}

fn plan() -> Plan {
    Plan {
        code: "return 1".into(),
        timeout_ms: 10_000,
        ..Default::default()
    }
}

/// A child that runs `script` under sh.
fn sh(script: &str) -> tokio::process::Command {
    let mut c = tokio::process::Command::new("sh");
    c.arg("-c").arg(script);
    c
}

async fn run_child(cmd: tokio::process::Command) -> Run {
    run(
        cmd,
        plan(),
        bounds(),
        |_| true,
        |c: Call| async move {
            CallResult {
                call_id: c.call_id,
                success: true,
                result_json: Some("1".into()),
                error_json: None,
            }
        },
    )
    .await
}

#[test]
fn exits_are_told_by_code_or_signal() {
    let status = |raw: i32| std::process::ExitStatus::from_raw(raw);
    assert_eq!(exit_text(status(3 << 8)), "exit code 3");
    assert_eq!(exit_text(status(0)), "exit code 0");
    assert_eq!(
        exit_text(status(libc::SIGSYS)),
        "killed by SIGSYS: a system call the sandbox forbids"
    );
    assert_eq!(
        exit_text(status(libc::SIGXCPU)),
        "killed by SIGXCPU: its CPU time limit"
    );
    assert_eq!(exit_text(status(libc::SIGSEGV)), "killed by SIGSEGV");
    assert_eq!(exit_text(status(libc::SIGABRT)), "killed by SIGABRT");
    assert_eq!(exit_text(status(libc::SIGKILL)), "killed by SIGKILL");
    assert_eq!(exit_text(status(libc::SIGTERM)), "killed by signal 15");
}

#[test]
fn tool_errors_are_teams_shape() {
    let v: serde_json::Value = serde_json::from_str(&error_json(
        "TIMEOUT",
        "The call took too long.",
        "files.read",
    ))
    .unwrap();
    assert_eq!(
        v,
        serde_json::json!({"code": "TIMEOUT", "message": "The call took too long.",
            "isExpected": true, "isBadLlmInput": true, "retriable": false,
            "primitivePath": "files.read", "failureOrigin": "primitive"})
    );
}

/// The sandbox's environment is only the loader path and the time zone,
/// in `/`.
#[test]
fn the_sandbox_command_starts_clean() {
    let c = command_for("/bin/true".into());
    let c = c.as_std();
    assert_eq!(c.get_program(), "/bin/true");
    assert_eq!(c.get_current_dir(), Some(std::path::Path::new("/")));
    let names: Vec<String> = c
        .get_envs()
        .map(|(k, _)| k.to_string_lossy().into_owned())
        .collect();
    assert!(
        names.iter().all(|k| k == "LD_LIBRARY_PATH" || k == "TZ"),
        "{names:?}"
    );
    let prod = command().unwrap();
    let args: Vec<_> = prod.as_std().get_args().collect();
    assert_eq!(args, [CHILD_FLAG]);
}

#[tokio::test]
async fn a_sandbox_that_cant_start_says_so() {
    let run = run_child(tokio::process::Command::new("/nonexistent/ost-sandbox")).await;
    assert!(!run.finish.success);
    assert_eq!(run.finish.failure_reason, "sandboxInitialization");
    assert!(
        run.finish
            .message
            .starts_with("The sandbox could not start: "),
        "{}",
        run.finish.message
    );
    assert_eq!((run.tool_calls, run.exec_ms), (0, 0));
}

/// A child that takes its plan and exits: how it ended is said.
#[tokio::test]
async fn a_sandbox_that_exits_says_how() {
    let run = run_child(sh("read plan; exit 3")).await;
    assert_eq!(run.finish.failure_reason, "sandboxExecution");
    assert_eq!(
        run.finish.message,
        "The sandbox stopped unexpectedly (exit code 3)"
    );
    let run = run_child(sh("read plan; kill -SEGV $$")).await;
    assert_eq!(
        run.finish.message,
        "The sandbox stopped unexpectedly (killed by SIGSEGV)"
    );
}

/// A message that isn't the protocol's JSON ends the run.
#[tokio::test]
async fn an_unreadable_message_ends_the_run() {
    let run = run_child(sh("read plan; echo 'OSTKA1 {not json'; sleep 10")).await;
    assert_eq!(run.finish.failure_reason, "sandboxExecution");
    assert_eq!(run.finish.message, "The sandbox sent an unreadable message");
}

/// A few stray lines (a harness's own output) are skipped; a stream of
/// them ends the run.
#[tokio::test]
async fn stray_output_is_skipped_then_refused() {
    let ok = r#"read plan; echo noise; echo 'more noise'; echo 'OSTKA1 {"type":"result","success":true,"result":"{\"ok\":true,\"result\":\"7\"}"}'; sleep 10"#;
    let run = run_child(sh(ok)).await;
    assert!(run.finish.success, "{:?}", run.finish);
    assert_eq!(
        run.finish.result.as_deref(),
        Some(r#"{"ok":true,"result":"7"}"#)
    );

    let noisy = "read plan; i=0; while [ $i -lt 70 ]; do echo noise; i=$((i+1)); done; sleep 10";
    let run = run_child(sh(noisy)).await;
    assert_eq!(run.finish.failure_reason, "sandboxExecution");
    assert_eq!(run.finish.message, "The sandbox sent unexpected output");
}

/// Calls the host refuses and the calls it runs are answered each on its
/// own line, refusals at once.
#[tokio::test]
async fn calls_are_answered_line_by_line() {
    let dir = std::env::temp_dir().join(format!("ost-ka-more-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let out = dir.join("answers");
    let script = format!(
        r#"read plan
echo 'OSTKA1 {{"type":"toolCallBatch","calls":[{{"callId":1,"tool":"mail.send","args":"{{}}"}},{{"callId":2,"tool":"files.read","args":"{{}}"}}]}}'
read -r a; printf "%s\n" "$a" >> '{0}'
read -r b; printf "%s\n" "$b" >> '{0}'
echo 'OSTKA1 {{"type":"result","success":true,"result":"{{\"ok\":true}}"}}'
sleep 10"#,
        out.display()
    );
    let run = run(
        sh(&script),
        plan(),
        bounds(),
        |tool| tool != "mail.send",
        |c: Call| async move {
            CallResult {
                call_id: 99,
                success: true,
                result_json: Some(format!("\"{}\"", c.tool)),
                error_json: None,
            }
        },
    )
    .await;
    assert!(run.finish.success, "{:?}", run.finish);
    assert_eq!(run.tool_calls, 1);
    assert!(!run.budget_spent);
    let text = std::fs::read_to_string(&out).unwrap();
    let lines: Vec<serde_json::Value> = text
        .lines()
        .map(|l| serde_json::from_str(l.strip_prefix(PREFIX).unwrap()).unwrap())
        .collect();
    assert_eq!(lines.len(), 2, "{text}");
    assert_eq!(lines[0]["type"], "toolResults");
    let refused = &lines[0]["results"][0];
    assert_eq!(refused["callId"], 1);
    assert_eq!(refused["success"], false);
    let err: serde_json::Value =
        serde_json::from_str(refused["errorJson"].as_str().unwrap()).unwrap();
    assert_eq!(err["code"], "TOOL_NOT_ALLOWED");
    assert_eq!(err["message"], "Tool not available: mail.send");
    // The answer keeps its call's id, whatever the tool said.
    let ran = &lines[1]["results"][0];
    assert_eq!(ran["callId"], 2);
    assert_eq!(ran["resultJson"], "\"files.read\"");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A call past its time is answered with a timeout.
#[tokio::test]
async fn a_slow_call_times_out() {
    let dir = std::env::temp_dir().join(format!("ost-ka-slow-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let out = dir.join("answers");
    let script = format!(
        r#"read plan
echo 'OSTKA1 {{"type":"toolCallBatch","calls":[{{"callId":5,"tool":"files.read","args":"{{}}"}}]}}'
read -r a; printf "%s\n" "$a" >> '{0}'
echo 'OSTKA1 {{"type":"result","success":true,"result":"{{\"ok\":true}}"}}'
sleep 10"#,
        out.display()
    );
    let bounds = Bounds {
        call_timeout: Duration::from_millis(50),
        ..bounds()
    };
    let run = run(
        sh(&script),
        plan(),
        bounds,
        |_| true,
        |c: Call| async move {
            tokio::time::sleep(Duration::from_secs(30)).await;
            CallResult {
                call_id: c.call_id,
                success: true,
                result_json: None,
                error_json: None,
            }
        },
    )
    .await;
    assert!(run.finish.success, "{:?}", run.finish);
    let line = std::fs::read_to_string(&out).unwrap();
    let v: serde_json::Value =
        serde_json::from_str(line.trim().strip_prefix(PREFIX).unwrap()).unwrap();
    let r = &v["results"][0];
    assert_eq!(r["callId"], 5);
    assert_eq!(r["success"], false);
    let err: serde_json::Value = serde_json::from_str(r["errorJson"].as_str().unwrap()).unwrap();
    assert_eq!(err["code"], "TIMEOUT");
    assert_eq!(err["primitivePath"], "files.read");
    let _ = std::fs::remove_dir_all(&dir);
}
