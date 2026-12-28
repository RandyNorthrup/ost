// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The Files domain's decisions, apart from its Qt glue (backend_files.rs),
//! so they're unit-tested.

use std::path::PathBuf;

use serde_json::Value;
use teams_cli::api::share_members::Roster;

/// A drive action's kind: the last part of its op (`"<tag>:<kind>"`, the
/// tag naming the page that asked).
pub(crate) fn op_kind(op: &str) -> &str {
    op.rsplit(':').next().unwrap_or_default()
}

/// A zip download's file name: the one asked for, else the first item's
/// name with `.zip`.
pub(crate) fn zip_name(args: &Value, first_item: &str) -> String {
    args["name"]
        .as_str()
        .filter(|n| !n.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| format!("{first_item}.zip"))
}

/// Where a Save as answer saves: (its folder, the file); None when the
/// path has no folder.
pub(crate) fn save_target(path: &str) -> Option<(PathBuf, PathBuf)> {
    let target = PathBuf::from(path);
    let dir = target.parent()?.to_path_buf();
    Some((dir, target))
}

/// The bytes an upload of `path` sends: a file's size, or every file's in
/// a folder. A path picked or dropped is followed as the upload follows it;
/// inside a folder, symbolic links are skipped as a folder upload skips
/// them (32 folders deep at most).
pub(crate) fn upload_bytes(path: &std::path::Path) -> u64 {
    fn walk(p: &std::path::Path, depth: usize) -> u64 {
        let meta = if depth == 0 {
            std::fs::metadata(p)
        } else {
            std::fs::symlink_metadata(p)
        };
        let Ok(meta) = meta else {
            return 0;
        };
        if meta.is_file() {
            return meta.len();
        }
        if !meta.is_dir() || depth >= 32 {
            return 0;
        }
        std::fs::read_dir(p)
            .map(|rd| {
                rd.filter_map(|e| e.ok())
                    .map(|e| walk(&e.path(), depth + 1))
                    .sum()
            })
            .unwrap_or(0)
    }
    walk(path, 0)
}

/// Whether Share this file's picks can't be shared to together: Teams'
/// share dialog (chat-app, the quick share's submit) sends to one
/// conversation, and a chat or channel is a pick of its own there (more
/// people go together, to their group chat). The dialog lets nothing else
/// be picked with a chat; this keeps a chat with more from going only to
/// the chat while the rest get nothing.
pub(crate) fn share_targets_refused(targets: &[Value]) -> bool {
    targets.len() > 1 && targets.iter().any(|t| t["kind"] == "chat")
}

/// Whose roster the people a file is shared to are on (Share this file with
/// a chat or channel picked, TASK-1082): a chat's own; a team's for the
/// team or a standard channel; a private or shared channel's own. None for
/// a channel that isn't among your teams (`teams`, the teams list): whose
/// roster it has isn't known, so nothing is asked.
pub(crate) fn share_roster(teams: &Value, target: &Value) -> Option<Roster> {
    let id = target["id"].as_str().filter(|i| !i.is_empty())?;
    if target["kind"] != "chat" {
        return None;
    }
    match target["thread_type"].as_str().unwrap_or_default() {
        "team" => Some(Roster::Team(id.to_string())),
        "channel" => teams.as_array().into_iter().flatten().find_map(|t| {
            let channel = t["channels"]
                .as_array()?
                .iter()
                .find(|c| c["id"].as_str() == Some(id))?;
            let own = channel["channel_type"].as_u64().unwrap_or(0) != 0;
            let thread = if own { id } else { t["thread_id"].as_str()? };
            (!thread.is_empty()).then(|| Roster::Team(thread.to_string()))
        }),
        _ => Some(Roster::Chat(id.to_string())),
    }
}

/// A file request that failed, in the log: what the person is told, but a
/// refusal by SharePoint only as its status and error code. (Its words can
/// name the file, its site and people.)
pub(crate) fn log_failure(what: &str, e: &anyhow::Error) {
    tracing::warn!("{what}: {}", teams_cli::api::client::log_error(e, 200));
}

