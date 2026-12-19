// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Your organization's meeting backgrounds (Teams Premium's custom meeting
//! backgrounds; TASK-0641), as Teams' customVideoBackgroundsService
//! `getTenantPolicyImages` reads them (Teams 26304, bundle 527114, read on
//! 2026-12-11):
//!
//! - the meeting branding policy (`teamsMeetingBrandingPolicy`) must turn
//!   them on (`enableMeetingBackgroundImages`);
//! - with ECS Host `enableLicenseCheckForTeamsPremium` on (off by default)
//!   the licence must be Teams Premium (`isTPCustomization`) or Advanced
//!   Communications (`isAdvComms`), unless ECS Calling
//!   `enableIsAdvCommsBypass`;
//! - the policy's `meetingBackgroundImages` are sorted by `order` (none
//!   counts as 0) and each is served by the media store (AMS) from its
//!   object id: `v1/objects/{id}/views/imgpsh_fullsize` for the
//!   background and `…/views/imgo` for its thumbnail.

use anyhow::{Context as _, Result};

use super::client::TeamsClient;

/// One of your organization's backgrounds.
#[derive(Debug, Clone, PartialEq)]
pub struct TenantBackground {
    /// The AMS object id.
    pub id: String,
    pub name: String,
    /// The background and its thumbnail (AMS, which wants the Skype token).
    pub src: String,
    pub thumb: String,
    /// The organization requires it (Teams' enableRequiredTenantBackground
    /// then offers only the required ones).
    pub required: bool,
}

/// The AMS object id in an image's address (Teams' amsIdRegex: the part
/// after `v1/objects/`).
pub fn ams_object_id(uri: &str) -> Option<String> {
    let at = uri.to_ascii_lowercase().find("v1/objects/")? + "v1/objects/".len();
    let id: String = uri[at..]
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_' || *c == '|')
        .collect();
    (!id.is_empty()).then_some(id)
}

/// Whether your licence lets you have them (`licence`: Teams' authz
/// licenseDetails): always unless Teams' licence check is on.
pub fn licensed(license_check: bool, adv_comms_bypass: bool, licence: &serde_json::Value) -> bool {
    let flag = |k: &str| licence.get(k).and_then(|v| v.as_bool()) == Some(true);
    !license_check || adv_comms_bypass || flag("isAdvComms") || flag("isTPCustomization")
}

/// The backgrounds the effective policies (`/beta/users/effectivePolicies`
/// with teamsMeetingBrandingPolicy) give, with `ams` the media store's
/// address; none while the policy doesn't turn them on.
pub fn from_policy(effective: &serde_json::Value, ams: &str) -> Vec<TenantBackground> {
    let Some(policy) = effective.pointer("/teamsMeetingBrandingPolicy/value") else {
        return Vec::new();
    };
    if policy
        .get("enableMeetingBackgroundImages")
        .and_then(|v| v.as_bool())
        != Some(true)
    {
        return Vec::new();
    }
    let mut images: Vec<&serde_json::Value> = policy
        .get("meetingBackgroundImages")
        .and_then(|v| v.as_array())
        .map(|a| a.iter().collect())
        .unwrap_or_default();
    // (A stable sort, as Teams' keeps equal orders as listed.)
    images.sort_by_key(|i| i.get("order").and_then(|o| o.as_i64()).unwrap_or(0));
    let ams = ams.trim_end_matches('/');
    images
        .into_iter()
        .filter_map(|i| {
            let uri = i.get("imageUri").and_then(|v| v.as_str())?;
            let object = ams_object_id(uri)?;
            Some(TenantBackground {
                name: i
                    .get("name")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_string(),
                src: format!("{ams}/v1/objects/{object}/views/imgpsh_fullsize"),
                thumb: format!("{ams}/v1/objects/{object}/views/imgo"),
                required: i.get("isRequired").and_then(|v| v.as_bool()) == Some(true),
                id: object,
            })
        })
        .collect()
}

