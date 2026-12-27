// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A breakout rooms action: which rooms it is for, what it makes of them
//! and what the window shows after, decided apart from the service calls
//! (TASK-0943.11). breakout_run_at reads the rooms, asks these, and sends
//! what they say.

use super::*;
use api::breakout_rooms as br;

/// What a CSV Teams can't import says, whatever is wrong with it.
pub(super) const CSV_REFUSED: &str = "We couldn't import this file. The file type, size, or content isn't supported. Please update the file and try again.";

/// A text argument (empty when it's missing or not text).
pub(super) fn text(v: &serde_json::Value) -> String {
    v.as_str().unwrap_or_default().to_string()
}

/// Everyone in the meeting, as the window counted them (0 when it didn't).
pub(super) fn total(args: &serde_json::Value) -> usize {
    args["total"].as_u64().unwrap_or(0) as usize
}

/// The room with this thread.
pub(super) fn find(rooms: &[br::Room], thread: &str) -> anyhow::Result<br::Room> {
    rooms
        .iter()
        .find(|r| r.coords.thread == thread)
        .cloned()
        .context("No such room")
}

/// The rooms to open or close: those `threads` names, or all of them when
/// it names none. An error when that leaves none.
pub(super) fn picked(
    rooms: &[br::Room],
    threads: &serde_json::Value,
) -> anyhow::Result<Vec<br::Coords>> {
    let wanted: Vec<String> = threads
        .as_array()
        .map(|a| a.iter().map(text).collect())
        .unwrap_or_default();
    let picked: Vec<br::Coords> = rooms
        .iter()
        .filter(|r| wanted.is_empty() || wanted.contains(&r.coords.thread))
        .map(|r| r.coords.clone())
        .collect();
    if picked.is_empty() {
        anyhow::bail!("No rooms");
    }
    Ok(picked)
}

/// The rooms to create, each with who is assigned to it; an error when
/// there are none.
pub(super) fn new_rooms(args: &serde_json::Value) -> anyhow::Result<Vec<br::NewRoom>> {
    let rooms: Vec<br::NewRoom> = args["rooms"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|r| br::NewRoom {
            name: text(&r["name"]),
            participants: r["participants"].as_array().cloned().unwrap_or_default(),
        })
        .collect();
    if rooms.is_empty() {
        anyhow::bail!("No rooms to create");
    }
    Ok(rooms)
}

/// The rooms Assign participants changes: each as it is now, with the
/// people given (none given: emptied) and the name, if one is given. One
/// that is no longer there fails them all.
pub(super) fn assigned(
    current: &[br::Room],
    args: &serde_json::Value,
) -> anyhow::Result<Vec<br::Room>> {
    let mut rooms = Vec::new();
    for r in args["rooms"].as_array().into_iter().flatten() {
        let mut room = find(current, &text(&r["thread"]))?;
        if let Some(n) = r["name"].as_str() {
            room.name = n.to_string();
        }
        room.participants = r["participants"].as_array().cloned().unwrap_or_default();
        rooms.push(room);
    }
    Ok(rooms)
}

/// The room to rename, with its new name and all else as it is.
pub(super) fn renamed(rooms: &[br::Room], args: &serde_json::Value) -> anyhow::Result<br::Room> {
    let mut room = find(rooms, &text(&args["thread"]))?;
    room.name = text(&args["name"]);
    Ok(room)
}

/// The CSV file to import (a file URL from the dialog, decoded here,
/// review M3a): refused by its name, before anything is read, when it
/// isn't a .csv.
pub(super) fn csv_file(args: &serde_json::Value) -> anyhow::Result<std::path::PathBuf> {
    let path = crate::link_gate::file_url_to_path(&text(&args["path"]));
    if path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        != Some("csv".into())
    {
        anyhow::bail!(CSV_REFUSED);
    }
    Ok(path)
}

/// The rooms a CSV makes, with the people in it matched by email to the
/// meeting's invitees, and its warnings: someone who isn't an invitee
/// (or whom the meeting doesn't name fully) is left out, with one
/// UNMATCHED_PARTICIPANTS for them all.
pub(super) fn imported(
    import: &br::CsvImport,
    invitees: &[serde_json::Value],
    tenant: &str,
) -> (Vec<br::NewRoom>, Vec<&'static str>) {
    let mut warnings = import.warnings.clone();
    let mut rooms = Vec::new();
    for (name, emails) in &import.rooms {
        let mut people = Vec::new();
        for email in emails {
            let found = invitees.iter().find(|i| {
                i["upn"]
                    .as_str()
                    .or(i["email"].as_str())
                    .is_some_and(|u| u.eq_ignore_ascii_case(email))
            });
            match found {
                Some(i) if i["mri"].is_string() && i["objectId"].is_string() => {
                    people.push(json!({
                        "upn": email, "mri": i["mri"], "objectId": i["objectId"], "role": "admin",
                        "tenantId": i.get("tenantId").cloned().unwrap_or(json!(tenant)),
                    }))
                }
                _ => {
                    if !warnings.contains(&"UNMATCHED_PARTICIPANTS") {
                        warnings.push("UNMATCHED_PARTICIPANTS");
                    }
                }
            }
        }
        rooms.push(br::NewRoom {
            name: name.clone(),
            participants: people,
        });
    }
    (rooms, warnings)
}

/// The version an import deletes the rooms already made with: ours, as
/// its own change (`version` goes with the rooms it then creates); none
/// before the meeting, as Teams' Breakout Rooms tab sends none.
pub(super) fn replaced_version(version: &str) -> String {
    if version.is_empty() {
        String::new()
    } else {
        br::new_version(version.split('_').next().unwrap_or_default())
    }
}

/// The rooms and settings as the window shows them
/// (call_breakout_rooms_json), with what an import warned of.
pub(super) fn state(
    rooms: &[br::Room],
    settings: &br::Settings,
    warnings: &[String],
) -> serde_json::Value {
    json!({
        "rooms": rooms.iter().map(|r| json!({
            "name": r.name,
            "thread": r.coords.thread,
            "join_url": r.join_url,
            "open": r.open,
            "participants": r.participants,
        })).collect::<Vec<_>>(),
        "settings": settings,
        "loaded": true,
        "warnings": warnings,
    })
}

#[cfg(test)]
#[path = "breakout_logic_tests.rs"]
mod tests;
