// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Copilot's `execute_plan` decisions in OneDrive's knowledge agent
//! (`odsp_ka_logic.rs`, TASK-0943.08).

use std::sync::atomic::AtomicU64;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::{Value, json};
use teams_cli::api::knowledge_agent as ka;
use teams_cli::test_support::{MockServer, Reply};

use super::*;

const GRAPH: &str = "https://graph.microsoft.com/v1.0";

/// Parse the `resultJSON` envelope that `odsp_ka_run` hands back to the page.
fn unwrap_result(v: &Value) -> Value {
    let raw = v["resultJSON"].as_str().expect("resultJSON string");
    serde_json::from_str(raw).expect("resultJSON is valid JSON")
}

/// Start this test binary as the real hardened QuickJS sandbox child (see
/// `ka_sandbox::tests::SANDBOX_CHILD`).
fn sandbox_child_cmd() -> std::io::Result<tokio::process::Command> {
    let mut c = tokio::process::Command::new(std::env::current_exe()?);
    c.args([
        "--exact",
        "ka_sandbox::tests::sandbox_child",
        "--nocapture",
        "--test-threads=1",
    ])
    .env("OST_KA_SANDBOX_TEST", "run");
    Ok(c)
}

/// Register a valid OneDrive drive and library on `server` for `Scope::load`.
fn serve_onedrive_scope(server: &MockServer) {
    server.json(
        "GET",
        &format!("{GRAPH}/me/drive?"),
        200,
        json!({
            "id": "b!drive-1",
            "webUrl": "https://contoso-my.sharepoint.com/personal/ann_contoso_com/Documents",
            "sharePointIds": {
                "siteId": "site-1",
                "webId": "web-1",
                "listId": "0E0A18F3-101B-4090-A53E-1E24C4D98EFD"
            },
            "quota": { "total": 1000, "used": 100, "remaining": 900, "state": "normal" },
            "owner": { "user": { "displayName": "Ann" } }
        }),
    );
    server.json(
        "GET",
        &format!("{GRAPH}/me/drive/list?"),
        200,
        json!({
            "id": "0E0A18F3-101B-4090-A53E-1E24C4D98EFD",
            "displayName": "Documents"
        }),
    );
}

