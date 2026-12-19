// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Schedule a Teams meeting as a personal (Teams free) account does it from
//! its New meeting form (test aid; cancel it again from the calendar):
//! `OST_PROFILE=<personal profile> cargo run --example personal_schedule --
//! '<subject>' <start, local with offset: 2026-12-01T10:00:00-08:00> <end>
//! [attendee ...]`. An attendee is an e-mail address, or `mri:<8:live:…>`
//! for a Teams contact. Prints the middle tier's answer (objectId, links).
//! Cleanup: `personal_schedule --cancel <objectId>` cancels such a meeting
//! (as its event page's Cancel meeting does).
use anyhow::Context;
use teams_cli::api::calendar::{FormAttendee, Me, MeetingForm, organizer, schedule};
use teams_cli::api::client::TeamsClient;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("--cancel") {
        let id = args
            .get(1)
            .context("usage: personal_schedule --cancel <objectId>")?;
        let client = TeamsClient::new().await?;
        teams_cli::api::calendar::delete_event(&client, id).await?;
        println!("cancelled");
        return Ok(());
    }
    anyhow::ensure!(
        args.len() >= 3,
        "usage: personal_schedule <subject> <start> <end> [attendee ...]"
    );
    let client = TeamsClient::new().await?;
    anyhow::ensure!(client.is_personal(), "not a personal account");
    let attendees = args[3..]
        .iter()
        .map(|a| match a.strip_prefix("mri:") {
            Some(mri) => FormAttendee {
                mri: mri.to_string(),
                kind: "Required".into(),
                ..Default::default()
            },
            None => FormAttendee {
                address: a.clone(),
                name: a.clone(),
                kind: "Required".into(),
                ..Default::default()
            },
        })
        .collect();
    let form = MeetingForm {
        subject: args[0].clone(),
        start: args[1].clone(),
        end: args[2].clone(),
        attendees,
        online: true,
        show_as: "Busy".into(),
        ..Default::default()
    };
    let me = organizer(
        &client,
        &Me {
            name: client.display_name().unwrap_or_default(),
            mail: client.user_principal_name().unwrap_or_default(),
            mri: client.self_mri().unwrap_or_default(),
        },
    )
    .await;
    let v = schedule(&client, &form, &me).await?;
    println!("{}", serde_json::to_string_pretty(&v)?);
    Ok(())
}
