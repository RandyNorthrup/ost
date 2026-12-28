// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The connected call ([`MediaCall`]), answered or placed: which one it is
//! and what differs between the two, decided apart from the live media
//! (TASK-0943.11). MediaCall applies these; the rest of it only passes a
//! question on to the call it holds.

use super::*;

/// The call the window shows, of the slot's two: the answered one, else
/// the placed one.
pub(super) fn shown<'a>(
    answered: Option<&'a mut ActiveCall>,
    placed: Option<&'a mut OutgoingCall>,
) -> Option<MediaCall<'a>> {
    match (answered, placed) {
        (Some(c), _) => Some(MediaCall::Answered(c)),
        (None, Some(c)) => Some(MediaCall::Placed(c)),
        _ => None,
    }
}

/// The re-offer of `change`: an answered call's takes the auth loaded
/// before the slot was locked ([`answered_call_auth`]) and fails without
/// it; a placed call signs its own.
pub(super) fn reoffer_op(
    call: &mut MediaCall<'_>,
    auth: &Option<anyhow::Result<CallAuth>>,
    change: Reoffer,
) -> MediaOp<()> {
    match call {
        MediaCall::Answered(c) => MediaOp::Answered(match loaded_auth(auth) {
            Ok(auth) => c.offer_media_op(auth, change),
            Err(e) => Op::fail(e),
        }),
        MediaCall::Placed(c) => MediaOp::Placed(c.offer_media_op(change)),
    }
}

/// Whether a re-offer goes out, so its answer is waited for
/// ([`watch_reoffer`]): not one whose preparation failed.
pub(super) fn awaits_answer(op: &MediaOp<()>) -> bool {
    !op.is_failed()
}

/// The acknowledgement of the other side's answer to our re-offer, with
/// the auth as [`reoffer_op`]'s: an answered call's fails without it.
pub(super) fn acknowledge(
    call: &MediaCall<'_>,
    auth: &Option<anyhow::Result<CallAuth>>,
    link: &str,
) -> Request<()> {
    match call {
        MediaCall::Answered(c) => match loaded_auth(auth) {
            Ok(auth) => c.acknowledge_answer_request(auth, link),
            Err(e) => teams_cli::calling::call_request::failed(e),
        },
        MediaCall::Placed(c) => c.acknowledge_answer_request(link),
    }
}

/// Whether the camera may be switched: on, only as the meeting policy
/// (`policy`) allows; off, always, without asking it.
pub(super) fn camera_allowed(
    on: bool,
    policy: impl FnOnce() -> anyhow::Result<()>,
) -> anyhow::Result<()> {
    if on {
        policy()?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "media_call_logic_tests.rs"]
mod tests;