#[test]
fn prepare_plan_refuses_blank_oversized_or_invalid_data_inputs() {
    // Missing, non-string, blank, or malformed args are refused with
    // INVALID_INPUT (not retriable) and Teams' code-size wording.
    for bad in [
        "",
        "{not json",
        "{}",
        r#"{"code": 123}"#,
        r#"{"code": "   \n\t  "}"#,
    ] {
        let err = unwrap_result(&prepare_plan(bad).expect_err(bad));
        assert_eq!(err["result"]["success"], false, "{bad}");
        assert_eq!(err["result"]["errorCode"], "INVALID_INPUT", "{bad}");
        assert_eq!(err["result"]["retriable"], false, "{bad}");
        assert!(
            err["result"]["output"]
                .as_str()
                .unwrap()
                .contains("at most 50000 characters"),
            "{bad}: {err}"
        );
    }

    // Exact 50,000-byte code is accepted; 50,001 bytes is refused.
    let at_limit = json!({ "code": "a".repeat(MAX_CODE_BYTES) }).to_string();
    let plan = prepare_plan(&at_limit).expect("50,000 bytes is allowed");
    assert_eq!(plan.code.len(), MAX_CODE_BYTES);
    assert_eq!(plan.data_json, "[]");
    assert_eq!(plan.timeout_ms, ka::PLAN_TIMEOUT_MS);

    let over_limit = json!({ "code": "a".repeat(MAX_CODE_BYTES + 1) }).to_string();
    let err = unwrap_result(&prepare_plan(&over_limit).expect_err("50,001 bytes is refused"));
    assert_eq!(err["result"]["errorCode"], "INVALID_INPUT");
    assert_eq!(err["result"]["retriable"], false);

    // Invalid JSON in `data` is refused as INVALID_INPUT with plan_data's reason.
    let bad_data = json!({ "code": "return 1;", "data": "{broken" }).to_string();
    let err = unwrap_result(&prepare_plan(&bad_data).expect_err("broken data refused"));
    assert_eq!(err["result"]["errorCode"], "INVALID_INPUT");
    assert_eq!(err["result"]["retriable"], false);
    assert!(
        err["result"]["output"]
            .as_str()
            .unwrap()
            .contains("`data` is not valid JSON"),
        "{err}"
    );

    // Valid arguments carry `code`, normalized `data_json`, sandbox globals,
    // and Teams' execution limits.
    let valid = json!({
        "code": "return data.n;",
        "data": r#"{"n": 7}"#,
        "context": { "listId": "L1" },
        "items": [{ "id": "i1" }]
    })
    .to_string();
    let plan = prepare_plan(&valid).expect("valid args");
    assert_eq!(plan.code, "return data.n;");
    assert_eq!(plan.data_json, r#"{"n":7}"#);
    assert_eq!(plan.timeout_ms, ka::PLAN_TIMEOUT_MS);
    assert!(plan.globals.iter().any(|(k, _)| k == "tools"));
    assert!(
        plan.globals
            .iter()
            .any(|(k, v)| k == "context" && v == r#"{"listId":"L1"}"#)
    );

    let b = plan_bounds();
    assert_eq!(b.max_calls, ka::MAX_TOOL_CALLS);
    assert_eq!(b.parallel, ka::MAX_PARALLEL);
    assert_eq!(b.call_timeout, Duration::from_millis(ka::CALL_TIMEOUT_MS));
    assert_eq!(progress_id("call-99"), "call-99#progress");
}

#[test]
fn only_announced_read_primitives_are_allowed_to_run() {
    for path in ka::eligible_paths() {
        assert!(tool_allowed(path), "announced read {path} must be allowed");
    }
    for forbidden in [
        "email.send",
        "files.delete",
        "files.share",
        "files.move",
        "lists.createItems",
        "navigate.toUrl",
        "__log",
        "",
    ] {
        assert!(
            !tool_allowed(forbidden),
            "unannounced or mutating primitive {forbidden} must be refused"
        );
    }
}

#[tokio::test]
async fn throttled_result_is_retriable_and_plan_slot_enforces_capacity() {
    let throttled = unwrap_result(&throttled_result());
    assert_eq!(throttled["result"]["success"], false);
    assert_eq!(throttled["result"]["errorCode"], "THROTTLED");
    assert_eq!(throttled["result"]["retriable"], true);
    assert!(
        throttled["result"]["output"]
            .as_str()
            .unwrap()
            .contains("Another plan is still running"),
        "{throttled}"
    );

    let slots = tokio::sync::Semaphore::new(2);
    let p1 = plan_slot(&slots, Duration::ZERO).await;
    let p2 = plan_slot(&slots, Duration::ZERO).await;
    assert!(p1.is_some() && p2.is_some(), "slots up to capacity succeed");
    assert!(
        plan_slot(&slots, Duration::ZERO).await.is_none(),
        "a third concurrent plan is refused immediately when full"
    );
    drop(p1);
    assert!(
        plan_slot(&slots, Duration::ZERO).await.is_some(),
        "dropping a permit frees a slot again"
    );
}

#[test]
fn primitive_calls_emit_started_and_finished_progress_and_record_citations_or_errors() {
    let call = crate::ka_sandbox::Call {
        call_id: 3,
        tool: "files.read".into(),
        args: r#"{"path":"/personal/ann/Documents/a.txt"}"#.into(),
    };
    let (mut rec, started) = start_call(&call, 10_000);
    assert_eq!(rec.call_id, "files.read:3:10000");
    assert_eq!(rec.started, 10_000);
    assert_eq!(started["command"], "codeModePrimitiveProgress");
    assert_eq!(started["phase"], "started");
    assert_eq!(started["callId"], "files.read:3:10000");
    assert_eq!(started["path"], "files.read");
    assert_eq!(started["startedAt"], 10_000);

    // Success: records output, forwards citations, marks CallResult succeeded.
    let citation = json!({ "id": "{ABC}", "seeMoreUrl": "https://contoso-my.sharepoint.com/a" });
    let (res, cited, finished) = finish_call(
        &call,
        &mut rec,
        10_250,
        Ok((
            json!({ "files": [{ "content": "ok" }] }),
            vec![citation.clone()],
        )),
    );
    assert_eq!(rec.ended, 10_250);
    assert_eq!(rec.error_code, None);
    assert!(res.success);
    assert_eq!(res.call_id, 3);
    assert_eq!(
        res.result_json.as_deref(),
        Some(r#"{"files":[{"content":"ok"}]}"#)
    );
    assert_eq!(res.error_json, None);
    assert_eq!(cited, vec![citation]);
    assert_eq!(finished["phase"], "finished");
    assert_eq!(finished["endedAt"], 10_250);
    assert_eq!(finished["output"], r#"{"files":[{"content":"ok"}]}"#);
    assert!(finished.get("errorCode").is_none());

    // Error: records error_code, builds Teams' error envelope, cites nothing.
    let err_call = crate::ka_sandbox::Call {
        call_id: 4,
        tool: "files.find".into(),
        args: "{}".into(),
    };
    let (mut err_rec, _) = start_call(&err_call, 20_000);
    let (res, cited, finished) = finish_call(
        &err_call,
        &mut err_rec,
        20_040,
        Err(ka::PrimitiveError::input("query required")),
    );
    assert_eq!(err_rec.ended, 20_040);
    assert_eq!(err_rec.error_code.as_deref(), Some("INVALID_INPUT"));
    assert!(!res.success);
    assert_eq!(res.call_id, 4);
    assert_eq!(res.result_json, None);
    let env: Value = serde_json::from_str(res.error_json.as_deref().unwrap()).unwrap();
    assert_eq!(env["code"], "INVALID_INPUT");
    assert_eq!(env["message"], "query required");
    assert_eq!(env["primitivePath"], "files.find");
    assert_eq!(env["primitiveCallId"], "files.find:4:20000");
    assert!(cited.is_empty());
    assert_eq!(finished["phase"], "finished");
    assert_eq!(finished["errorCode"], "INVALID_INPUT");
    assert_eq!(finished["endedAt"], 20_040);
}

#[test]
fn execution_id_and_finish_plan_guard_conversation_ids_and_attach_citations() {
    assert_eq!(execution_id("conv-123-ABC", 5), "cm-conv-123-ABC-5");
    for untrusted in ["", "bad/slash", "space id", &"a".repeat(65)] {
        assert_eq!(
            execution_id(untrusted, 2),
            "cm-ost-2",
            "untrusted conversation id {untrusted:?} must fall back to ost"
        );
    }

    // Returned plan with one succeeded call, one failed call, and duplicate
    // citations reports outcome "partial" and deduplicates citations.
    let mut failed_rec = ka::CallRecord::new("files.read", "files.read:1:10".into(), "{}", 10);
    failed_rec.error_code = Some("NOT_FOUND".into());
    let run = crate::ka_sandbox::Run {
        finish: crate::ka_sandbox::Finish {
            success: true,
            result: Some(r#"{"ok":true,"result":"done"}"#.into()),
            message: String::new(),
            failure_reason: String::new(),
        },
        tool_calls: 2,
        budget_spent: false,
        exec_ms: 42,
    };
    let cite = json!({ "id": "{111}", "seeMoreUrl": "https://contoso-my.sharepoint.com/a.txt" });
    let (end, wrapped) = finish_plan(&run, &[failed_rec], &[cite.clone(), cite], "conv-9", 3, 99);
    assert_eq!(end, ka::PlanEnd::Returned("done".into()));
    let out = unwrap_result(&wrapped);
    assert_eq!(out["result"]["success"], true);
    assert_eq!(out["result"]["outcome"], "partial");
    assert_eq!(out["result"]["toolCallsMade"], 2);
    assert_eq!(out["codeExecutionMs"], 42);
    assert_eq!(out["totalDurationMs"], 99);
    assert_eq!(out["progressExecutionId"], "cm-conv-9-3");
    assert_eq!(out["sourceAttributions"].as_array().unwrap().len(), 1);
    assert_eq!(out["primitiveCalls"].as_array().unwrap().len(), 1);

    // Failed sandbox run carries the failure code, retriable flag and run id.
    let failed_run = crate::ka_sandbox::Run {
        finish: crate::ka_sandbox::Finish {
            success: false,
            result: None,
            message: "timed out".into(),
            failure_reason: "runTimeout".into(),
        },
        tool_calls: 0,
        budget_spent: false,
        exec_ms: 300_000,
    };
    let (end, wrapped) = finish_plan(&failed_run, &[], &[], "bad/id", 7, 300_005);
    assert!(matches!(
        end,
        ka::PlanEnd::Failed {
            ref code,
            retriable: true,
            ..
        } if code == "TIMEOUT"
    ));
    let out = unwrap_result(&wrapped);
    assert_eq!(out["result"]["success"], false);
    assert_eq!(out["result"]["errorCode"], "TIMEOUT");
    assert_eq!(out["result"]["retriable"], true);
    assert_eq!(out["progressExecutionId"], "cm-ost-7");
    assert!(out.get("sourceAttributions").is_none());
}

#[tokio::test]
async fn run_plan_refuses_bad_input_or_busy_slots_before_network_or_sandbox() {
    let server = MockServer::start();
    let client = server.sign_in();
    let runs = AtomicU64::new(0);
    let progress = Arc::new(Mutex::new(Vec::<Value>::new()));
    let emit = {
        let progress = progress.clone();
        move |v: Value| progress.lock().unwrap().push(v)
    };

    // Invalid input refuses immediately: zero Graph requests, sandbox never
    // constructed, run counter untouched.
    let slots = tokio::sync::Semaphore::new(2);
    let res = run_plan(
        &client,
        r#"{"code":"   "}"#,
        "conv-1",
        RunLimits {
            slots: &slots,
            slot_wait: Duration::ZERO,
            runs: &runs,
        },
        || panic!("sandbox command must not be built for invalid input"),
        emit.clone(),
    )
    .await
    .unwrap();
    let out = unwrap_result(&res);
    assert_eq!(out["result"]["errorCode"], "INVALID_INPUT");
    assert!(server.requests().is_empty());
    assert!(progress.lock().unwrap().is_empty());
    assert_eq!(runs.load(Ordering::Relaxed), 0);

    // Exhausted slots refuse as THROTTLED before loading OneDrive scope or
    // starting a sandbox.
    let full = tokio::sync::Semaphore::new(0);
    let res = run_plan(
        &client,
        r#"{"code":"return 1;"}"#,
        "conv-1",
        RunLimits {
            slots: &full,
            slot_wait: Duration::ZERO,
            runs: &runs,
        },
        || panic!("sandbox command must not be built when throttled"),
        emit.clone(),
    )
    .await
    .unwrap();
    let out = unwrap_result(&res);
    assert_eq!(out["result"]["errorCode"], "THROTTLED");
    assert_eq!(out["result"]["retriable"], true);
    assert!(server.requests().is_empty());
    assert_eq!(runs.load(Ordering::Relaxed), 0);

    // Scope::load failure propagates Err before building the sandbox command.
    server.on("GET", &format!("{GRAPH}/me/drive?"), |_| Reply::status(500));
    let err = run_plan(
        &client,
        r#"{"code":"return 1;"}"#,
        "conv-1",
        RunLimits {
            slots: &slots,
            slot_wait: Duration::ZERO,
            runs: &runs,
        },
        || panic!("sandbox command must not be built when Scope::load fails"),
        emit.clone(),
    )
    .await;
    assert!(err.is_err(), "Graph error fails the run");
    assert_eq!(runs.load(Ordering::Relaxed), 0);

    // Command creation failure propagates Err after Scope::load succeeds.
    serve_onedrive_scope(&server);
    let err = run_plan(
        &client,
        r#"{"code":"return 1;"}"#,
        "conv-1",
        RunLimits {
            slots: &slots,
            slot_wait: Duration::ZERO,
            runs: &runs,
        },
        || {
            Err(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "missing exe",
            ))
        },
        emit,
    )
    .await;
    assert!(err.is_err(), "sandbox command error propagates");
    assert_eq!(runs.load(Ordering::Relaxed), 0);
}

#[tokio::test]
async fn run_plan_executes_tools_against_test_server_emits_progress_and_cites_files() {
    let server = MockServer::start();
    let client = server.sign_in();
    serve_onedrive_scope(&server);

    // OneDrive file metadata and content served by MockServer.
    let item_uid = "{11111111-2222-3333-4444-555555555555}";
    server.json(
        "GET",
        &format!("{GRAPH}/me/drive/root:/notes.txt:?"),
        200,
        json!({
            "id": "01NOTE",
            "name": "notes.txt",
            "size": 11,
            "file": { "mimeType": "text/plain" },
            "parentReference": { "path": "/drive/root:" },
            "sharepointIds": { "listItemUniqueId": item_uid }
        }),
    );
    server.on(
        "GET",
        &format!("{GRAPH}/me/drive/items/01NOTE/content"),
        |_| Reply::text(200, "hello world"),
    );

    let slots = tokio::sync::Semaphore::new(2);
    let runs = AtomicU64::new(0);
    let progress = Arc::new(Mutex::new(Vec::<Value>::new()));
    let emit = {
        let progress = progress.clone();
        move |v: Value| progress.lock().unwrap().push(v)
    };

    // Plan exercises:
    // 1) context.onedrive (succeeds with no citations),
    // 2) files.read against MockServer (succeeds and produces a citation),
    // 3) files.read with empty args (fails with INVALID_INPUT from the host),
    // 4) __hostCall("email.send", "{}") (blocked by tool_allowed before host).
    let code = r#"
        const od = await tools.context.onedrive({});
        const read = await tools.files.read({ path: "/personal/ann_contoso_com/Documents/notes.txt" });
        let badCode = "";
        try { await tools.files.read({}); } catch (e) { badCode = e.code; }
        let blockedCode = "";
        try { await __hostCall("email.send", "{}"); } catch (e) { blockedCode = e.code; }
        return {
            webUrl: od.webUrl,
            text: read.files[0].content,
            badCode,
            blockedCode
        };
    "#;
    let args = json!({ "code": code }).to_string();
    let res = run_plan(
        &client,
        &args,
        "conv-42",
        RunLimits {
            slots: &slots,
            slot_wait: Duration::ZERO,
            runs: &runs,
        },
        sandbox_child_cmd,
        emit.clone(),
    )
    .await
    .unwrap();
    let out = unwrap_result(&res);
    assert_eq!(out["result"]["success"], true, "{out}");
    assert_eq!(out["result"]["outcome"], "partial", "{out}");
    assert_eq!(out["result"]["toolCallsMade"], 3, "only allowed calls ran");
    let output_text = out["result"]["output"].as_str().unwrap();
    assert!(
        output_text.contains("https://contoso-my.sharepoint.com/personal/ann_contoso_com"),
        "{output_text}"
    );
    assert!(output_text.contains("hello world"), "{output_text}");
    assert!(output_text.contains("INVALID_INPUT"), "{output_text}");
    assert!(output_text.contains("TOOL_NOT_ALLOWED"), "{output_text}");
    assert_eq!(out["progressExecutionId"], "cm-conv-42-1");

    // The file read from MockServer is cited in sourceAttributions.
    let cites = out["sourceAttributions"].as_array().expect("citations");
    assert_eq!(cites.len(), 1, "{cites:?}");
    assert_eq!(cites[0]["provider"], "notes.txt");
    assert_eq!(cites[0]["id"], item_uid);
    assert!(
        cites[0]["seeMoreUrl"]
            .as_str()
            .unwrap()
            .contains("/personal/ann_contoso_com/Documents/notes.txt?web=1"),
        "{cites:?}"
    );

    // Every allowed primitive emitted a "started" and a "finished" progress
    // event, and the failed files.read carried its errorCode.
    let events = progress.lock().unwrap().clone();
    assert_eq!(events.len(), 6, "{events:?}");
    assert_eq!(events.iter().filter(|e| e["phase"] == "started").count(), 3);
    assert_eq!(
        events.iter().filter(|e| e["phase"] == "finished").count(),
        3
    );
    assert!(
        events.iter().any(|e| e["path"] == "files.read"
            && e["phase"] == "finished"
            && e["errorCode"] == "INVALID_INPUT"),
        "{events:?}"
    );

    // A second run increments the run counter and falls back to "ost" when
    // the conversation id is untrusted.
    let res2 = run_plan(
        &client,
        &json!({ "code": "throw new Error('plan boom');" }).to_string(),
        "../bad",
        RunLimits {
            slots: &slots,
            slot_wait: Duration::ZERO,
            runs: &runs,
        },
        sandbox_child_cmd,
        emit,
    )
    .await
    .unwrap();
    let out2 = unwrap_result(&res2);
    assert_eq!(out2["result"]["success"], false, "{out2}");
    assert!(
        out2["result"]["output"]
            .as_str()
            .unwrap()
            .contains("plan boom"),
        "{out2}"
    );
    assert_eq!(out2["progressExecutionId"], "cm-ost-2");
    assert!(out2.get("sourceAttributions").is_none());
}
