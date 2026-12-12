//! Teams' compliance-recording notice (TASK-0642).
//!
//! A tenant's compliance-recording policy puts a recording bot (a `28:`
//! application) in the call. Teams 26304 (527114's complianceRecording
//! watcher, ECS `enableComplianceRecording`, on) reads the bot's endpoint
//! metadata, `__platform.recording.compliance {state, targets}`: state
//! "Active", "Inactive" or "Failed", and the people (MRIs) the policy
//! records. It then raises its banner ("Recording has started." with a text
//! naming whose policy it is, or "Recording stopped.") and adds the
//! recording indicator's "Recording required by org policy for …".
use serde_json::Value;

/// What a compliance-recording bot says about the call.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ComplianceRecording {
    /// The bot's MRI.
    pub bot: String,
    /// "Active", "Inactive" or "Failed".
    pub state: String,
    /// Whom the policy records (MRIs, Teams' `targets` map's keys).
    pub targets: Vec<String>,
}

impl ComplianceRecording {
    /// Recording now.
    pub fn active(&self) -> bool {
        self.state.eq_ignore_ascii_case("Active")
    }
}

/// The compliance-recording state a roster event (or join answer) carries
/// on a bot's endpoint, if any.
pub fn compliance_recording(json: &Value) -> Option<ComplianceRecording> {
    let rosters = [
        "/body/participants",
        "/participants",
        "/roster/participants",
        "/conversationResponse/roster/participants",
    ];
    for path in rosters {
        let Some(people) = json.pointer(path).and_then(Value::as_object) else {
            continue;
        };
        for (mri, p) in people {
            if !mri.starts_with("28:") {
                continue;
            }
            let Some(endpoints) = p.get("endpoints").and_then(Value::as_object) else {
                continue;
            };
            for ep in endpoints.values() {
                if let Some(c) = endpoint_compliance(ep) {
                    let state = c.get("state").and_then(Value::as_str).unwrap_or_default();
                    if state.is_empty() {
                        continue;
                    }
                    let mut targets: Vec<String> = match c.get("targets") {
                        Some(Value::Object(m)) => m.keys().cloned().collect(),
                        Some(Value::Array(a)) => a
                            .iter()
                            .filter_map(|t| t.as_str().map(str::to_string))
                            .collect(),
                        _ => Vec::new(),
                    };
                    targets.sort();
                    return Some(ComplianceRecording {
                        bot: mri.clone(),
                        state: state.to_string(),
                        targets,
                    });
                }
            }
        }
    }
    None
}

/// The endpoint's `__platform.recording.compliance` (its metadata may come
/// as a JSON string).
fn endpoint_compliance(ep: &Value) -> Option<Value> {
    let meta = ep.get("endpointMetadata")?;
    let meta = match meta {
        Value::String(s) => serde_json::from_str::<Value>(s).ok()?,
        v => v.clone(),
    };
    meta.pointer("/__platform/recording/compliance").cloned()
}

/// Which of Teams' banner texts applies (its alert names): nobody named,
/// only you, you and others, one other, more than one other.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComplianceNotice {
    /// "Policy applied to one or more participants requires this call to be
    /// recorded."
    Unnamed,
    /// "Your org policy requires that this meeting be recorded."
    You,
    /// "Org policy for you and others requires that this meeting be
    /// recorded."
    YouAndOthers,
    /// "Org policy for {{initiatorName}} requires recording this meeting.
    /// By attending, you consent to being recorded."
    One,
    /// "Org policy for {{initiatorName}} +{{initiatorCount}} others requires
    /// recording this meeting. By attending, you consent to being
    /// recorded."
    Several,
}

/// Teams' banner for `targets` as seen by `me`.
pub fn notice(targets: &[String], me: &str) -> ComplianceNotice {
    let mine = targets.iter().any(|t| t.eq_ignore_ascii_case(me));
    let others = targets
        .iter()
        .filter(|t| !t.eq_ignore_ascii_case(me))
        .count();
    match (mine, others) {
        (false, 0) => ComplianceNotice::Unnamed,
        (true, 0) => ComplianceNotice::You,
        (true, _) => ComplianceNotice::YouAndOthers,
        (false, 1) => ComplianceNotice::One,
        (false, _) => ComplianceNotice::Several,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOT: &str = "28:11111111-2222-3333-4444-555555555555";

    fn roster(meta: Value) -> Value {
        serde_json::json!({ "callAgentPath": "conversation/rosterUpdate/", "body": { "participants": {
            BOT: { "state": "active", "endpoints": { "e1": { "endpointMetadata": meta } } },
            "8:orgid:ann": { "state": "active", "details": { "displayName": "Ann" } }
        } } })
    }

    #[test]
    fn the_bots_endpoint_says_who_it_records() {
        let ev = roster(
            serde_json::json!({ "__platform": { "recording": { "compliance": {
            "state": "Active", "targets": { "8:orgid:ann": {}, "8:orgid:bob": {} } } } } }),
        );
        let c = compliance_recording(&ev).unwrap();
        assert_eq!(c.bot, BOT);
        assert!(c.active());
        assert_eq!(c.targets, ["8:orgid:ann", "8:orgid:bob"]);
        // Its metadata as a JSON string reads the same.
        let s = roster(Value::String(
            r#"{"__platform":{"recording":{"compliance":{"state":"Inactive"}}}}"#.into(),
        ));
        let c = compliance_recording(&s).unwrap();
        assert!(!c.active() && c.targets.is_empty());
        // A bot without it, or a person, says nothing.
        assert_eq!(compliance_recording(&roster(serde_json::json!({}))), None);
        // The join response's roster (`roster.participants`), for a
        // recorder already in the call when we join.
        let join = serde_json::json!({ "roster": { "participants": {
            BOT: { "endpoints": { "e1": { "endpointMetadata": { "__platform": { "recording": { "compliance": {
                "state": "Active", "targets": { "8:orgid:ann": {} } } } } } } } } } } });
        let c = compliance_recording(&join).unwrap();
        assert!(c.active());
        assert_eq!(c.targets, ["8:orgid:ann"]);
    }

    #[test]
    fn the_banner_names_whose_policy_it_is() {
        let t = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let me = "8:orgid:me";
        assert_eq!(notice(&[], me), ComplianceNotice::Unnamed);
        assert_eq!(notice(&t(&["8:orgid:ME"]), me), ComplianceNotice::You);
        assert_eq!(
            notice(&t(&["8:orgid:me", "8:orgid:ann"]), me),
            ComplianceNotice::YouAndOthers
        );
        assert_eq!(notice(&t(&["8:orgid:ann"]), me), ComplianceNotice::One);
        assert_eq!(
            notice(&t(&["8:orgid:ann", "8:orgid:bob"]), me),
            ComplianceNotice::Several
        );
    }
}
