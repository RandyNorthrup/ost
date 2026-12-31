// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! What a meeting that calls us in says of itself before there is a call to
//! take it (TASK-1238). Its conversation counts us in from the attach on,
//! while the invitation still rings and while it's being answered, so its
//! updates come then too: what it asks before it lets us in
//! ([`JoinChecks`]), and its capability, which says whether it hides
//! attendee names. Each clone of an invitation shares one
//! [`InvitationNews`], and so does its answer: an update noted on the
//! invitation is seen by the answer already under way.

use std::sync::{Arc, Mutex, MutexGuard};

use serde_json::Value;

use super::join_checks::{JoinChecks, join_checks};
use super::meeting_options::{MeetingCapability, meeting_capability, meeting_capability_after};
use super::update_order::UpdateOrder;

/// What its updates have said since the attach.
#[derive(Debug, Clone, Default)]
pub struct InvitationNews(Arc<Mutex<News>>);

#[derive(Debug, Default)]
struct News {
    checks: JoinChecks,
    /// The updates that named the capability, in the order they came.
    capability: Vec<Value>,
}

impl InvitationNews {
    fn get(&self) -> MutexGuard<'_, News> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// An update of the meeting's: what it asks of us (`me`) counts as the
    /// attach's answer does, and its capability is kept for the call.
    /// Whether it asks anything.
    pub fn note(&self, update: &Value, me: &str) -> bool {
        let asked = join_checks(update, me);
        let mut news = self.get();
        news.checks.merge(&asked);
        if meeting_capability(update).is_some() {
            news.capability.push(update.clone());
        }
        asked.any()
    }

    /// What it has asked for since the attach.
    pub fn checks(&self) -> JoinChecks {
        self.get().checks.clone()
    }

    /// The capability that was `before` (the attach's answer) once the
    /// updates kept here are taken, those older than one `order` has had
    /// left out. They're taken once.
    pub(super) fn capability_after(
        &self,
        before: Option<MeetingCapability>,
        order: &mut UpdateOrder,
    ) -> Option<MeetingCapability> {
        let updates = std::mem::take(&mut self.get().capability);
        updates.iter().fold(before, |cap, update| {
            if order.is_late(update) {
                return cap;
            }
            meeting_capability_after(update, &cap.unwrap_or_default()).or(cap)
        })
    }
}

/// The meeting asked for something while our answer was on its way, after
/// the attach's answer was read: nothing was opened.
#[derive(Debug)]
pub(super) struct AskedMeanwhile;

impl std::fmt::Display for AskedMeanwhile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("The meeting asks something before you join it")
    }
}

impl std::error::Error for AskedMeanwhile {}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;
    use serde_json::json;

    const ME: &str = "8:orgid:me";

    fn update(n: i64, capability: Value) -> Value {
        json!({
            "callAgentPath": "conversation/conversationUpdate/",
            "body": { "sequenceNumber": n, "meetingDetails": { "meetingCapability": capability } },
        })
    }

    /// One clone's news is every clone's: what is noted on the invitation
    /// while it's answered reaches the answer.
    #[test]
    fn every_clone_of_an_invitation_shares_its_news() {
        let rings = InvitationNews::default();
        let answered = rings.clone();
        let asks = |s: Value| json!({ "body": { "conversationUpdate": { "selfParticipant": s } } });
        assert!(!rings.note(&asks(json!({ "enableCaptcha": false })), ME));
        assert!(!answered.checks().any());
        assert!(rings.note(&asks(json!({ "enforceConsentToJoin": true })), ME));
        assert!(answered.checks().consent && !answered.checks().captcha);
        // Asked once, it stays asked.
        assert!(!rings.note(&asks(json!({ "enforceConsentToJoin": false })), ME));
        assert!(answered.checks().consent);
        assert!(!InvitationNews::default().checks().any());
    }

    /// The capability is the attach's, then each update's: a partial one
    /// keeps the hidden names, one older than the attach's answer changes
    /// nothing, and a meeting that never names one has none.
    #[test]
    fn the_capability_follows_the_updates_kept() {
        let hide = MeetingCapability {
            mask_identities: true,
            ..Default::default()
        };
        let after = |before: Option<MeetingCapability>, updates: &[Value]| {
            let news = InvitationNews::default();
            for u in updates {
                assert!(!news.note(u, ME), "a capability asks nothing");
            }
            let mut order = UpdateOrder::from_answer(&json!({ "sequenceNumber": 5 }));
            let cap = news.capability_after(before, &mut order);
            // Taken once.
            assert_eq!(news.capability_after(before, &mut order), before);
            cap
        };
        assert_eq!(after(None, &[]), None);
        assert_eq!(after(Some(hide), &[]), Some(hide));
        let hides = update(6, json!({ "maskIdentitiesForRole": ["attendee"] }));
        let hidden = after(None, std::slice::from_ref(&hides)).unwrap();
        assert!(hidden.mask_identities && !hidden.locked);
        let lock = update(7, json!({ "lockMeeting": true }));
        let both = after(None, &[hides, lock]).unwrap();
        assert!(both.mask_identities && both.locked);
        let shows = |n| update(n, json!({ "maskIdentitiesForRole": null }));
        assert!(!after(Some(hide), &[shows(6)]).unwrap().mask_identities);
        assert_eq!(after(Some(hide), &[shows(4)]), Some(hide), "an older one");
        // An event that names no capability changes nothing.
        assert_eq!(after(Some(hide), &[json!({ "body": {} })]), Some(hide));
    }
}
