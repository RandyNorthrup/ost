// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Teams' "Manage your apps" (the Store header's gear), as Teams desktop
//! builds it (GraphQL installedAppsForUser, worker `j$t` / `b$t`; measured
//! on winpc 2026-11-20, docs/spec/store.md "Manage your apps"):
//! - your apps: your personal entitlements in the states Installed,
//!   AdminPreInstalled, InstalledAndFavorited or PreConsented
//!   (`disablePreConsentedAppsInManageApps` off), the apps shared with you
//!   (`GET {mt}/beta/users/apps/entitlements`,
//!   enableSharedInstalledAppsInManageApps), and the apps installed in your
//!   teams (`GET {mt}/beta/chats/{team thread}/apps/entitlements`, states
//!   Installed / AdminPreInstalled / InstalledAndFavorited);
//! - the multimodal AI bot left out (ECS `calling.multiModalAiBotId`);
//! - sorted Recently used (your apps usage order, the rest after), A-Z or
//!   Z-A, apps with an update first;
//! - each row expands to where the app is: "Personal app" and the teams.

use std::collections::{BTreeMap, HashMap};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use super::client::TeamsClient;
use super::tabs;

/// An installed app that has an update available (Teams'
/// `installedAppsForUser`: `isUpdateAvailable`, `updateCount`; TASK-0722).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct AppUpdate {
    /// The app's id in lower case.
    pub id: String,
    /// The definition's newer version.
    pub version: String,
}

/// A team (or your personal scope) an app is installed in.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct AppPlace {
    /// The team's thread; empty for your personal app.
    pub thread: String,
    pub name: String,
    pub group_id: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct InstalledApp {
    pub id: String,
    pub name: String,
    pub developer: String,
    pub icon: String,
    /// You have it for yourself ("Personal app").
    pub personal: bool,
    pub teams: Vec<AppPlace>,
    /// Teams' Copy link: `https://teams.microsoft.com/l/app/{id}?source=…`.
    pub link: String,
    /// Shared with you (Taos): Teams can't copy a link for an external app.
    pub shared: bool,
    /// How you got it, for "Your agents and apps"' chips: `you` (Added by
    /// you), `org` (Added by your org: preinstalled or pre-consented),
    /// `built` (Built for your org: your org's own app), `shared` (Shared
    /// with you), or `team` (only in your teams).
    pub source: String,
    /// It has an update (Teams' `isUpdateAvailable`; TASK-0722).
    pub update: bool,
    /// The newer definition version when `update` is true; empty otherwise.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub update_version: String,
}

/// Teams' burnt-in multimodal AI bot (config-prod multiModalAiBotId).
const MULTIMODAL_AI_BOT: &str = "875394b0-da93-4f18-8a00-33dd8c4c4613";

const PERSONAL_STATES: [&str; 4] = [
    "Installed",
    "AdminPreInstalled",
    "InstalledAndFavorited",
    "PreConsented",
];
const TEAM_STATES: [&str; 3] = ["Installed", "AdminPreInstalled", "InstalledAndFavorited"];

/// Teams' copy link for an app (`$$t`: `{deepLinkDomain}/l/app/{id}` with
/// `source=manage-apps-copy-link`).
pub fn copy_link(id: &str) -> String {
    format!(
        "https://teams.microsoft.com/l/app/{}?source=manage-apps-copy-link",
        tabs::encode_uri_component(id)
    )
}

fn app_from(d: &serde_json::Value) -> InstalledApp {
    let s = |k: &str| {
        d.get(k)
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string()
    };
    let id = s("id");
    InstalledApp {
        link: copy_link(&id),
        id,
        name: s("name"),
        developer: s("developerName"),
        icon: tabs::https_url(&s("largeImageUrl")),
        ..Default::default()
    }
}

