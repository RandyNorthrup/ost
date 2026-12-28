// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Copilot's `execute_plan` in OneDrive's knowledge agent: its input checks,
//! sandbox setup, primitive dispatch, progress formatting, citations and
//! run id, decided apart from `odsp_ka_run`'s Qt-thread glue so it is
//! measured and unit-tested (TASK-0943.08).

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use api::knowledge_agent as ka;

use super::*;

/// Maximum UTF-8 byte length accepted for a plan's JavaScript `code`.
pub(super) const MAX_CODE_BYTES: usize = 50_000;

/// Concurrency and numbering state for knowledge agent plan runs.
pub(super) struct RunLimits<'a> {
    pub slots: &'a tokio::sync::Semaphore,
    pub slot_wait: Duration,
    pub runs: &'a AtomicU64,
}

/// Format an immediate plan failure as `completeToolInvocation`'s `resultJSON`.
pub(super) fn failed_result(code: &str, message: String, retriable: bool) -> serde_json::Value {
    let end = ka::PlanEnd::Failed {
        code: code.into(),
        message,
        retriable,
    };
    json!({ "resultJSON": ka::plan_output(&end, &[], 0, false, 0, 0).to_string() })
}

/// Refusal returned when all parallel sandbox slots remain busy past the wait.
pub(super) fn throttled_result() -> serde_json::Value {
    failed_result(
        "THROTTLED",
        "Another plan is still running; try again shortly.".into(),
        true,
    )
}

/// Parse and validate `execute_plan`'s JSON arguments, returning the sandbox
/// [`crate::ka_sandbox::Plan`] or an `INVALID_INPUT` refusal payload.
pub(super) fn prepare_plan(args_json: &str) -> Result<crate::ka_sandbox::Plan, serde_json::Value> {
    let args: serde_json::Value = serde_json::from_str(args_json).unwrap_or_default();
    let code = args["code"].as_str().unwrap_or_default().to_string();
    if code.trim().is_empty() || code.len() > MAX_CODE_BYTES {
        return Err(failed_result(
            "INVALID_INPUT",
            "code must be a non-empty plain JavaScript string of at most 50000 characters.".into(),
            false,
        ));
    }
    let data = ka::plan_data(&args).map_err(|m| failed_result("INVALID_INPUT", m, false))?;
    Ok(crate::ka_sandbox::Plan {
        code,
        data_json: data,
        globals: ka::plan_globals(&args),
        timeout_ms: ka::PLAN_TIMEOUT_MS,
    })
}

/// Teams' sandbox execution bounds for a single knowledge agent plan.
pub(super) fn plan_bounds() -> crate::ka_sandbox::Bounds {
    crate::ka_sandbox::Bounds {
        max_calls: ka::MAX_TOOL_CALLS,
        parallel: ka::MAX_PARALLEL,
        call_timeout: Duration::from_millis(ka::CALL_TIMEOUT_MS),
    }
}

/// The pane event id that carries `codeModePrimitiveProgress` updates for a run.
pub(super) fn progress_id(id: &str) -> String {
    format!("{id}#progress")
}

/// Whether the host announced `tool` as an eligible read-only primitive.
pub(super) fn tool_allowed(tool: &str) -> bool {
    ka::side_effect(tool).is_some()
}

/// Acquire one sandbox execution slot from `slots`, waiting at most `wait`.
pub(super) async fn plan_slot<'a>(
    slots: &'a tokio::sync::Semaphore,
    wait: Duration,
) -> Option<tokio::sync::SemaphorePermit<'a>> {
    tokio::time::timeout(wait, slots.acquire()).await.ok()?.ok()
}

/// Record the start of a primitive call and build its `"started"` progress
/// payload (`codeModePrimitiveProgress`).
pub(super) fn start_call(
    call: &crate::ka_sandbox::Call,
    started_ms: i64,
) -> (ka::CallRecord, serde_json::Value) {
    let rec = ka::CallRecord::new(
        &call.tool,
        format!("{}:{}:{started_ms}", call.tool, call.call_id),
        &call.args,
        started_ms,
    );
    let progress = ka::progress(&rec, false);
    (rec, progress)
}

/// Apply a primitive call's outcome to `rec`, returning the sandbox
/// [`crate::ka_sandbox::CallResult`], any newly gathered citations, and the
/// `"finished"` progress payload.
pub(super) fn finish_call(
    call: &crate::ka_sandbox::Call,
    rec: &mut ka::CallRecord,
    ended_ms: i64,
    answer: Result<(serde_json::Value, Vec<serde_json::Value>), ka::PrimitiveError>,
) -> (
    crate::ka_sandbox::CallResult,
    Vec<serde_json::Value>,
    serde_json::Value,
) {
    rec.ended = ended_ms;
    let (result, cited) = match answer {
        Ok((v, cited)) => {
            let out = v.to_string();
            rec.set_output(&out);
            (
                crate::ka_sandbox::CallResult {
                    call_id: call.call_id,
                    success: true,
                    result_json: Some(out),
                    error_json: None,
                },
                cited,
            )
        }
        Err(e) => {
            rec.error_code = Some(e.code.to_string());
            let env = e.envelope(&call.tool, &rec.call_id).to_string();
            (
                crate::ka_sandbox::CallResult {
                    call_id: call.call_id,
                    success: false,
                    result_json: None,
                    error_json: Some(env),
                },
                Vec::new(),
            )
        }
    };
    let progress = ka::progress(rec, true);
    (result, cited, progress)
}