/// Your organization's backgrounds, read as Teams reads them; empty when
/// the policy or the licence doesn't give any.
pub async fn tenant_backgrounds(client: &TeamsClient) -> Result<Vec<TenantBackground>> {
    // (ECS sends a flag as a boolean or as its text; the area's key may be
    // capitalized.)
    let flag = |areas: &[&str], key: &str| {
        areas
            .iter()
            .find_map(|a| super::ecs::setting(a, key))
            .is_some_and(|v| {
                v.as_bool() == Some(true)
                    || v.as_str().is_some_and(|t| t.eq_ignore_ascii_case("true"))
            })
    };
    let check = flag(&["host", "Host"], "enableLicenseCheckForTeamsPremium");
    let bypass = flag(&["calling", "Calling"], "enableIsAdvCommsBypass");
    if check && !bypass {
        // (No licence details yet: an error, so the load is tried again;
        // not a licence without Premium.)
        let licence = super::ecs::license(client)
            .await
            .context("Licence details unavailable")?;
        if !licensed(check, bypass, &licence) {
            tracing::info!(
                "meeting branding policy: not read (Teams' Premium licence check, no Premium licence)"
            );
            return Ok(Vec::new());
        }
    }
    let ams = client.ams_url().context("No media store address")?;
    let effective =
        super::custom_emoji::effective_policies(client, &["teamsMeetingBrandingPolicy"])
            .await
            .context("Meeting branding policy")?;
    let policy = effective.pointer("/teamsMeetingBrandingPolicy/value");
    tracing::info!(
        policy = policy.is_some(),
        images_on = policy
            .and_then(|p| p.get("enableMeetingBackgroundImages"))
            .and_then(|v| v.as_bool()),
        "meeting branding policy"
    );
    Ok(from_policy(&effective, &ams))
}

/// A meeting's `brandingInfo` in a join answer or call event, wherever its
/// `meetingDetails` sits (as `calling::meeting_options::meeting_type` reads it).
pub fn branding_info(json: &serde_json::Value) -> Option<&serde_json::Value> {
    [
        "/meetingDetails/brandingInfo",
        "/conversationResponse/meetingDetails/brandingInfo",
        "/conversation/meetingDetails/brandingInfo",
    ]
    .iter()
    .find_map(|p| json.pointer(p))
}

/// A meeting's theme (Teams Premium's meeting customization policy; TASK-0780):
/// what Teams' pre-join and lobby draw for a meeting whose organizer has one.
#[derive(Debug, Clone, PartialEq)]
pub struct MeetingTheme {
    pub name: String,
    /// `#RRGGBB`.
    pub accent: String,
    /// Media store (AMS) addresses, empty when the theme has none.
    pub logo_light: String,
    pub logo_dark: String,
    pub background_light: String,
    pub background_dark: String,
}