/// The list as Teams builds it from its three sources (personal
/// entitlements with their definitions, shared apps, and each team's
/// installed apps with the team's name), before sorting.
pub fn merge(
    personal: &[(String, String)],
    definitions: &serde_json::Value,
    shared: &[serde_json::Value],
    teams: &[(AppPlace, Vec<serde_json::Value>)],
    hidden: &[String],
) -> Vec<InstalledApp> {
    let mut out: Vec<InstalledApp> = Vec::new();
    let mut index: HashMap<String, usize> = HashMap::new();
    let put =
        |app: InstalledApp, out: &mut Vec<InstalledApp>, index: &mut HashMap<String, usize>| {
            let key = app.id.to_lowercase();
            if let Some(&i) = index.get(&key) {
                out[i] = app;
            } else {
                index.insert(key, out.len());
                out.push(app);
            }
        };
    // Shared apps first, your own over them (Teams' Map([...shared,
    // ...personal]), by app id only: a shared Planner beside your own
    // Planner shows twice in Teams, measured on winpc 2026-11-21).
    // Teams keeps shared apps in its store by id, so that's their order.
    let mut shared_sorted: Vec<&serde_json::Value> = shared.iter().collect();
    shared_sorted.sort_by_key(|d| {
        d.get("id")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_lowercase()
    });
    for d in shared_sorted {
        if d.get("state")
            .and_then(|v| v.as_str())
            .is_some_and(|s| s != "Installed")
        {
            continue;
        }
        let mut a = app_from(d);
        a.personal = true;
        a.shared = true;
        a.source = "shared".into();
        if !a.id.is_empty() {
            put(a, &mut out, &mut index);
        }
    }
    for (id, state) in personal {
        if !PERSONAL_STATES.contains(&state.as_str()) {
            continue;
        }
        let Some(d) = definitions.get(id) else {
            continue;
        };
        let mut a = app_from(d);
        a.personal = true;
        let own = d
            .get("tenantId")
            .and_then(|v| v.as_str())
            .is_some_and(|t| !t.is_empty())
            && d.get("externalId").is_some();
        a.source = if own {
            "built"
        } else if state == "AdminPreInstalled" || state == "PreConsented" {
            "org"
        } else {
            "you"
        }
        .into();
        put(a, &mut out, &mut index);
    }
    for (place, apps) in teams {
        for d in apps {
            let state = d.get("state").and_then(|v| v.as_str()).unwrap_or_default();
            if !TEAM_STATES.contains(&state) {
                continue;
            }
            let id = d
                .get("id")
                .and_then(|v| v.as_str())
                .unwrap_or_default()
                .to_lowercase();
            if let Some(&i) = index.get(&id) {
                out[i].teams.push(place.clone());
            } else {
                let mut a = app_from(d);
                a.source = "team".into();
                a.teams.push(place.clone());
                put(a, &mut out, &mut index);
            }
        }
    }
    let bot_of = |id: &str| -> String {
        definitions
            .get(id)
            .or_else(|| {
                shared
                    .iter()
                    .find(|d| d.get("id").and_then(|v| v.as_str()) == Some(id))
            })
            .and_then(|d| {
                d.pointer("/bots/0/botId")
                    .or_else(|| d.pointer("/bots/0/id"))
                    .and_then(|v| v.as_str())
            })
            .unwrap_or_default()
            .to_lowercase()
    };
    out.retain(|a| {
        let bot = bot_of(&a.id);
        !a.id.is_empty() && !is_hidden(&a.id, &bot, hidden)
    });
    out
}

fn bot_id_in(def: &serde_json::Value) -> String {
    def.pointer("/bots/0/botId")
        .or_else(|| def.pointer("/bots/0/id"))
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_lowercase()
}

fn is_hidden(id: &str, bot: &str, hidden: &[String]) -> bool {
    hidden.iter().any(|h| {
        h.eq_ignore_ascii_case(id)
            || (!bot.is_empty() && h.to_lowercase().trim_start_matches("28:") == bot)
    })
}