/// The `progressExecutionId` (`cm-{scope}-{n}`) attached to a finished plan:
/// uses the page's conversation id only when [`ka::valid_conversation_id`]
/// accepts it, else falls back to `"ost"`.
pub(super) fn execution_id(conversation: &str, run_number: u64) -> String {
    let scope_id = if ka::valid_conversation_id(conversation) {
        conversation
    } else {
        "ost"
    };
    format!("cm-{scope_id}-{run_number}")
}

/// Build the final `PlanEnd` and `completeToolInvocation` `resultJSON` payload
/// with primitive records, citations (`sourceAttributions`) and execution id.
pub(super) fn finish_plan(
    run: &crate::ka_sandbox::Run,
    calls: &[ka::CallRecord],
    cited: &[serde_json::Value],
    conversation: &str,
    run_number: u64,
    total_ms: i64,
) -> (ka::PlanEnd, serde_json::Value) {
    let end = crate::ka_sandbox::plan_end(&run.finish);
    let mut out = ka::plan_output(
        &end,
        calls,
        run.tool_calls,
        run.budget_spent,
        run.exec_ms,
        total_ms,
    );
    ka::add_sources(&mut out, cited, &execution_id(conversation, run_number));
    (end, json!({ "resultJSON": out.to_string() }))
}

/// Run one knowledge agent `execute_plan` request against `client`, forwarding
/// each primitive call's `"started"` / `"finished"` progress payload to `emit`.
pub(super) async fn run_plan(
    client: &TeamsClient,
    args_json: &str,
    conversation: &str,
    limits: RunLimits<'_>,
    command: impl FnOnce() -> std::io::Result<tokio::process::Command>,
    emit: impl Fn(serde_json::Value) + Clone,
) -> anyhow::Result<serde_json::Value> {
    let started = teams_cli::clock::now_ms();
    let plan = match prepare_plan(args_json) {
        Ok(plan) => plan,
        Err(refused) => return Ok(refused),
    };
    // Only a few plans run at once, each in its own sandbox (review
    // H-08.f): a page asking for plan after plan waits, then is told to
    // try again, instead of starting sandboxes without end.
    let Some(_slot) = plan_slot(limits.slots, limits.slot_wait).await else {
        tracing::warn!("knowledge agent plan refused: {KA_PARALLEL_PLANS} already running");
        return Ok(throttled_result());
    };
    let scope = Arc::new(ka::Scope::load(client).await?);
    let records: Arc<Mutex<Vec<ka::CallRecord>>> = Arc::new(Mutex::new(Vec::new()));
    let sources: Arc<Mutex<Vec<serde_json::Value>>> = Arc::new(Mutex::new(Vec::new()));
    let run = crate::ka_sandbox::run(command()?, plan, plan_bounds(), tool_allowed, |c| {
        let (scope, records, sources, emit) = (
            scope.clone(),
            records.clone(),
            sources.clone(),
            emit.clone(),
        );
        async move {
            let (mut rec, started_progress) = start_call(&c, teams_cli::clock::now_ms());
            emit(started_progress);
            let answer = ka::call_with_sources(client, &scope, &c.tool, &c.args).await;
            let (result, cited, finished_progress) =
                finish_call(&c, &mut rec, teams_cli::clock::now_ms(), answer);
            if !cited.is_empty()
                && let Ok(mut s) = sources.lock()
            {
                s.extend(cited);
            }
            emit(finished_progress);
            if let Ok(mut r) = records.lock() {
                r.push(rec);
            }
            result
        }
    })
    .await;
    let calls = records.lock().map(|r| r.clone()).unwrap_or_default();
    let cited = sources.lock().map(|s| s.clone()).unwrap_or_default();
    let n = limits.runs.fetch_add(1, Ordering::Relaxed) + 1;
    let (end, result) = finish_plan(
        &run,
        &calls,
        &cited,
        conversation,
        n,
        teams_cli::clock::now_ms() - started,
    );
    tracing::info!(
        calls = run.tool_calls,
        ok = matches!(end, ka::PlanEnd::Returned(_)),
        "knowledge agent: plan finished"
    );
    Ok(result)
}

#[cfg(test)]
#[path = "odsp_ka_logic_tests.rs"]
mod tests;
