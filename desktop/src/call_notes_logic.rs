// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The call window's Notes belong to the call they were opened in. Finding
//! them asks several services and making them loads a page: seconds, in
//! which the window can turn to another call. Their link is shared with the
//! meeting they were made for ([`Pressed`]), shown or on hold, or with
//! nobody, and a scheduled meeting's claim is only used for its own notes.

use super::call_pressed::Pressed;
use super::*;
use std::sync::Mutex;
use teams_cli::api::meeting_notes::commit;
use teams_cli::calling::meeting_notes::refresh_collab_details;

/// Notes the pane was told to make.
pub(super) struct Making {
    /// What the pane names them by.
    id: String,
    /// The call they are for.
    pressed: Pressed,
    /// What was claimed for them, in a scheduled meeting.
    claim: Option<NotesClaim>,
}

/// Those being made: at most one a call.
static MAKING: Mutex<Vec<Making>> = Mutex::new(Vec::new());

/// The answer that has the pane make the notes of the call pressed. It gives
/// back the answer's `for` with the page made ([`made`]).
pub(super) fn make(pressed: &Pressed, title: &str, claim: Option<NotesClaim>) -> serde_json::Value {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let id = NEXT.fetch_add(1, Ordering::Relaxed).to_string();
    let mut answer = serde_json::json!({ "create": true, "title": title, "for": id });
    if claim.is_some() {
        answer["via"] = "collab".into();
    }
    let mut making = MAKING.lock().unwrap_or_else(|e| e.into_inner());
    making.retain(|m| m.pressed.queue() != pressed.queue());
    let pressed = pressed.clone();
    making.push(Making { id, pressed, claim });
    answer
}

/// The notes a page was made for; None when it was told of already, or its
/// call has asked again since.
pub(super) fn made(id: &str) -> Option<Making> {
    let mut making = MAKING.lock().unwrap_or_else(|e| e.into_inner());
    let at = making.iter().position(|m| m.id == id)?;
    Some(making.swap_remove(at))
}

impl Making {
    /// Whether anybody is there to share them with: a scheduled meeting has
    /// its notes also without us in it.
    pub(super) async fn is_wanted(&self) -> bool {
        self.claim.is_some() || self.pressed.read(|_| ()).await.is_some()
    }

    /// Share the notes made, at `uri`, with everyone in their meeting.
    pub(super) async fn share(self, uri: &str) -> anyhow::Result<()> {
        // A scheduled meeting's: commit them to the collab object (Teams'
        // commitresource).
        if let Some((m, caller, secret, region)) = self.claim {
            commit(&region, &m, &caller, &secret, uri).await?;
            tracing::info!("meeting notes: committed to the collab object");
            // As Teams: the call refreshes its collab details, so every
            // participant's meeting details carry the notes.
            let refreshed = self
                .pressed
                .op(|call| call.update_meeting_settings_op(refresh_collab_details()))
                .await;
            match refreshed {
                Some(Ok(())) => tracing::info!("meeting notes: collab details refresh sent"),
                Some(Err(e)) => {
                    tracing::warn!("meeting notes: collab details refresh: {}", short_error(&e))
                }
                None => {}
            }
            return Ok(());
        }
        self.pressed
            .request(|call| {
                // As Teams' compose container: no secret (OST_NOTES_SECRET=1
                // adds the call's id, as its leader-ack helper does).
                let secret = (std::env::var("OST_NOTES_SECRET").as_deref() == Ok("1"))
                    .then(|| call.call_id().to_string());
                call.publish_meeting_states_request(
                    call.notes().share(uri, secret.as_deref()),
                    "Meeting notes link",
                )
            })
            .await
            .context("Not in a call")?
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
#[path = "call_notes_logic_tests.rs"]
mod tests;
