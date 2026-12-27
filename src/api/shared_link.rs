// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! One sharing link of a file: what SharePoint says about it, and changing
//! it in place, as OneDrive's Manage Access does behind a link's gear
//! (OneDrive's picker code, build odsp-web-prod_2026-11-06.005; TASK-1298).

use super::sharing::{ItemRef, Person, create_link_for, person, results, s};
use anyhow::Result;
use serde_json::{Value, json};

/// Who a link lets in: anyone, the organisation, or the people named.
const ANYONE: i64 = 0;
const ORGANISATION: i64 = 1;
const SPECIFIC_PEOPLE: i64 = 2;

/// SharePoint's roles, as links carry them.
const VIEW: i64 = 1;
const EDIT: i64 = 2;
const REVIEW: i64 = 6;
const RESTRICTED_VIEW: i64 = 7;
const SUBMIT: i64 = 8;
const MANAGE_LIST: i64 = 9;

/// The link kind that says nothing itself: scope and role stand beside it.
const FLEXIBLE: i64 = 6;

/// A sharing link.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
pub struct Link {
    pub url: String,
    pub share_id: String,
    pub kind: i64,
    /// 0 anyone, 1 the organisation, 2 specific people.
    pub scope: i64,
    pub edit: bool,
    /// SharePoint's role: 1 view, 2 edit, 6 review, 7 view without
    /// download, 8 upload only, 9 edit a list.
    pub role: i64,
    pub expiration: String,
    pub requires_password: bool,
    /// Who set the password last.
    pub password_by: String,
    /// An Anyone link whose people must sign in all the same.
    pub sign_in: bool,
    /// What a file request asks for.
    pub description: String,
    pub members: Vec<Person>,
}

/// A link's scope: the one SharePoint names, else what its kind says. A
/// flexible link (an Anyone link with a password is one) says it only in
/// its other fields.
fn scope(details: &Value) -> i64 {
    match (
        details["Scope"].as_i64(),
        details["LinkKind"].as_i64().unwrap_or_default(),
    ) {
        (Some(named @ ANYONE..=SPECIFIC_PEOPLE), _) => named,
        (_, 4 | 5) => ANYONE,
        (_, 2 | 3) => ORGANISATION,
        (_, FLEXIBLE) if details["AllowsAnonymousAccess"] == true => ANYONE,
        (_, FLEXIBLE) if details["RestrictedShareMembership"] == false => ORGANISATION,
        _ => SPECIFIC_PEOPLE,
    }
}

fn role(details: &Value, edit: bool) -> i64 {
    if details["IsCreateOnlyLink"] == true {
        SUBMIT
    } else if details["IsManageListLink"] == true {
        MANAGE_LIST
    } else if edit {
        EDIT
    } else if details["IsReviewLink"] == true {
        REVIEW
    } else if details["BlocksDownload"] == true {
        RESTRICTED_VIEW
    } else {
        VIEW
    }
}

/// One of GetSharingInformation's links; None for one not made yet.
pub(super) fn read(link: &Value) -> Option<Link> {
    let details = &link["linkDetails"];
    let url = s(&details["Url"]);
    if url.is_empty() {
        return None;
    }
    let kind = details["LinkKind"].as_i64().unwrap_or_default();
    let edit = details["IsEditLink"]
        .as_bool()
        .unwrap_or(matches!(kind, 3 | 5));
    Some(Link {
        url,
        share_id: s(&details["ShareId"]),
        kind,
        scope: scope(details),
        edit,
        role: role(details, edit),
        expiration: s(&details["Expiration"]),
        requires_password: details["RequiresPassword"].as_bool().unwrap_or_default(),
        password_by: s(&details["PasswordLastModifiedBy"]["name"]),
        sign_in: details["TrackLinkUsers"].as_bool().unwrap_or_default(),
        description: s(&details["Description"]),
        members: results(&link["linkMembers"])
            .iter()
            .map(|m| person(m, if edit { EDIT } else { VIEW }, false))
            .collect(),
    })
}

/// A link as its settings page leaves it: everything the link had, with
/// what was changed there. (No Debug: it holds a password.)
#[derive(Clone, Default, serde::Deserialize)]
#[serde(default)]
pub struct Change {
    pub share_id: String,
    pub kind: i64,
    pub scope: i64,
    pub role: i64,
    /// ISO; none: the link doesn't expire.
    pub expiration: String,
    pub requires_password: bool,
    pub sign_in: bool,
    pub description: String,
    /// A new password; none: the link keeps the one it has.
    pub password: String,
}

/// ShareLink's body for a link that is there already: its `shareId` makes
/// SharePoint change that link rather than make one.
pub fn change_body(c: &Change) -> Value {
    let anyone = c.scope == ANYONE;
    let has_password = c.requires_password || !c.password.is_empty();
    let kind = if c.role > EDIT || (anyone && (has_password || c.sign_in)) {
        FLEXIBLE
    } else {
        c.kind
    };
    let mut settings = json!({
        "allowAnonymousAccess": anyone && !c.sign_in,
        "linkKind": kind,
        "expiration": if c.expiration.is_empty() { Value::Null } else { Value::from(c.expiration.as_str()) },
        "role": c.role,
        "restrictShareMembership": c.scope == SPECIFIC_PEOPLE,
        "updatePassword": !c.password.is_empty(),
        "password": c.password,
        "shareId": c.share_id,
        "scope": c.scope,
        "nav": "",
    });
    if anyone {
        settings["trackLinkUsers"] = json!(c.sign_in);
    }
    if !c.description.is_empty() {
        settings["description"] = json!(c.description);
    }
    json!({"request": {"createLink": true, "settings": settings}})
}

/// Change a link.
pub async fn change(item: &ItemRef, c: &Change) -> Result<()> {
    // Without its id SharePoint would make a new link.
    anyhow::ensure!(!c.share_id.is_empty(), "The link has no id");
    create_link_for(item, &change_body(c)).await?;
    Ok(())
}

#[cfg(test)]
#[path = "shared_link_tests.rs"]
mod tests;
