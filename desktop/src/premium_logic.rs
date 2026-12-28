// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Teams Premium's pill, ··· menu row and dialog: what the window shows of
//! api::premium::entry's answer, decided apart from the service calls
//! (TASK-0943.11). premium_view asks the services in turn and applies
//! these.

use super::*;
use api::premium::{Entry, MenuRow, Pill, Trial};

/// What the licence details say of Teams Premium.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Licence {
    /// A Premium licence (isTPManagement).
    pub tp_management: bool,
    /// The trial's own licence (isTeamsPremiumSelfAssigned).
    pub self_assigned: bool,
}

impl Licence {
    /// Neither when the details couldn't be read or don't say.
    pub(super) fn read(license: Option<&serde_json::Value>) -> Self {
        let flag = |k: &str| {
            license
                .and_then(|l| l.get(k))
                .and_then(|v| v.as_bool())
                .unwrap_or(false)
        };
        Licence {
            tp_management: flag("isTPManagement"),
            self_assigned: flag("isTeamsPremiumSelfAssigned"),
        }
    }

    /// Whether the trial is read from its own reply, not the eligibility's
    /// (api::premium::trial's `licensed`).
    pub(super) fn licensed(self) -> bool {
        self.tp_management || self.self_assigned
    }
}

/// Why Premium can't be shown: only when neither the policy nor the trial
/// could be read (the policy's error); with one of them it is still shown.
pub(super) fn unreadable<'a>(
    policy: &'a anyhow::Result<String>,
    trial: &anyhow::Result<Option<Trial>>,
) -> Option<&'a anyhow::Error> {
    match (policy, trial) {
        (Err(e), Err(_)) => Some(e),
        _ => None,
    }
}

/// Nothing of Premium shown, and why.
pub(super) fn not_shown(error: &str) -> serde_json::Value {
    json!({ "mode": "none", "error": error })
}

/// The ECS premium settings api::premium::EntryConfig reads, those ECS
/// sets (`setting`: api::ecs::setting's premium namespace).
pub(super) fn entry_settings(
    setting: impl Fn(&str) -> Option<serde_json::Value>,
) -> serde_json::Value {
    let ecs: serde_json::Map<String, serde_json::Value> = [
        "enableTeamsPremiumGlobalEntry",
        "enableLazyEligibilityCheckGlobalEntry",
        "enableDtbPolicyCheck",
        "enableTeamsPremiumPolicyDisabledGlobalEntry",
        "enableTeamsPremiumLicensedBenefitsGlobal",
        "premiumTitleBarConfig",
    ]
    .iter()
    .filter_map(|k| Some((k.to_string(), setting(k)?)))
    .collect();
    serde_json::Value::Object(ecs)
}

/// Teams Premium as Teams' title bar, ··· menu and Premium dialog show it,
/// for QML (premium_view says what each field is). `days` are the trial's
/// days left, shown when the pill has none of its own.
pub(super) fn shown(
    e: &Entry,
    trial: Option<&Trial>,
    days: Option<i64>,
    policy: &str,
    setting: impl Fn(&str) -> Option<serde_json::Value>,
) -> serde_json::Value {
    // A premium ECS switch that is on unless ECS turns it off (Teams'
    // defaults for the post-trial page's buttons).
    let flag = |k: &str| setting(k).and_then(|v| v.as_bool()).unwrap_or(true);
    let in_trial = matches!(e.menu, Some(MenuRow::Benefits));
    let mode = match e.menu {
        Some(MenuRow::Benefits) => "trial",
        Some(MenuRow::Unlock) => "offer",
        Some(MenuRow::Get) => "ended",
        None => "none",
    };
    json!({
        "pill": match e.pill {
            Some(Pill::DaysLeft(_)) => "days",
            Some(Pill::PostTrial) | Some(Pill::PreTrial) => "get",
            None => "",
        },
        "daysLeft": match e.pill { Some(Pill::DaysLeft(d)) => Some(d), _ => days },
        "menu": match e.menu {
            Some(MenuRow::Unlock) => "unlock",
            Some(MenuRow::Benefits) => "benefits",
            Some(MenuRow::Get) => "get",
            None => "",
        },
        "benefitsRow": e.benefits_row,
        "mode": mode,
        "offered": mode == "offer",
        "inTrial": in_trial,
        "policy": policy,
        "endDate": trial.and_then(|t| t.end_date.clone()),
        // The post-trial page's buttons (Teams: Request a license with ECS
        // enableTeamsPremiumLicenseRequest; Buy now with
        // enableTeamsPremiumDTBSelfPurchase and a policy that allows
        // buying, opening teamsPremiumCenterSelfPurchaseLink).
        "licenseRequest": flag("enableTeamsPremiumLicenseRequest"),
        "selfPurchase": flag("enableTeamsPremiumDTBSelfPurchase")
            && api::premium::self_purchase_allowed(policy),
        "selfPurchaseLink": setting("teamsPremiumCenterSelfPurchaseLink")
            .and_then(|v| v.as_str().map(str::to_string))
            .unwrap_or_else(|| api::premium::SELF_PURCHASE_LINK.to_string()),
    })
}

#[cfg(test)]
#[path = "premium_logic_tests.rs"]
mod tests;