/// The theme a meeting's `meetingDetails.brandingInfo` gives (Teams 26304
/// and 26334, read live on 2026-12-17: `defaultTheme` names one of
/// `meetingBrandingThemes` by its `identity`, each with `brandAccentColor`,
/// `logoImageLightUri`/`DarkUri` and `backgroundImageLightUri`/`DarkUri`
/// as `…/v1/objects/{id}/views/imgpsh_fullsize`). None without a default
/// theme, when it's turned off, or when its colour isn't `#RRGGBB`.
pub fn meeting_theme(branding: &serde_json::Value) -> Option<MeetingTheme> {
    let id = branding.get("defaultTheme")?.as_str()?;
    let t = branding
        .get("meetingBrandingThemes")?
        .as_array()?
        .iter()
        .find(|t| t.get("identity").and_then(|v| v.as_str()) == Some(id))?;
    if t.get("enabled").and_then(|v| v.as_bool()) == Some(false) {
        return None;
    }
    let s = |k: &str| {
        t.get(k)
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string()
    };
    let accent = s("brandAccentColor");
    let hex = accent.len() == 7
        && accent.starts_with('#')
        && accent[1..].chars().all(|c| c.is_ascii_hexdigit());
    // (Only the media store's pictures: Teams loads them with the Skype
    // token; anything else is left out.)
    let ams = |k: &str| {
        let u = s(k);
        if u.starts_with("https://") && ams_object_id(&u).is_some() {
            u
        } else {
            String::new()
        }
    };
    hex.then(|| MeetingTheme {
        name: s("displayName"),
        accent: accent.to_ascii_uppercase(),
        logo_light: ams("logoImageLightUri"),
        logo_dark: ams("logoImageDarkUri"),
        background_light: ams("backgroundImageLightUri"),
        background_dark: ams("backgroundImageDarkUri"),
    })
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    fn branding(default: serde_json::Value, enabled: bool, accent: &str) -> serde_json::Value {
        let img = |id: &str| {
            format!(
                "https://us-prod.asyncgw.teams.microsoft.com/v1/objects/0-eus-d1-{id}/views/imgpsh_fullsize"
            )
        };
        serde_json::json!({
            "defaultTheme": default,
            "enableLobbyBackgroundBranding": false,
            "meetingBrandingThemes": [
                {"identity": "other", "displayName": "Other", "enabled": true, "brandAccentColor": "#000000"},
                {"identity": "5b273e07", "displayName": "OST TEST theme", "enabled": enabled, "brandAccentColor": accent,
                 "logoImageLightUri": img("ll"), "logoImageDarkUri": img("ld"),
                 "backgroundImageLightUri": img("bl"), "backgroundImageDarkUri": "https://example.com/not-the-media-store.png"}
            ]
        })
    }

    #[test]
    fn the_default_theme_is_the_meetings_theme() {
        let t = meeting_theme(&branding(serde_json::json!("5b273e07"), true, "#167878")).unwrap();
        assert_eq!(t.name, "OST TEST theme");
        assert_eq!(t.accent, "#167878");
        assert!(t.logo_light.ends_with("0-eus-d1-ll/views/imgpsh_fullsize"));
        assert!(t.logo_dark.contains("0-eus-d1-ld"));
        assert!(t.background_light.contains("0-eus-d1-bl"));
        // (Not the media store's: left out.)
        assert_eq!(t.background_dark, "");
        // Lower-case colours come out upper-case.
        assert_eq!(
            meeting_theme(&branding(serde_json::json!("5b273e07"), true, "#1a2b3c"))
                .unwrap()
                .accent,
            "#1A2B3C"
        );
    }

    #[test]
    fn the_branding_info_is_found_wherever_the_meeting_details_are() {
        let b = branding(serde_json::json!("5b273e07"), true, "#167878");
        for wrap in ["meetingDetails", "conversationResponse", "conversation"] {
            let d = if wrap == "meetingDetails" {
                serde_json::json!({"meetingDetails": {"brandingInfo": b.clone()}})
            } else {
                serde_json::json!({wrap: {"meetingDetails": {"brandingInfo": b.clone()}}})
            };
            let found = branding_info(&d).and_then(meeting_theme).unwrap();
            assert_eq!(found.accent, "#167878", "{wrap}");
        }
        assert_eq!(
            branding_info(&serde_json::json!({"brandingInfo": {}})),
            None
        );
    }

    #[test]
    fn no_theme_without_a_default_turned_on_with_a_colour() {
        assert_eq!(
            meeting_theme(&branding(serde_json::Value::Null, true, "#167878")),
            None
        );
        assert_eq!(
            meeting_theme(&branding(serde_json::json!("missing"), true, "#167878")),
            None
        );
        assert_eq!(
            meeting_theme(&branding(serde_json::json!("5b273e07"), false, "#167878")),
            None
        );
        assert_eq!(
            meeting_theme(&branding(serde_json::json!("5b273e07"), true, "teal")),
            None
        );
        assert_eq!(
            meeting_theme(
                &serde_json::json!({"defaultTheme": null, "meetingBrandingThemes": null})
            ),
            None
        );
        assert_eq!(meeting_theme(&serde_json::Value::Null), None);
    }

    #[test]
    fn the_branding_policy_gives_the_backgrounds_in_their_order() {
        let p = serde_json::json!({"teamsMeetingBrandingPolicy": {"value": {
        "enableMeetingBackgroundImages": true,
        "meetingBackgroundImages": [
            {"id": "a", "name": "Lobby", "imageUri": "https://us-api.asm.skype.com/v1/objects/0-wus-d1-aaa/views/imgo", "order": 2},
            {"id": "b", "name": "Brand", "imageUri": "https://us-api.asm.skype.com/v1/objects/0-wus-d2-bbb", "isRequired": true},
            {"id": "c", "name": "Bad", "imageUri": "https://example.com/picture.png", "order": 1}
        ]}}});
        let list = from_policy(&p, "https://eu-api.asm.skype.com/");
        assert_eq!(
            list.iter().map(|b| b.name.as_str()).collect::<Vec<_>>(),
            ["Brand", "Lobby"]
        );
        assert_eq!(list[0].id, "0-wus-d2-bbb");
        assert!(list[0].required && !list[1].required);
        assert_eq!(
            list[1].src,
            "https://eu-api.asm.skype.com/v1/objects/0-wus-d1-aaa/views/imgpsh_fullsize"
        );
        assert_eq!(
            list[1].thumb,
            "https://eu-api.asm.skype.com/v1/objects/0-wus-d1-aaa/views/imgo"
        );
        // Turned off, or no policy: none.
        let off = serde_json::json!({"teamsMeetingBrandingPolicy": {"value": {"enableMeetingBackgroundImages": false, "meetingBackgroundImages": [{"imageUri": "https://x/v1/objects/0-a"}]}}});
        assert!(from_policy(&off, "https://x").is_empty());
        assert!(from_policy(&serde_json::json!({}), "https://x").is_empty());
    }

    #[test]
    fn the_licence_matters_only_with_teams_licence_check() {
        let none = serde_json::json!({});
        assert!(licensed(false, false, &none));
        assert!(!licensed(true, false, &none));
        assert!(licensed(true, true, &none));
        assert!(licensed(
            true,
            false,
            &serde_json::json!({"isTPCustomization": true})
        ));
        assert!(licensed(
            true,
            false,
            &serde_json::json!({"isAdvComms": true})
        ));
        assert_eq!(
            ams_object_id("https://h/V1/Objects/0-abc_d/views/imgo").as_deref(),
            Some("0-abc_d")
        );
        assert_eq!(ams_object_id("https://h/other"), None);
    }
}
