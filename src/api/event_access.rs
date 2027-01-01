// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Who a new webinar or town hall may be open to, by the organization's
//! events policy (TASK-1245; `teamsEventsPolicy` of the effective policies,
//! see [`super::custom_emoji::effective_policies`]). Read in Teams 26334's
//! own code, not captured on the wire:
//! - a webinar's is `eventAccessType`, a town hall's
//!   `townhallEventAttendeeAccess`;
//! - the Events app's form takes the choices a policy rules out and shows
//!   them disabled; a policy it doesn't have rules nothing out;
//! - the classic form has a webinar Public only where the policy says
//!   `Everyone` (one it doesn't have doesn't), and asks a town hall's only
//!   where `enableTownHallEventAccessbyAdminPolicy` is on. OST asks it
//!   unless that is off: the service refuses such an event all the same.

use serde_json::{Value, json};

/// The access choices, as OST's form names them.
const PUBLIC: &str = "Public";
const ORGANIZATION: &str = "Organization";

/// What a policy's value rules out. A value OST doesn't know isn't
/// `Everyone`, so Public is out.
fn ruled_out(policy: &str) -> &'static [&'static str] {
    match policy.to_ascii_lowercase().as_str() {
        "everyone" => &[],
        "invitedusersinorganizationandguests" => &[PUBLIC, ORGANIZATION],
        _ => &[PUBLIC],
    }
}

/// The policy named `key` anywhere in `policies`, however it is cased; an
/// empty one is none.
fn policy<'v>(policies: &'v Value, key: &str) -> Option<&'v str> {
    match policies {
        Value::Object(o) => o
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case(key))
            .and_then(|(_, v)| v.as_str())
            .map(str::trim)
            .filter(|v| !v.is_empty())
            .or_else(|| o.values().find_map(|v| policy(v, key))),
        Value::Array(a) => a.iter().find_map(|v| policy(v, key)),
        _ => None,
    }
}

/// One form's answer: the policy ("" when it isn't known), and the choices
/// it rules out (`unknown` when it isn't known).
fn rule(policy: Option<&str>, unknown: &'static [&'static str]) -> Value {
    json!({
        "policy": policy.unwrap_or_default(),
        "refused": policy.map_or(unknown, ruled_out),
    })
}

/// The access rules of both forms for both kinds of event: `{app, classic:
/// {webinar, townhall: {policy, refused}}}`. `policies`: the effective
/// policies as read, None when they couldn't be; `town_hall_check`: ECS
/// `enableTownHallEventAccessbyAdminPolicy`.
pub fn rules(policies: Option<&Value>, town_hall_check: Option<&Value>) -> Value {
    let read = |key| policies.and_then(|p| policy(p, key));
    let webinar = read("eventAccessType");
    let town_hall = read("townhallEventAttendeeAccess");
    let unchecked = town_hall_check.and_then(Value::as_bool) == Some(false);
    json!({
        "app": { "webinar": rule(webinar, &[]), "townhall": rule(town_hall, &[]) },
        "classic": {
            "webinar": rule(webinar, &[PUBLIC]),
            "townhall": if unchecked { rule(Some("Everyone"), &[]) } else { rule(town_hall, &[]) },
        },
    })
}

#[cfg(test)]
#[path = "event_access_tests.rs"]
mod tests;
