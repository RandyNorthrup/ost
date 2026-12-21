// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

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
    /// "Active", "Inactive" or "Failed"; "Left" when the bot left the call
    /// (its roster entry no longer active, with or without metadata).
    pub state: String,
    /// Whom the policy records (MRIs: Teams' `targets` map's values).
    pub targets: Vec<String>,
    /// The bot's roster `version` this came with (0 when it had none):
    /// roster updates can arrive out of order, and an older one never
    /// replaces a newer one (as the recorder state, recorder.rs).
    pub version: u64,
}

impl ComplianceRecording {
    /// Recording now.
    pub fn active(&self) -> bool {
        self.state.eq_ignore_ascii_case("Active")
    }
}

/// Every compliance-recording bot's state a roster event (or join answer)
/// carries on its endpoint, one per bot (a call can have several
/// recorders, one per policy).
pub fn compliance_recordings(json: &Value) -> Vec<ComplianceRecording> {
    let rosters = [
        "/body/participants",
        "/participants",
        "/roster/participants",
        "/conversationResponse/roster/participants",
    ];
    let mut found: Vec<ComplianceRecording> = Vec::new();
    for path in rosters {
        let Some(people) = json.pointer(path).and_then(Value::as_object) else {
            continue;
        };
        for (mri, p) in people {
            if !mri.starts_with("28:") || found.iter().any(|f| &f.bot == mri) {
                continue;
            }
            let version = p.get("version").and_then(Value::as_u64).unwrap_or(0);
            // A bot leaving the call (its state no longer "active", as the
            // roster's departures read): a recorder that leaves stops
            // recording, even when the update carries no endpoint metadata.
            if p.get("state")
                .and_then(Value::as_str)
                .is_some_and(|s| !s.eq_ignore_ascii_case("active"))
            {
                found.push(ComplianceRecording {
                    bot: mri.clone(),
                    state: "Left".to_string(),
                    targets: Vec::new(),
                    version,
                });
                continue;
            }
            // (A roster's endpoints are keyed by id; a participant list may
            // give them as a list.)
            let endpoints: Vec<&Value> = match p.get("endpoints") {
                Some(Value::Object(m)) => m.values().collect(),
                Some(Value::Array(a)) => a.iter().collect(),
                _ => continue,
            };
            for ep in endpoints {
                if let Some(c) = endpoint_compliance(ep) {
                    let state = c.get("state").and_then(Value::as_str).unwrap_or_default();
                    if state.is_empty() {
                        continue;
                    }
                    let mut targets: Vec<String> = match c.get("targets") {
                        // Teams reads the map's values as the MRIs
                        // (findComplianceRecordingTargetIds: targets[key]);
                        // a map without string values, by its keys.
                        Some(Value::Object(m)) if m.values().any(Value::is_string) => m
                            .values()
                            .filter_map(|t| t.as_str().map(str::to_string))
                            .collect(),
                        Some(Value::Object(m)) => m.keys().cloned().collect(),
                        Some(Value::Array(a)) => a
                            .iter()
                            .filter_map(|t| t.as_str().map(str::to_string))
                            .collect(),
                        _ => Vec::new(),
                    };
                    // (Measured live: the map is keyed by the person's
                    // object id; a bare id is their 8:orgid: MRI.)
                    for t in &mut targets {
                        if !t.contains(':')
                            && t.len() == 36
                            && t.chars().all(|c| c.is_ascii_hexdigit() || c == '-')
                        {
                            *t = format!("8:orgid:{t}");
                        }
                    }
                    targets.sort();
                    found.push(ComplianceRecording {
                        bot: mri.clone(),
                        state: state.to_string(),
                        targets,
                        version,
                    });
                    break;
                }
            }
        }
    }
    found
}

/// The `28:` participants a roster event names only in its reduced form
/// (active, with details but no endpoints): a bot whose state the event
/// doesn't carry. Measured live (TASK-0642 AC #6): when OST's own join
/// brings a compliance recorder in, the service may send only this form,
/// and its full entry (with the recording state) sometimes never follows.
pub fn reduced_bots(json: &Value) -> Vec<String> {
    let Some(people) = json
        .pointer("/body/participants")
        .and_then(Value::as_object)
    else {
        return Vec::new();
    };
    people
        .iter()
        .filter(|(mri, p)| {
            mri.starts_with("28:")
                && p.get("state")
                    .and_then(Value::as_str)
                    .is_some_and(|s| s.eq_ignore_ascii_case("active"))
                && p.get("endpoints")
                    .is_none_or(|e| e.as_object().is_none_or(|m| m.is_empty()))
        })
        .map(|(mri, _)| mri.clone())
        .collect()
}