/// Why Share this file's picks aren't shared to, in the dialog's own words
/// (ShareFileDialog.qml's leftOutLine); None when they can be
/// ([`share_targets_refused`]).
pub(crate) fn share_targets_refusal(targets: &[Value]) -> Option<String> {
    share_targets_refused(targets)
        .then(|| super::tr("A chat or channel can only be shared to by itself"))
}

/// Where a Word, PowerPoint or Excel file opens when this device has no
/// choice of its own ("fileOpenIn" unset), as Teams 26334's settings app
/// decides it (GetUserFileOpenSettings; TASK-0683): the synced
/// filesSettings.fileOpenPreference when it is "teamsV2" (Teams) or "web"
/// (Browser) and that choice isn't turned off; anything else, "Unknown" or
/// missing among them, is the default. The default is Browser while Teams'
/// file open experiment and its web default are on, as they are for work and
/// school accounts unless ECS says otherwise; else Teams. `flag` is ECS'
/// `files` setting of that name, None where ECS doesn't set it.
pub(crate) fn file_open_default(
    synced: Option<&str>,
    flag: impl Fn(&str) -> Option<bool>,
) -> &'static str {
    let on = |key: &str, default: bool| flag(key).unwrap_or(default);
    let no_teams = on("disableTeamsFileOpenPreference", false);
    let no_web = on("disableWebFileOpenPreference", false);
    let experiment = if on("showPreferenceDialog", false) {
        on("enableFileOpenExperimentInBIM", true)
    } else {
        on("enableFileOpenExperimentInMultiWindow", true)
    };
    let web = on("enableWebAsDefaultFileOpenPreferenceInMultiWindow", true);
    match synced {
        Some("teamsV2" | "Teams") if !no_teams => "teams",
        Some("web") if !no_web => "web",
        _ if (no_teams && !no_web) || (experiment && web) => "web",
        _ => "teams",
    }
}

