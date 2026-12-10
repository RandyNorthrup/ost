//! A plan run in this process's VM (`run_vm`) when it can't run, fails,
//! or its host goes away: each ends with Teams' failure reason.

use super::*;

/// A host that takes no calls (it went away).
struct GoneHost;
impl Host for GoneHost {
    fn send(&mut self, _calls: Vec<Call>) -> bool {
        false
    }
    fn recv(&mut self) -> Option<Vec<CallResult>> {
        None
    }
}

fn run(code: &str, host: &mut dyn Host) -> Finish {
    let plan = Plan {
        code: code.into(),
        timeout_ms: 10_000,
        globals: vec![(
            "tools".into(),
            teams_cli::api::knowledge_agent::tools_shim(&["files"]),
        )],
        ..Default::default()
    };
    let (rt, ctx) = new_vm().unwrap();
    run_vm(&rt, &ctx, &plan, host)
}

#[test]
fn an_empty_plan_is_refused() {
    let f = run("  \n", &mut GoneHost);
    assert!(!f.success);
    assert_eq!(f.message, "Code must be a non-empty string");
    assert_eq!(f.failure_reason, "invalidInput");
}

#[test]
fn a_plan_that_throws_fails_with_its_message() {
    let f = run("throw new Error('no such file');", &mut GoneHost);
    assert!(!f.success);
    assert!(
        f.message.starts_with("Workflow failed") && f.message.contains("no such file"),
        "{f:?}"
    );
    assert_eq!(f.failure_reason, "sandboxExecution");
}

#[test]
fn a_host_that_went_away_ends_the_plan() {
    let f = run("return await tools.files({});", &mut GoneHost);
    assert!(!f.success);
    assert_eq!(f.message, "The sandbox's host went away");
    assert_eq!(f.failure_reason, "sandboxExecution");
}