fn hidden_apps() -> Vec<String> {
    // Teams hides the multimodal AI bot (ECS calling.enableMultiModalAiHideBot,
    // on; multiModalAiBotId, Teams' default below when ECS leaves it out).
    let hide = super::ecs::setting("calling", "enableMultiModalAiHideBot")
        .and_then(|v| v.as_bool())
        .unwrap_or(true);
    if hide {
        vec![
            super::ecs::setting("calling", "multiModalAiBotId")
                .and_then(|v| v.as_str().map(str::to_string))
                .unwrap_or_else(|| MULTIMODAL_AI_BOT.to_string()),
        ]
    } else {
        Vec::new()
    }
}

/// A team's apps from an aggregatedEntitlements answer asked with team
/// threads: each `teamsEntitlements[thread]` entry's definition with its
/// state.
pub fn team_apps_from(agg: &serde_json::Value, thread: &str) -> Vec<serde_json::Value> {
    let defs = agg
        .pointer("/value/definitions")
        .cloned()
        .unwrap_or_default();
    agg.pointer("/value/teamsEntitlements")
        .and_then(|t| t.get(thread))
        .and_then(|l| l.as_array())
        .into_iter()
        .flatten()
        .filter_map(|e| {
            let id = e.get("id")?.as_str()?;
            let mut d = defs
                .get(id)
                .cloned()
                .filter(|d| d.is_object())
                .unwrap_or_else(|| serde_json::json!({ "id": id }));
            d["state"] = e.get("state").cloned().unwrap_or_default();
            Some(d)
        })
        .collect()
}

/// Teams' sorts: "Recently used" (the usage order, the rest after in
/// their own order), "A-Z" or "Z-A" by name, with apps that have an
/// update first (keeping each group's chosen order).
pub fn sort(apps: &mut [InstalledApp], how: &str, mru: &[String]) {
    match how {
        "az" => apps.sort_by_key(|a| a.name.to_lowercase()),
        "za" => {
            apps.sort_by_key(|a| a.name.to_lowercase());
            apps.reverse()
        }
        _ => {
            let pos: HashMap<String, usize> = mru
                .iter()
                .enumerate()
                .map(|(i, a)| (a.to_lowercase(), i))
                .collect();
            apps.sort_by_key(|a| pos.get(&a.id.to_lowercase()).copied().unwrap_or(usize::MAX));
        }
    }
    // Stable sort: updated apps lead, each partition keeps its chosen order.
    apps.sort_by_key(|a| !a.update);
}

/// Your apps that have an update, as Teams 26304's `appEntitlementsToApps`
/// (worker module 89568 `eE`, read on testpc1 2026-12-12, TASK-0722)
/// marks `isUpdateAvailable`: a personal installed entitlement (in
/// `PERSONAL_STATES`, not hidden) with an `installedVersion` other than
/// its definition's non-empty `version`, whose installed definition (keyed
/// `"{id}_{installedVersion}"`, else by `id`) exists and can't be upgraded
/// without asking (`appUpgradeInfo.canBeContextlessAutoUpgraded`).
/// Returns `app_id (lower case) -> definition version`. Teams'
/// `installedAppsForUser.updateCount` counts these entries.
pub fn apps_with_updates(agg: &serde_json::Value, hidden: &[String]) -> BTreeMap<String, String> {
    let defs = &agg["value"]["definitions"];
    let installed = &agg["value"]["installedDefinitions"];
    let mut out = BTreeMap::new();
    for e in agg
        .pointer("/value/userEntitlements")
        .and_then(|u| u.as_object())
        .into_iter()
        .flat_map(|o| o.values())
        .filter_map(|l| l.as_array())
        .flatten()
    {
        let Some(id) = e
            .get("id")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
        else {
            continue;
        };
        let Some(state) = e.get("state").and_then(|v| v.as_str()) else {
            continue;
        };
        if !PERSONAL_STATES.contains(&state) {
            continue;
        }
        let Some(def) = defs.get(id) else { continue };
        let bot = bot_id_in(def);
        if is_hidden(id, &bot, hidden) {
            continue;
        }
        let Some(version) = e
            .get("installedVersion")
            .and_then(|v| v.as_str())
            .filter(|v| !v.is_empty())
        else {
            continue;
        };
        let Some(def_version) = def
            .get("version")
            .and_then(|v| v.as_str())
            .filter(|v| !v.is_empty())
        else {
            continue;
        };
        if def_version == version {
            continue;
        }
        let id_lower = id.to_lowercase();
        let key_lower = format!("{id_lower}_{version}");
        let key_raw = format!("{id}_{version}");
        let Some(inst) = installed
            .get(&key_lower)
            .or_else(|| installed.get(&key_raw))
            .or_else(|| installed.get(id))
            .or_else(|| installed.get(&id_lower))
        else {
            continue;
        };
        let auto = inst
            .pointer("/appUpgradeInfo/canBeContextlessAutoUpgraded")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        if !auto {
            out.insert(id_lower, def_version.to_string());
        }
    }
    out
}