/// The synced file open preference in the account's settings JSON.
pub(crate) fn synced_file_open(settings_json: &str) -> Option<String> {
    let v: Value = serde_json::from_str(settings_json).ok()?;
    v.pointer("/props/userPersonalSettings/filesSettings/fileOpenPreference")?
        .as_str()
        .map(str::to_string)
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;
    use serde_json::json;

    /// Teams' rule with the settings nobody has changed (config-prod,
    /// Teams 26334).
    #[test]
    fn an_unknown_file_open_preference_is_the_browser() {
        let choice = |synced| file_open_default(synced, |_| None);
        assert_eq!(choice(None), "web");
        assert_eq!(choice(Some("Unknown")), "web");
        // (Teams knows no other synced words: "desktop" is Unknown to it.)
        assert_eq!(choice(Some("desktop")), "web");
        assert_eq!(choice(Some("web")), "web");
        assert_eq!(choice(Some("teamsV2")), "teams");
        assert_eq!(choice(Some("Teams")), "teams");
    }

    /// ECS changes the default, and takes a choice away.
    #[test]
    fn ecs_changes_where_files_open_by_default() {
        let with = |synced, set: &[(&str, bool)]| {
            file_open_default(synced, |k| {
                set.iter().find(|(name, _)| *name == k).map(|(_, v)| *v)
            })
        };
        let web_default = "enableWebAsDefaultFileOpenPreferenceInMultiWindow";
        let experiment = "enableFileOpenExperimentInMultiWindow";
        assert_eq!(with(None, &[(web_default, false)]), "teams");
        assert_eq!(with(None, &[(experiment, false)]), "teams");
        // With Teams' preference dialog the experiment has another switch.
        let dialog = ("showPreferenceDialog", true);
        let in_dialog = "enableFileOpenExperimentInBIM";
        assert_eq!(with(None, &[dialog, (experiment, false)]), "web");
        assert_eq!(with(None, &[dialog, (in_dialog, false)]), "teams");
        // Teams turned off: its synced choice, and the default, are Browser.
        let no_teams = ("disableTeamsFileOpenPreference", true);
        assert_eq!(
            with(Some("teamsV2"), &[no_teams, (experiment, false)]),
            "web"
        );
        // Browser turned off: its synced choice is the default.
        let no_web = ("disableWebFileOpenPreference", true);
        assert_eq!(with(Some("web"), &[no_web, (web_default, false)]), "teams");
        assert_eq!(
            with(None, &[no_teams, no_web, (web_default, false)]),
            "teams"
        );
    }

    #[test]
    fn the_synced_file_open_preference_is_read_from_the_settings() {
        let j = r#"{"props":{"userPersonalSettings":{"filesSettings":{"fileOpenPreference":"teamsV2"}}}}"#;
        assert_eq!(synced_file_open(j).as_deref(), Some("teamsV2"));
        assert_eq!(synced_file_open("{}"), None);
        assert_eq!(synced_file_open(""), None);
    }

    /// SharePoint's answer names the file and a person: neither gets into the
    /// log, at any level; its status and error code do. Another failure is
    /// logged as before.
    #[test]
    fn a_failed_share_is_logged_without_sharepoints_words() {
        let answer = json!({ "error": { "code": "accessDenied",
            "message": "Avery Example may not share Quarter plan.docx" } });
        let refused: anyhow::Error = teams_cli::api::sharing::Refusal::new(
            reqwest::StatusCode::FORBIDDEN,
            &answer.to_string(),
        )
        .into();
        let refused = refused.context("Giving access");
        let (log, guard) = teams_cli::test_support::log_lines();
        log_failure("share sfd1:grant", &refused);
        crate::backend::short_error(&refused);
        for what in ["drive copy", "OneDrive filter values"] {
            log_failure(what, &refused);
        }
        log_failure(
            "share sfd1:grant",
            &anyhow::anyhow!("Not everyone got access"),
        );
        drop(guard);
        let text = log.text();
        assert!(!text.contains("Avery"), "{text}");
        assert!(!text.contains("Quarter"), "{text}");
        assert!(
            text.contains("share sfd1:grant: SharePoint 403 Forbidden: accessDenied"),
            "{text}"
        );
        for what in ["drive copy", "OneDrive filter values"] {
            let line = format!("{what}: SharePoint 403 Forbidden: accessDenied");
            assert!(text.contains(&line), "{text}");
        }
        assert!(
            text.contains("share sfd1:grant: Not everyone got access"),
            "{text}"
        );
    }

    #[test]
    fn op_kind_is_the_last_part() {
        assert_eq!(op_kind("onedrive-1:zip"), "zip");
        assert_eq!(op_kind("a:b:rename_check"), "rename_check");
        assert_eq!(op_kind("delete"), "delete");
        assert_eq!(op_kind(""), "");
        assert_eq!(op_kind("tag:"), "");
    }

    #[test]
    fn zip_named_as_asked_or_after_the_first_item() {
        assert_eq!(zip_name(&json!({ "name": "All.zip" }), "Report"), "All.zip");
        assert_eq!(zip_name(&json!({ "name": "" }), "Report"), "Report.zip");
        assert_eq!(zip_name(&json!({}), "Report"), "Report.zip");
        assert_eq!(zip_name(&json!({ "name": 5 }), "R"), "R.zip");
    }

    #[test]
    fn save_target_is_the_folder_and_the_file() {
        assert_eq!(
            save_target("/home/u/Downloads/a.txt"),
            Some((
                PathBuf::from("/home/u/Downloads"),
                PathBuf::from("/home/u/Downloads/a.txt")
            ))
        );
        assert_eq!(save_target("/"), None);
        assert_eq!(save_target(""), None);
    }

    #[test]
    fn upload_bytes_counts_files_in_folders() {
        let dir = std::env::temp_dir().join(format!("ost-upload-bytes-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("sub")).unwrap();
        std::fs::write(dir.join("a.txt"), b"12345").unwrap();
        std::fs::write(dir.join("sub").join("b.txt"), b"123").unwrap();
        assert_eq!(super::upload_bytes(&dir.join("a.txt")), 5);
        assert_eq!(super::upload_bytes(&dir), 8);
        assert_eq!(super::upload_bytes(&dir.join("missing")), 0);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_chat_is_shared_to_by_itself() {
        let chat = json!({ "kind": "chat", "id": "19:a@thread.v2" });
        let channel =
            json!({ "kind": "chat", "id": "19:b@thread.tacv2", "thread_type": "channel" });
        let ann = json!({ "kind": "person", "oid": "a" });
        let ben = json!({ "kind": "person", "oid": "b" });
        let phone = json!({ "kind": "phone", "mri": "4:+15550100" });
        let other = json!({ "kind": "chat", "id": "19:c@thread.v2" });
        assert!(!share_targets_refused(std::slice::from_ref(&chat)));
        assert!(!share_targets_refused(std::slice::from_ref(&channel)));
        assert!(
            !share_targets_refused(&[ann.clone(), ben.clone(), phone]),
            "people go together"
        );
        assert!(!share_targets_refused(&[]));
        assert_eq!(
            share_targets_refusal(&[ann.clone(), ben.clone()]),
            None,
            "nothing to say"
        );
        for picks in [
            vec![chat.clone(), other],
            vec![channel.clone(), chat.clone()],
            vec![chat.clone(), channel],
            vec![chat.clone(), ann.clone()],
            vec![ben, chat],
        ] {
            assert!(share_targets_refused(&picks), "{picks:?}");
            // With a word, before anything goes: the dialog's own.
            assert_eq!(
                share_targets_refusal(&picks).as_deref(),
                Some("A chat or channel can only be shared to by itself"),
                "{picks:?}"
            );
        }
    }

    #[test]
    fn a_shared_file_is_for_the_chats_the_teams_or_the_channels_own_people() {
        let teams = json!([{ "id": "g1", "thread_id": "19:team@thread.tacv2", "channels": [
            { "id": "19:general@thread.tacv2", "channel_type": 0 },
            { "id": "19:shared@thread.tacv2", "channel_type": 2 },
        ] }]);
        let pick = |id: &str, kind: &str| json!({ "kind": "chat", "id": id, "thread_type": kind });
        let team = |id: &str| Some(Roster::Team(id.to_string()));
        assert_eq!(
            share_roster(&teams, &pick("19:a@thread.v2", "Chat")),
            Some(Roster::Chat("19:a@thread.v2".into()))
        );
        assert_eq!(
            share_roster(&teams, &pick("19:general@thread.tacv2", "channel")),
            team("19:team@thread.tacv2")
        );
        assert_eq!(
            share_roster(&teams, &pick("19:shared@thread.tacv2", "channel")),
            team("19:shared@thread.tacv2")
        );
        assert_eq!(
            share_roster(&teams, &pick("19:team@thread.tacv2", "team")),
            team("19:team@thread.tacv2")
        );
        for none in [
            pick("19:elsewhere@thread.tacv2", "channel"),
            pick("", "Chat"),
            json!({ "kind": "person", "oid": "a", "id": "x" }),
        ] {
            assert_eq!(share_roster(&teams, &none), None, "{none}");
        }
    }

    /// The dialog and the backend refuse a mix in the same words, and the
    /// backend before it looks for a conversation to send to (TASK-1070).
    #[test]
    fn a_refused_mix_says_so_before_anything_is_sent() {
        let line = "\"A chat or channel can only be shared to by itself\"";
        let dialog = include_str!("../qml/ShareFileDialog.qml");
        assert!(dialog.contains(&format!("qsTr({line})")));
        let post = include_str!("backend_files.rs")
            .split("\"post\" => {")
            .nth(1)
            .unwrap_or_default();
        let at = |s: &str| post.find(s).unwrap_or_else(|| panic!("{s}"));
        assert!(at("files_logic::share_targets_refusal(&targets)") < at("picked_conversation("));
    }
}