/// The compliance recorders a participant list answers with (the call's
/// getAllParticipants: `response.participants`, an array of participants
/// with their `id`), read as a roster event's (compliance_recordings).
pub fn compliance_in_participants(reply: &Value) -> Vec<ComplianceRecording> {
    let list = reply
        .pointer("/response/participants")
        .or_else(|| reply.get("participants"))
        .and_then(Value::as_array);
    let by_id: serde_json::Map<String, Value> = list
        .into_iter()
        .flatten()
        .filter_map(|p| Some((p.get("id")?.as_str()?.to_string(), p.clone())))
        .collect();
    compliance_recordings(&serde_json::json!({ "participants": by_id }))
}

/// The keys a participant list's entry for `bot` has, for the log (no
/// values): whether the list carries a bot's endpoints at all.
pub fn participant_shape(reply: &Value, bot: &str) -> Vec<String> {
    reply
        .pointer("/response/participants")
        .or_else(|| reply.get("participants"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .find(|p| p.get("id").and_then(Value::as_str) == Some(bot))
        .and_then(Value::as_object)
        .map(|o| o.keys().cloned().collect())
        .unwrap_or_default()
}

/// `bots` with `update`'s bots added only where `bots` has no state for
/// them yet: an answer that carries no roster version (the participant
/// list's) fills a gap and never replaces a state the roster gave since
/// it was asked (Codex). A bot that left isn't added.
pub fn filled(
    bots: &[ComplianceRecording],
    update: &[ComplianceRecording],
) -> Vec<ComplianceRecording> {
    let mut all = bots.to_vec();
    for u in update {
        if u.state != "Left" && !all.iter().any(|b| b.bot == u.bot) {
            all.push(u.clone());
        }
    }
    all
}

/// `bots` with each of `back`'s departure state (a "Left" tombstone, or the
/// inactive state of a recorder that left) let go: recorders seen again
/// after leaving, their state not known (reduced), so the participant
/// list's answer for them counts ([`filled`]; Codex).
pub fn rejoined(bots: &[ComplianceRecording], back: &[String]) -> Vec<ComplianceRecording> {
    bots.iter()
        .filter(|b| !(back.contains(&b.bot) && (b.state == "Left" || b.state == "Inactive")))
        .cloned()
        .collect()
}

/// `bots` with each of `update`'s bots at its newest state (a bot not seen
/// before is added). A recorder that left is inactive from then on. A bot
/// that leaves before saying anything (one named only in reduced form, its
/// participant-list answer maybe still to come) is kept as a "Left"
/// tombstone at the departure's version: no state of its own ([`combined`]
/// skips it), but a late answer can't bring it back ([`filled`]; Codex),
/// while a newer roster entry (a rejoin) replaces it. An update whose
/// roster version is no newer than the one the bot's state came with is
/// stale (out of order) and changes nothing.
pub fn merged(
    bots: &[ComplianceRecording],
    update: &[ComplianceRecording],
) -> Vec<ComplianceRecording> {
    let mut all = bots.to_vec();
    for u in update {
        let left = u.state == "Left";
        match all.iter_mut().find(|b| b.bot == u.bot) {
            Some(b) if u.version != 0 && u.version <= b.version => {}
            Some(b) if left && b.state == "Left" => b.version = b.version.max(u.version),
            Some(b) if left => {
                b.state = "Inactive".to_string();
                b.targets.clear();
                b.version = b.version.max(u.version);
            }
            Some(b) => {
                let version = b.version.max(u.version);
                *b = u.clone();
                b.version = version;
            }
            None => all.push(u.clone()),
        }
    }
    all
}

/// The call's compliance recording from every bot's newest state, as
/// Teams' isComplianceRecording and complianceRecordingTargetNames: it
/// records while any bot does, for everyone an active bot's policy names;
/// `bot` lists the active bots (every bot's when none is). `None` when no
/// bot has said anything (a bot that left before saying anything, a "Left"
/// tombstone, hasn't).
pub fn combined(bots: &[ComplianceRecording]) -> Option<ComplianceRecording> {
    let bots: Vec<&ComplianceRecording> = bots.iter().filter(|b| b.state != "Left").collect();
    if bots.is_empty() {
        return None;
    }
    let active: Vec<&ComplianceRecording> = bots.iter().copied().filter(|b| b.active()).collect();
    if active.is_empty() {
        let failed = bots.iter().all(|b| b.state.eq_ignore_ascii_case("Failed"));
        return Some(ComplianceRecording {
            bot: bots
                .iter()
                .map(|b| b.bot.as_str())
                .collect::<Vec<_>>()
                .join(","),
            state: if failed { "Failed" } else { "Inactive" }.to_string(),
            targets: Vec::new(),
            version: 0,
        });
    }
    let mut targets: Vec<String> = active
        .iter()
        .flat_map(|b| b.targets.iter().cloned())
        .collect();
    targets.sort_by_key(|t| t.to_ascii_lowercase());
    targets.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
    Some(ComplianceRecording {
        bot: active
            .iter()
            .map(|b| b.bot.as_str())
            .collect::<Vec<_>>()
            .join(","),
        state: "Active".to_string(),
        targets,
        version: 0,
    })
}

/// The call window's compliance state (its `callComplianceJson`): the
/// combined state's `bot`, `state` and `targets`, with every bot's own
/// under `bots` for the next update to merge into. "" when there are no
/// bots; with only bots that left before saying anything, no state (an
/// empty `state`) but those bots, kept for the next update.
pub fn window_json(bots: &[ComplianceRecording]) -> String {
    if bots.is_empty() {
        return String::new();
    }
    let each: Vec<Value> = bots
        .iter()
        .map(|b| serde_json::json!({ "bot": b.bot, "state": b.state, "targets": b.targets, "version": b.version }))
        .collect();
    let Some(c) = combined(bots) else {
        return serde_json::json!({ "bot": "", "state": "", "targets": [], "bots": each })
            .to_string();
    };
    serde_json::json!({ "bot": c.bot, "state": c.state, "targets": c.targets, "bots": each })
        .to_string()
}

/// The bots a [`window_json`] holds (none for "" or anything else).
pub fn bots_from_window_json(json: &str) -> Vec<ComplianceRecording> {
    let Ok(v) = serde_json::from_str::<Value>(json) else {
        return Vec::new();
    };
    v.get("bots")
        .and_then(Value::as_array)
        .map(|bots| {
            bots.iter()
                .filter_map(|b| {
                    Some(ComplianceRecording {
                        bot: b.get("bot")?.as_str()?.to_string(),
                        state: b.get("state")?.as_str()?.to_string(),
                        targets: b
                            .get("targets")
                            .and_then(Value::as_array)
                            .map(|t| {
                                t.iter()
                                    .filter_map(|x| x.as_str().map(str::to_string))
                                    .collect()
                            })
                            .unwrap_or_default(),
                        version: b.get("version").and_then(Value::as_u64).unwrap_or(0),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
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
#[cfg_attr(ost_coverage, coverage(off))]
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
        let c = compliance_recordings(&ev).remove(0);
        assert_eq!(c.bot, BOT);
        assert!(c.active());
        assert_eq!(c.targets, ["8:orgid:ann", "8:orgid:bob"]);
        // Its metadata as a JSON string reads the same.
        let s = roster(Value::String(
            r#"{"__platform":{"recording":{"compliance":{"state":"Inactive"}}}}"#.into(),
        ));
        let c = compliance_recordings(&s).remove(0);
        assert!(!c.active() && c.targets.is_empty());
        // A bot without it, or a person, says nothing.
        assert!(compliance_recordings(&roster(serde_json::json!({}))).is_empty());
        // The join response's roster (`roster.participants`), for a
        // recorder already in the call when we join.
        let join = serde_json::json!({ "roster": { "participants": {
            BOT: { "endpoints": { "e1": { "endpointMetadata": { "__platform": { "recording": { "compliance": {
                "state": "Active", "targets": { "8:orgid:ann": {} } } } } } } } } } } });
        let c = compliance_recordings(&join).remove(0);
        assert!(c.active());
        assert_eq!(c.targets, ["8:orgid:ann"]);
        // A map whose values are the MRIs, as Teams reads it
        // (findComplianceRecordingTargetIds: targets[key]).
        let ev = roster(
            serde_json::json!({ "__platform": { "recording": { "compliance": {
            "state": "Active", "targets": { "0": "8:orgid:bob", "1": "8:orgid:ann" } } } } }),
        );
        assert_eq!(
            compliance_recordings(&ev).remove(0).targets,
            ["8:orgid:ann", "8:orgid:bob"]
        );
        // Keyed by object id (as measured live): a bare id is the MRI.
        let ev = roster(
            serde_json::json!({ "__platform": { "recording": { "compliance": {
            "state": "Active", "targets": { "592b29b1-4792-43bb-be43-3c024b7e41a5": {} } } } } }),
        );
        assert_eq!(
            compliance_recordings(&ev).remove(0).targets,
            ["8:orgid:592b29b1-4792-43bb-be43-3c024b7e41a5"]
        );
    }

    #[test]
    fn a_recorder_in_reduced_form_is_asked_about() {
        // The reduced form measured live: details and state, no endpoints.
        let ev = serde_json::json!({ "callAgentPath": "conversation/rosterUpdate/", "body": { "participants": {
            BOT: { "details": { "displayName": "Recorder" }, "state": "active" },
            "8:orgid:ann": { "details": { "displayName": "Ann" }, "state": "active" },
            "28:gone": { "details": {}, "state": "inactive" } } } });
        assert_eq!(reduced_bots(&ev), [BOT]);
        // (Its state isn't in the event: only the bot that left is read.)
        assert!(compliance_recordings(&ev).iter().all(|c| c.bot != BOT));
        // A full entry isn't reduced.
        let full = roster(
            serde_json::json!({ "__platform": { "recording": { "compliance": {
            "state": "Active", "targets": { "x": "8:orgid:ann" } } } } }),
        );
        assert!(reduced_bots(&full).is_empty());
        // The participant list's answer, endpoints as a list or by id.
        for eps in [
            serde_json::json!([{ "endpointMetadata": { "__platform": { "recording": { "compliance": {
                "state": "Active", "targets": { "x": "8:orgid:ann" } } } } } }]),
            serde_json::json!({ "e1": { "endpointMetadata": { "__platform": { "recording": { "compliance": {
                "state": "Active", "targets": { "x": "8:orgid:ann" } } } } } } }),
        ] {
            let reply = serde_json::json!({ "response": { "participants": [
                { "id": "8:orgid:ann", "displayName": "Ann" },
                { "id": BOT, "displayName": "Recorder", "endpoints": eps } ] } });
            let c = compliance_in_participants(&reply);
            assert_eq!(c.len(), 1);
            assert!(c[0].active());
            assert_eq!(c[0].targets, ["8:orgid:ann"]);
            assert!(participant_shape(&reply, BOT).contains(&"endpoints".to_string()));
        }
        // Whichever comes first, each bot counts once at its newest state.
        let fetched = vec![bot(BOT, "Active", &["8:orgid:ann"])];
        let mut later = bot(BOT, "Active", &["8:orgid:ann"]);
        later.version = 7;
        let all = merged(&merged(&[], &fetched), &[later]);
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].version, 7);
        let left = ComplianceRecording {
            bot: BOT.into(),
            state: "Left".into(),
            targets: vec![],
            version: 8,
        };
        assert!(!merged(&all, &[left])[0].active());
    }

    #[test]
    fn a_participant_list_answer_only_fills_a_recorder_not_known() {
        // The roster said Inactive (version 8) after the list was asked;
        // the list's unversioned Active must not bring the recording back.
        let mut known = bot(BOT, "Inactive", &[]);
        known.version = 8;
        let all = filled(&[known.clone()], &[bot(BOT, "Active", &["8:orgid:ann"])]);
        assert_eq!(all, [known]);
        // A recorder not known yet is added; one that left isn't.
        let all = filled(&[], &[bot(BOT, "Active", &["8:orgid:ann"])]);
        assert!(all[0].active());
        assert!(filled(&[], &[bot(BOT, "Left", &[])]).is_empty());
    }

    fn bot(id: &str, state: &str, targets: &[&str]) -> ComplianceRecording {
        ComplianceRecording {
            bot: id.to_string(),
            state: state.to_string(),
            targets: targets.iter().map(|t| t.to_string()).collect(),
            version: 0,
        }
    }

    #[test]
    fn every_recorder_counts_not_the_first_one_listed() {
        const OTHER: &str = "28:66666666-7777-8888-9999-000000000000";
        // One event naming two recorders, the inactive one first: both read.
        let meta = |state: &str, who: &str| {
            serde_json::json!({ "__platform": { "recording": { "compliance": {
            "state": state, "targets": { who: {} } } } } })
        };
        let ev = serde_json::json!({ "body": { "participants": {
            BOT: { "endpoints": { "e1": { "endpointMetadata": meta("Inactive", "8:orgid:ann") } } },
            OTHER: { "endpoints": { "e1": { "endpointMetadata": meta("Active", "8:orgid:bob") } } }
        } } });
        let both = compliance_recordings(&ev);
        assert_eq!(both.len(), 2);
        let c = combined(&both).unwrap();
        assert!(c.active());
        assert_eq!(c.bot, OTHER);
        assert_eq!(c.targets, ["8:orgid:bob"]);
        // A later inactive update from one bot leaves the other recording.
        let now = merged(
            &[
                bot(BOT, "Active", &["8:orgid:ann"]),
                bot(OTHER, "Active", &["8:orgid:bob"]),
            ],
            &[bot(BOT, "Inactive", &[])],
        );
        let c = combined(&now).unwrap();
        assert!(c.active());
        assert_eq!(c.bot, OTHER);
        assert_eq!(c.targets, ["8:orgid:bob"]);
        // Two active bots: everyone either policy names, once.
        let c = combined(&[
            bot(BOT, "Active", &["8:orgid:Ann", "8:orgid:me"]),
            bot(OTHER, "Active", &["8:orgid:ann", "8:orgid:bob"]),
        ])
        .unwrap();
        assert_eq!(c.bot, format!("{BOT},{OTHER}"));
        assert_eq!(c.targets, ["8:orgid:Ann", "8:orgid:bob", "8:orgid:me"]);
        // None recording: inactive (failed only when every bot failed).
        let c = combined(&merged(&now, &[bot(OTHER, "Inactive", &[])])).unwrap();
        assert_eq!((c.state.as_str(), c.targets.len()), ("Inactive", 0));
        let c = combined(&[bot(BOT, "Failed", &[]), bot(OTHER, "Failed", &[])]).unwrap();
        assert_eq!(c.state, "Failed");
        assert_eq!(combined(&[]), None);
    }

    #[test]
    fn a_recorder_that_leaves_stops_recording() {
        // The roster's departure: the bot's state, no endpoint metadata.
        let left = serde_json::json!({ "body": { "participants": {
            BOT: { "state": "inactive" },
            "28:other": { "state": "inactive" }
        } } });
        let update = compliance_recordings(&left);
        assert_eq!(update.len(), 2);
        assert!(update.iter().all(|u| u.state == "Left" && !u.active()));
        let before = vec![bot(BOT, "Active", &["8:orgid:ann"])];
        let after = merged(&before, &update);
        // The recorder is inactive; a bot that never recorded is only a
        // tombstone (no state of its own).
        assert_eq!(
            after,
            vec![bot(BOT, "Inactive", &[]), bot("28:other", "Left", &[])]
        );
        let c = combined(&after).unwrap();
        assert!(!c.active());
        assert_eq!(c.bot, BOT);
        // Nobody recorded: a bot leaving leaves no compliance state, only
        // its tombstone.
        let gone = merged(&[], &update);
        assert!(gone.iter().all(|b| b.state == "Left"));
        assert_eq!(combined(&gone), None);
        let json: Value = serde_json::from_str(&window_json(&gone)).unwrap();
        assert_eq!(json["state"], "");
        assert_eq!(bots_from_window_json(&window_json(&gone)), gone);
    }

    #[test]
    fn a_recorder_back_after_leaving_is_answered_anew() {
        // Recording, then gone (inactive), then seen reduced again: its
        // departure goes, and the participant list's answer counts.
        let mut rec = bot(BOT, "Active", &["8:orgid:ann"]);
        rec.version = 4;
        let left = ComplianceRecording {
            bot: BOT.into(),
            state: "Left".into(),
            targets: vec![],
            version: 6,
        };
        let gone = merged(&[rec], &[left]);
        assert_eq!(gone[0].state, "Inactive");
        assert_eq!(
            combined(&filled(&gone, &[bot(BOT, "Active", &[])]))
                .unwrap()
                .state,
            "Inactive"
        );
        let back = rejoined(&gone, &[BOT.to_string()]);
        assert!(back.is_empty());
        assert!(
            combined(&filled(&back, &[bot(BOT, "Active", &["8:orgid:ann"])]))
                .unwrap()
                .active()
        );
        // A tombstone goes the same way; another bot's state stays.
        let tomb = vec![bot(BOT, "Left", &[]), bot("28:other", "Active", &[])];
        assert_eq!(
            rejoined(&tomb, &[BOT.to_string()]),
            vec![bot("28:other", "Active", &[])]
        );
        // A recorder recording now isn't touched.
        let on = vec![bot(BOT, "Active", &[])];
        assert_eq!(rejoined(&on, &[BOT.to_string()]), on);
    }

    #[test]
    fn a_reduced_bot_that_leaves_before_its_answer_stays_gone() {
        const OTHER: &str = "28:66666666-7777-8888-9999-000000000000";
        // Seen reduced (no state), asked about, gone before the answer:
        // the departure is kept, and the late unversioned Active answer
        // doesn't bring it back (Codex).
        let left = ComplianceRecording {
            bot: BOT.into(),
            state: "Left".into(),
            targets: vec![],
            version: 9,
        };
        let gone = merged(&[], std::slice::from_ref(&left));
        assert_eq!(gone, vec![left.clone()]);
        let late = filled(&gone, &[bot(BOT, "Active", &["8:orgid:ann"])]);
        assert_eq!(combined(&late), None);
        // Through the window's JSON too, as the backend holds it.
        let held = bots_from_window_json(&window_json(&gone));
        assert_eq!(combined(&filled(&held, &[bot(BOT, "Active", &[])])), None);
        // A second departure keeps the tombstone (no inactive state).
        let mut again = left.clone();
        again.version = 10;
        assert_eq!(merged(&gone, &[again])[0].state, "Left");
        // A rejoin (a newer roster entry) replaces it.
        let mut back = bot(BOT, "Active", &["8:orgid:ann"]);
        back.version = 11;
        assert!(combined(&merged(&gone, &[back])).unwrap().active());
        // Beside a recorder, a tombstone changes nothing.
        let mut rec = bot(OTHER, "Active", &["8:orgid:bob"]);
        rec.version = 3;
        let c = combined(&merged(&[rec], &[left])).unwrap();
        assert_eq!((c.bot.as_str(), c.state.as_str()), (OTHER, "Active"));
    }

    #[test]
    fn the_window_keeps_each_bot_for_the_next_update() {
        assert_eq!(window_json(&[]), "");
        assert!(bots_from_window_json("").is_empty());
        let bots = vec![
            bot(BOT, "Inactive", &[]),
            bot("28:b", "Active", &["8:orgid:ann"]),
        ];
        let json = window_json(&bots);
        let v: Value = serde_json::from_str(&json).unwrap();
        assert_eq!(v["state"], "Active");
        assert_eq!(v["bot"], "28:b");
        assert_eq!(v["targets"], serde_json::json!(["8:orgid:ann"]));
        assert_eq!(bots_from_window_json(&json), bots);
        // The next update merges into what the window holds.
        let next = window_json(&merged(
            &bots_from_window_json(&json),
            &[bot("28:b", "Inactive", &[])],
        ));
        let v: Value = serde_json::from_str(&next).unwrap();
        assert_eq!(v["state"], "Inactive");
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

    #[test]
    fn an_older_roster_update_never_replaces_a_newer_one() {
        let update = |state: &str, version: u64| {
            serde_json::json!({ "body": { "participants": { BOT: { "state": "active", "version": version,
                "endpoints": { "e1": { "endpointMetadata": { "__platform": { "recording": { "compliance": {
                    "state": state, "targets": { "8:orgid:ann": {} } } } } } } } } } } })
        };
        let active = merged(&[], &compliance_recordings(&update("Active", 7)));
        assert!(combined(&active).unwrap().active());
        // Version 5 "Inactive" arrives after version 7 "Active": stale.
        let late = merged(&active, &compliance_recordings(&update("Inactive", 5)));
        assert_eq!(late, active);
        // Its own version again changes nothing either; a newer one does.
        assert_eq!(
            merged(&active, &compliance_recordings(&update("Inactive", 7))),
            active
        );
        let stopped = merged(&active, &compliance_recordings(&update("Inactive", 8)));
        assert!(!combined(&stopped).unwrap().active());
        assert_eq!(stopped[0].version, 8);
        // The version survives the window's JSON, so the next update is
        // checked against it.
        let kept = bots_from_window_json(&window_json(&active));
        assert_eq!(kept[0].version, 7);
        assert_eq!(
            merged(&kept, &compliance_recordings(&update("Inactive", 6))),
            kept
        );
        // Updates without a version (0) apply as before.
        let unversioned = merged(&active, &[bot(BOT, "Inactive", &[])]);
        assert!(!combined(&unversioned).unwrap().active());
    }
}