/// Your installed apps that have an update, for the Store's Manage your
/// apps badge (Teams' `installedAppsForUser`: `isUpdateAvailable`; its
/// `updateCount` is how many).
pub async fn available_updates(client: &TeamsClient) -> Result<Vec<AppUpdate>> {
    let (base, token) = tabs::middle_tier(client).await?;
    let agg: serde_json::Value = client
        .http()
        .post(format!(
            "{base}/beta/users/apps/aggregatedEntitlements?appbarview=userpinned"
        ))
        .bearer_auth(&token)
        .json(&serde_json::json!([]))
        .send()
        .await?
        .error_for_status()
        .context("Your apps")?
        .json()
        .await?;
    let hidden = hidden_apps();
    Ok(apps_with_updates(&agg, &hidden)
        .into_iter()
        .map(|(id, version)| AppUpdate { id, version })
        .collect())
}

/// Your installed apps for Manage your apps, sorted `how` ("recent",
/// "az", "za"), the ones with an update first (as Teams lists them).
pub async fn installed(client: &TeamsClient, how: &str) -> Result<Vec<InstalledApp>> {
    let (base, token) = tabs::middle_tier(client).await?;
    let agg: serde_json::Value = client
        .http()
        .post(format!(
            "{base}/beta/users/apps/aggregatedEntitlements?appbarview=userpinned"
        ))
        .bearer_auth(&token)
        .json(&serde_json::json!([]))
        .send()
        .await?
        .error_for_status()
        .context("Your apps")?
        .json()
        .await?;
    let personal: Vec<(String, String)> = agg
        .pointer("/value/userEntitlements")
        .and_then(|u| u.as_object())
        .into_iter()
        .flat_map(|o| o.values())
        .filter_map(|l| l.as_array())
        .flatten()
        .filter_map(|e| {
            Some((
                e.get("id")?.as_str()?.to_string(),
                e.get("state")?.as_str()?.to_string(),
            ))
        })
        .collect();
    let definitions = agg
        .pointer("/value/definitions")
        .cloned()
        .unwrap_or_default();
    let shared: Vec<serde_json::Value> = async {
        let v: serde_json::Value = client
            .http()
            .get(format!("{base}/beta/users/apps/entitlements"))
            .bearer_auth(&token)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;
        anyhow::Ok(v.as_array().cloned().unwrap_or_default())
    }
    .await
    .unwrap_or_default();
    // Your teams (not archived), as the team list has them.
    let joined: serde_json::Value = client
        .graph_get("/me/joinedTeams?$select=id,displayName,internalId,isArchived")
        .await?
        .json()
        .await?;
    let mut teams = Vec::new();
    for t in joined
        .get("value")
        .and_then(|v| v.as_array())
        .into_iter()
        .flatten()
    {
        if t.get("isArchived")
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
        {
            continue;
        }
        let group = t
            .get("id")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string();
        if uuid::Uuid::parse_str(&group).is_err() {
            continue;
        }
        // The team's thread (Graph leaves internalId empty here): its
        // General channel's id.
        let mut thread = t
            .get("internalId")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string();
        if thread.is_empty() {
            thread = async {
                let v: serde_json::Value = client
                    .graph_get(&format!("/teams/{group}/primaryChannel?$select=id"))
                    .await?
                    .json()
                    .await?;
                anyhow::Ok(
                    v.get("id")
                        .and_then(|i| i.as_str())
                        .unwrap_or_default()
                        .to_string(),
                )
            }
            .await
            .unwrap_or_default();
        }
        if !thread.starts_with("19:") || thread.len() > 200 {
            continue;
        }
        let place = AppPlace {
            thread,
            name: t
                .get("displayName")
                .and_then(|v| v.as_str())
                .unwrap_or_default()
                .to_string(),
            group_id: group,
        };
        teams.push((place, Vec::new()));
    }
    // The apps installed in your teams, as Teams' teamInstalledAppsManager
    // gets them: the same aggregated entitlements with the teams' threads
    // as the body (`teamsEntitlements`: thread → [{id, state}], with their
    // definitions).
    let threads: Vec<String> = teams.iter().map(|(p, _)| p.thread.clone()).collect();
    if !threads.is_empty() {
        let agg: serde_json::Value = client
            .http()
            .post(format!(
                "{base}/beta/users/apps/aggregatedEntitlements?appbarview=userpinned"
            ))
            .bearer_auth(&token)
            .json(&threads)
            .send()
            .await?
            .error_for_status()
            .context("Your teams' apps")?
            .json()
            .await?;
        for (place, apps) in teams.iter_mut() {
            *apps = team_apps_from(&agg, &place.thread);
        }
    }
    let hidden = hidden_apps();
    let mut apps = merge(&personal, &definitions, &shared, &teams, &hidden);
    let updates = apps_with_updates(&agg, &hidden);
    for a in apps.iter_mut() {
        if a.personal
            && !a.shared
            && let Some(ver) = updates.get(&a.id.to_lowercase())
        {
            a.update = true;
            a.update_version = ver.clone();
        }
    }
    let mru = super::tab_add::apps_usage(client).await;
    sort(&mut apps, how, &mru);
    Ok(apps)
}

