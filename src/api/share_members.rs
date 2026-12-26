// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Which members of a chat or channel can't open a file shared there, and
//! Give access for them (docs/spec/share-this-file.md, TASK-1082).
//!
//! Teams 26334 asks this for the posted file card; OST asks it in Share
//! this file, once a chat or channel is picked. The roster is read as it is
//! now (someone who left the chat isn't in it), people are asked about by
//! their directory sign-in name (a guest's is `…#EXT#@…`, not their
//! address), and only people SharePoint answered for are ever named: anyone
//! the directory doesn't know (deleted, or of another organization) is left
//! out, not called shut out.

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::client::TeamsClient;
use super::sharing::{self, ItemRef};

/// People asked about in one request (Teams' checkAccessRecipientsLimit).
pub const CHECK_AT_ONCE: usize = 30;
/// People one Give access reaches (Teams' inviteApiUserPayloadLimit), so
/// also how many of a bigger chat's members are asked about.
pub const GRANT_LIMIT: usize = 100;

/// Whose roster a conversation's people are on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Roster {
    /// A chat's own (1:1, group or meeting).
    Chat(String),
    /// A team's, or a private or shared channel's own: this thread's.
    Team(String),
}

/// A member who can't open the file.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShutOut {
    /// Their directory id.
    pub oid: String,
    /// A guest: a link for the organization isn't for them.
    #[serde(default)]
    pub guest: bool,
}

/// The check's answer.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct MembersAccess {
    pub no_access: Vec<ShutOut>,
    /// [`GRANT_LIMIT`] when there are more people than that (only so many
    /// were asked about, and get access), else 0.
    pub limit: usize,
}

/// The other people in `roster`, one more than [`GRANT_LIMIT`] at most.
async fn people(client: &TeamsClient, roster: &Roster) -> Result<Vec<String>> {
    let mut mris = match roster {
        Roster::Chat(id) => super::files::member_mris(client, id).await?,
        Roster::Team(thread) => {
            // (You may be among them: one more is asked for.)
            super::channels::thread_members_in_order(client, thread, GRANT_LIMIT + 2)
                .await?
                .into_iter()
                .filter(|m| crate::identity::is_person_mri(m))
                .filter(|m| !client.identity().is_some_and(|me| me.is_me(m)))
                .collect()
        }
    };
    mris.truncate(GRANT_LIMIT + 1);
    Ok(mris)
}

/// Which of `roster`'s other members can't open `item`.
pub async fn check(client: &TeamsClient, item: &ItemRef, roster: &Roster) -> Result<MembersAccess> {
    if client.is_personal() || item.site.is_empty() || item.item.is_empty() {
        return Ok(MembersAccess::default());
    }
    let mris = people(client, roster).await.context("Members")?;
    let limit = if mris.len() > GRANT_LIMIT {
        GRANT_LIMIT
    } else {
        0
    };
    let oids: Vec<&str> = mris
        .iter()
        .take(GRANT_LIMIT)
        .filter_map(|m| crate::identity::work_object_id(m))
        .filter(|o| uuid::Uuid::parse_str(o).is_ok())
        .collect();
    if oids.is_empty() {
        return Ok(MembersAccess {
            no_access: Vec::new(),
            limit,
        });
    }
    let paths: Vec<String> = oids
        .iter()
        .map(|o| format!("/users/{o}?$select=userPrincipalName"))
        .collect();
    // (upn in lower case, directory id)
    let known: Vec<(String, String)> = super::drive_speed::graph_gets(client, &paths)
        .await
        .into_iter()
        .zip(&oids)
        .filter_map(|(u, oid)| {
            let upn = u?["userPrincipalName"].as_str()?.to_ascii_lowercase();
            (!upn.is_empty()).then(|| (upn, oid.to_string()))
        })
        .collect();
    if known.is_empty() {
        bail!("None of the members could be looked up");
    }
    let upns: Vec<String> = known.iter().map(|(u, _)| u.clone()).collect();
    let answers = futures::future::try_join_all(
        upns.chunks(CHECK_AT_ONCE)
            .map(|c| sharing::check_access(item, c)),
    )
    .await?;
    let shut: Vec<String> = answers
        .into_iter()
        .flatten()
        .filter(|(_, ok)| !ok)
        .map(|(u, _)| u.to_ascii_lowercase())
        .collect();
    Ok(MembersAccess {
        no_access: known
            .into_iter()
            .filter(|(u, _)| shut.contains(u))
            .map(|(u, oid)| ShutOut {
                oid,
                guest: u.contains("#ext#"),
            })
            .collect(),
        limit,
    })
}

/// Teams' invite, by directory id. Each gets access of their own to the
/// file (`requireSignIn`), not a link: the message carries the link. It
/// lets them view the file, no more, and nobody gets a mail about it.
pub fn grant_body(people: &[ShutOut]) -> Value {
    json!({
        "recipients": people.iter().take(GRANT_LIMIT).map(|p| json!({ "objectId": p.oid })).collect::<Vec<_>>(),
        "roles": ["read"],
        "requireSignIn": true,
        "sendInvitation": false,
    })
}

/// Whether the invite's answer says everyone got access: a partial success
/// (HTTP 207) names the ones who didn't in its entries.
pub fn granted(reply: &Value) -> bool {
    let entries = reply["value"].as_array().map(Vec::as_slice);
    entries.is_some_and(|v| {
        !v.is_empty()
            && v.iter().all(|e| {
                e["error"].is_null()
                    && e["failedRecipientResults"]
                        .as_array()
                        .is_none_or(Vec::is_empty)
            })
    })
}

/// Let `people` view the file; an error unless all of them got access.
pub async fn grant(item: &ItemRef, people: &[ShutOut]) -> Result<()> {
    if people.is_empty() {
        bail!("Nobody to give access to");
    }
    let id = item.item.trim_matches(|c| c == '{' || c == '}');
    if uuid::Uuid::parse_str(id).is_err() {
        bail!("Not a SharePoint file");
    }
    let reply = sharing::post_with(
        &format!(
            "{}/_api/v2.0/sites/root/items/{}/driveItem/invite",
            item.site.trim_end_matches('/'),
            id.to_ascii_lowercase()
        ),
        &grant_body(people),
        &[
            ("accept", "application/json"),
            ("content-type", "application/json"),
            ("prefer", "ReturnSpecificErrorCode,PartialSuccess"),
            ("scenario", "TeamsFiles"),
            ("application", "Teams_Maglev"),
        ],
    )
    .await
    .context("Giving access")?;
    if !granted(&reply) {
        bail!("Not everyone got access");
    }
    Ok(())
}

#[cfg(test)]
#[path = "share_members_net_tests.rs"]
mod net_tests;
