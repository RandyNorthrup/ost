// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Whose choice read receipts are: your messaging policy's
//! `readReceiptsEnabledType` (Teams' core setting `receiptsEnabledType`,
//! default "UserPreference"; TASK-1177).
//!
//! It comes with the messaging policy OST reads anyway, for the custom
//! emoji and link previews ([`super::custom_emoji::messaging_policy`]): each
//! reply is noted here, by account, and no request is made for it. Kept in
//! memory only: until this run has read the policy it isn't known, and the
//! user's own switch decides, as before; a policy the admin changed counts
//! from the next read, at the latest at the next start's. The rule over it
//! is [`super::messages::receipts_on_as_known`].

use super::client::TeamsClient;
use super::custom_emoji::find;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Mutex;

/// Who has read receipts on, by the messaging policy.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ReceiptsPolicy {
    /// "None": nobody. No read horizons are read and no Seen is shown.
    Nobody,
    /// "Everyone", whatever the user's own switch says.
    Everyone,
    /// "UserPreference": the user's own switch decides. Also while the
    /// policy isn't known, or says something else.
    #[default]
    UserPreference,
}

impl ReceiptsPolicy {
    /// The policy's value, as Teams compares it (exactly).
    fn from_value(value: &str) -> Self {
        match value {
            "None" => Self::Nobody,
            "Everyone" => Self::Everyone,
            _ => Self::UserPreference,
        }
    }

    /// Whether receipts are on, with your own switch at `own`.
    pub fn on(self, own: bool) -> bool {
        match self {
            Self::Nobody => false,
            Self::Everyone => true,
            Self::UserPreference => own,
        }
    }
}

/// An account's policy as last read, and whether that turned its receipts
/// on or off, or into or out of "None", since [`take_changed`] last asked.
#[derive(Clone, Copy, Default)]
struct Kept {
    policy: ReceiptsPolicy,
    changed: bool,
}

static KEPT: Mutex<Option<HashMap<String, Kept>>> = Mutex::new(None);

fn with<R>(f: impl FnOnce(&mut HashMap<String, Kept>) -> R) -> R {
    f(KEPT
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get_or_insert_with(Default::default))
}

/// Whose policy: the account (and, in tests, the test server, so tests at
/// once don't share one).
fn key(mri: &str) -> String {
    #[cfg(any(test, feature = "test-support"))]
    if let Some((addr, id)) = crate::auth::token_hosts::test_route::id() {
        return format!("{mri}@{addr}#{id}");
    }
    mri.to_string()
}

/// What an effective-policies reply says of it. A reply with a messaging
/// policy that leaves it out is Teams' default; one with no messaging
/// policy at all says nothing, and what was known stays (Teams replaces
/// only the namespaces a reply has).
fn said(reply: &Value) -> Option<ReceiptsPolicy> {
    const NAMESPACE: &str = "teamsMessagingPolicy";
    if let Some(v) = find(reply, "readReceiptsEnabledType") {
        return Some(ReceiptsPolicy::from_value(v.as_str().unwrap_or_default()));
    }
    let named = find(reply, NAMESPACE).is_some_and(Value::is_object)
        || find(reply, "policyName").and_then(Value::as_str) == Some(NAMESPACE);
    named.then(ReceiptsPolicy::default)
}

/// Note the messaging policy `reply` brought for `client`'s account.
pub(super) fn note(client: &TeamsClient, reply: &Value) {
    let (Some(policy), Some(mri)) = (said(reply), client.self_mri()) else {
        return;
    };
    let own = super::messages::own_receipts_on(client);
    // (What the open chat shows: whether receipts are on, and whether
    // "None" hides everything. With your own switch off, a Read by list or
    // a kept Seen can still be drawn from before that was known, and must go
    // when "None" comes, though receipts were off before and after.)
    let shown = |p: ReceiptsPolicy| (p.on(own), p == ReceiptsPolicy::Nobody);
    with(|kept| {
        let k = kept.entry(key(&mri)).or_default();
        k.changed |= shown(k.policy) != shown(policy);
        k.policy = policy;
    });
}

/// The policy as last read for the account `mri` (no request).
pub fn of(mri: &str) -> ReceiptsPolicy {
    with(|kept| kept.get(&key(mri)).map(|k| k.policy)).unwrap_or_default()
}

/// Whether the account signed in now shows no Seen and no Read by anywhere:
/// its read receipts are off as far as known (no request), by its policy or
/// by its own switch ([`super::messages::receipts_on_as_known`], TASK-1263).
pub fn hides_seen() -> bool {
    TeamsClient::as_stored().is_some_and(|c| !super::messages::receipts_on_as_known(&c))
}

/// Whether a policy read since the last call turned `client`'s receipts on
/// or off: true once for each change, so the open chat follows it once.
pub fn take_changed(client: &TeamsClient) -> bool {
    let Some(mri) = client.self_mri() else {
        return false;
    };
    with(|kept| {
        kept.get_mut(&key(&mri))
            .is_some_and(|k| std::mem::take(&mut k.changed))
    })
}