/// Remove an app from where it is: your personal app (`DELETE {mt}/beta/
/// users/apps/entitlements/{app}`) or a team (`DELETE {mt}/beta/teams/
/// {team thread}/apps/entitlements/{app}`), as Teams. Remove does.
pub async fn uninstall(client: &TeamsClient, app_id: &str, thread: &str) -> Result<()> {
    anyhow::ensure!(
        !app_id.is_empty() && app_id.len() < 200 && !app_id.contains(['/', '?', '#']),
        "Not an app"
    );
    let (base, token) = tabs::middle_tier(client).await?;
    let app = tabs::encode_uri_component(app_id);
    let url = if thread.is_empty() {
        format!("{base}/beta/users/apps/entitlements/{app}")
    } else {
        anyhow::ensure!(
            thread.starts_with("19:") && thread.len() < 200,
            "Not a team"
        );
        format!(
            "{base}/beta/teams/{}/apps/entitlements/{app}",
            tabs::encode_uri_component(thread)
        )
    };
    client
        .http()
        .delete(url)
        .bearer_auth(token)
        .send()
        .await?
        .error_for_status()
        .context("Remove app")?;
    Ok(())
}

/// Upload an app ▸ Submit an app to your org: the app package (.zip)
/// goes to your admin for approval, as Teams' uploadTenantStagedApp sends
/// a new one (`POST {mt}/beta/users/tenantapps/definitions/appPackage`,
/// the zip as the body). Returns the staged app's id.
pub async fn submit_app(client: &TeamsClient, package: &std::path::Path) -> Result<String> {
    anyhow::ensure!(
        package
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("zip")),
        "Choose an app package (.zip)"
    );
    let body = std::fs::read(package).context("Read the app package")?;
    anyhow::ensure!(
        body.len() < 50 * 1024 * 1024,
        "The app package is too large"
    );
    let (base, token) = tabs::middle_tier(client).await?;
    let v: serde_json::Value = client
        .http()
        .post(format!(
            "{base}/beta/users/tenantapps/definitions/appPackage"
        ))
        .bearer_auth(token)
        .header("content-type", "application/zip")
        .body(body)
        .send()
        .await?
        .error_for_status()
        .context("Submit app")?
        .json()
        .await
        .unwrap_or_default();
    Ok(v.get("id")
        .and_then(|i| i.as_str())
        .unwrap_or_default()
        .to_string())
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    #[test]
    fn the_list_merges_like_teams() {
        let defs = serde_json::json!({
            "p1": {"id": "p1", "name": "Praise", "developerName": "Microsoft Corporation", "largeImageUrl": "https://x/p.png"},
            "pl": {"id": "pl", "name": "Planner", "officeAssetId": "WA1"},
            "perm": {"id": "perm", "name": "Chat"},
        });
        let personal = vec![
            ("p1".to_string(), "Installed".to_string()),
            ("pl".to_string(), "Installed".to_string()),
            ("perm".to_string(), "InstalledAndPermanent".to_string()),
        ];
        let shared = vec![
            serde_json::json!({"id": "s1", "name": "Surveys", "state": "Installed"}),
            serde_json::json!({"id": "s2", "name": "Planner", "officeAssetId": "WA1", "state": "Installed"}),
        ];
        let team = AppPlace {
            thread: "19:t@thread.tacv2".into(),
            name: "OST Test Team".into(),
            group_id: "g".into(),
        };
        let teams = vec![(
            team.clone(),
            vec![
                serde_json::json!({"id": "p1", "name": "Praise", "state": "Installed"}),
                serde_json::json!({"id": "l1", "name": "Lists", "state": "Installed"}),
                serde_json::json!({"id": "c1", "name": "Copilot", "state": "PreConsented"}),
                serde_json::json!({"id": "w1", "name": "Website", "state": "InstalledAndPermanent"}),
            ],
        )];
        let mut apps = merge(&personal, &defs, &shared, &teams, &[]);
        let names: Vec<&str> = apps.iter().map(|a| a.name.as_str()).collect();
        // A shared Planner and your own Planner are two rows, as in Teams.
        assert_eq!(names, ["Surveys", "Planner", "Praise", "Planner", "Lists"]);
        assert_eq!(apps[2].teams, vec![team.clone()]);
        assert!(apps[2].personal && !apps[4].personal);
        assert_eq!(
            apps[2].link,
            "https://teams.microsoft.com/l/app/p1?source=manage-apps-copy-link"
        );
        sort(&mut apps, "recent", &["l1".to_string(), "p1".to_string()]);
        assert_eq!(
            apps.iter().map(|a| a.id.as_str()).collect::<Vec<_>>(),
            ["l1", "p1", "s1", "s2", "pl"]
        );
        sort(&mut apps, "za", &[]);
        assert_eq!(apps[0].name, "Surveys");
        sort(&mut apps, "az", &[]);
        assert_eq!(apps[0].name, "Lists");
    }

    #[test]
    fn team_apps_come_with_their_definitions() {
        let agg = serde_json::json!({ "value": {
            "teamsEntitlements": { "19:t@thread.tacv2": [{ "id": "l1", "state": "Installed" }, { "id": "x", "state": "NotInstalled" }] },
            "definitions": { "l1": { "id": "l1", "name": "Lists", "developerName": "Microsoft Corporation" } }
        }});
        let apps = team_apps_from(&agg, "19:t@thread.tacv2");
        assert_eq!(apps.len(), 2);
        assert_eq!(apps[0]["name"], "Lists");
        assert_eq!(apps[0]["state"], "Installed");
        assert_eq!(apps[1]["id"], "x");
        assert!(team_apps_from(&agg, "19:other@thread.tacv2").is_empty());
    }

    #[test]
    fn updates_as_teams_marks_them() {
        // Older installedVersion with its installedDefinition; fallback lookup
        // by bare id; auto-upgraded; up to date; missing installedDefinition;
        // missing installedVersion; missing/empty definition version; non-
        // installed states (Uninstalled, InstalledAndPermanent, Featured);
        // hidden app id and hidden bot id.
        let agg = serde_json::json!({"value": {
            "userEntitlements": {"p": [
                {"id": "Old", "state": "Installed", "installedVersion": "1.0"},
                {"id": "ById", "state": "AdminPreInstalled", "installedVersion": "1.0"},
                {"id": "auto", "state": "Installed", "installedVersion": "1.0"},
                {"id": "same", "state": "Installed", "installedVersion": "2.0"},
                {"id": "lost", "state": "Installed", "installedVersion": "1.0"},
                {"id": "none", "state": "Installed"},
                {"id": "nodefver", "state": "Installed", "installedVersion": "1.0"},
                {"id": "emptydefver", "state": "Installed", "installedVersion": "1.0"},
                {"id": "removed", "state": "Uninstalled", "installedVersion": "1.0"},
                {"id": "perm", "state": "InstalledAndPermanent", "installedVersion": "1.0"},
                {"id": "feat", "state": "Featured", "installedVersion": "1.0"},
                {"id": "hidden-id", "state": "Installed", "installedVersion": "1.0"},
                {"id": "hidden-bot", "state": "Installed", "installedVersion": "1.0"}
            ]},
            "definitions": {
                "Old": {"version": "2.0"},
                "ById": {"version": "3.1"},
                "auto": {"version": "2.0"},
                "same": {"version": "2.0"},
                "lost": {"version": "2.0"},
                "none": {"version": "2.0"},
                "nodefver": {},
                "emptydefver": {"version": ""},
                "removed": {"version": "2.0"},
                "perm": {"version": "2.0"},
                "feat": {"version": "2.0"},
                "hidden-id": {"version": "2.0"},
                "hidden-bot": {"version": "2.0", "bots": [{"botId": "bot-9"}]}
            },
            "installedDefinitions": {
                "old_1.0": {"version": "1.0"},
                "ById": {"version": "1.0"},
                "auto_1.0": {"appUpgradeInfo": {"canBeContextlessAutoUpgraded": true}},
                "same_2.0": {},
                "none": {},
                "nodefver_1.0": {},
                "emptydefver_1.0": {},
                "removed_1.0": {},
                "perm_1.0": {},
                "feat_1.0": {},
                "hidden-id_1.0": {},
                "hidden-bot_1.0": {}
            }
        }});
        let got = apps_with_updates(&agg, &["HIDDEN-ID".into(), "28:BOT-9".into()]);
        assert_eq!(
            got,
            BTreeMap::from([
                ("byid".to_string(), "3.1".to_string()),
                ("old".to_string(), "2.0".to_string()),
            ])
        );
    }

    #[test]
    fn sort_puts_updates_first_in_every_order() {
        let mk = |id: &str, name: &str, update: bool| InstalledApp {
            id: id.into(),
            name: name.into(),
            update,
            ..Default::default()
        };
        let mut apps = vec![
            mk("a", "Alpha", false),
            mk("d", "Delta", true),
            mk("b", "Bravo", true),
            mk("c", "Charlie", false),
        ];
        sort(&mut apps, "az", &[]);
        assert_eq!(
            apps.iter().map(|a| a.id.as_str()).collect::<Vec<_>>(),
            ["b", "d", "a", "c"]
        );
        sort(&mut apps, "za", &[]);
        assert_eq!(
            apps.iter().map(|a| a.id.as_str()).collect::<Vec<_>>(),
            ["d", "b", "c", "a"]
        );
        sort(
            &mut apps,
            "recent",
            &["c".into(), "d".into(), "a".into(), "b".into()],
        );
        assert_eq!(
            apps.iter().map(|a| a.id.as_str()).collect::<Vec<_>>(),
            ["d", "b", "c", "a"]
        );
    }
}

#[cfg(test)]
#[path = "manage_apps_net_tests.rs"]
mod net_tests;
