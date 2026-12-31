// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The two calls of a consult when one of them goes. The first call ends
//! while the second still rings: as in Teams only their link ends, and the
//! second goes on in the window as any call you placed ([`rings_on`]). The
//! one that goes leaves the other its echo canceller and send estimate
//! ([`take_consult`], [`shown_call_goes`]).

use super::*;
use teams_cli::calling::consult::{Consult, Person};

/// A consult whose call is on its way ([`goes_out`]).
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Out {
    tag: String,
    /// The window it was asked in ([`call_generation`]).
    generation: u64,
}

/// The consult `tag` goes out, asked in the window `generation`, if it's
/// still wanted and its first call (`first`) still the one shown. Else
/// nobody is rung.
pub(super) fn goes_out(slot: &mut CallSlot, tag: &str, first: &str, generation: u64) -> bool {
    let shown = MediaCall::of(slot).is_some_and(|c| is_expected(&c, Some(first)));
    let goes = shown && placing(slot, tag);
    if goes {
        slot.consult_out = Some(Out {
            tag: tag.to_string(),
            generation,
        });
    }
    goes
}

/// Whether the consult `tag` is still being placed.
pub(super) fn placing(slot: &CallSlot, tag: &str) -> bool {
    slot.consult_tag.as_deref() == Some(tag)
        && matches!(slot.consult_state, Consult::Placing { .. })
}

/// The first call was ended by the other side (it is out of the slot): a
/// consult still ringing goes on by itself, its cancel kept as a placed
/// call's from here on, for Leave and the exit. Whom it rings, and the
/// window it goes on in. None: none rings, or the window has ended or is
/// another call's by now; then it's withdrawn.
pub(super) fn rings_on(slot: &mut CallSlot) -> Option<(Person, u64)> {
    let Out { tag, generation } = slot.consult_out.take()?;
    if !placing(slot, &tag) {
        return None;
    }
    let target = slot.consult_state.target().cloned()?;
    slot.consult_state = Consult::default();
    slot.consult_tag = None;
    let cancel = slot.cancel_consult.take()?;
    if cancel_placing().is_some() || !still_its_window(generation) {
        let _ = cancel.send(());
        return None;
    }
    let id = set_cancel_placing(cancel);
    slot.consult_alone = Some((tag, id));
    // (Leave ends the window first and then takes the cancel: pressed just
    // now, it came too early for this one.)
    if !still_its_window(generation) {
        let kept = cancel_placing().take_if(|(placing, _)| *placing == id);
        if let Some((_, cancel)) = kept {
            let _ = cancel.send(());
        }
        return None;
    }
    Some((target, generation))
}

/// Whether the window [`rings_on`] gave is there still: asked on the Qt
/// thread as it is to show the consult, which Leave may have ended since.
pub(super) fn still_its_window(window: u64) -> bool {
    call_generation() == window
}

/// The number the cancel of the consult `tag` is kept under since it went
/// on by itself ([`rings_on`]), if it did.
pub(super) fn went_on(slot: &mut CallSlot, tag: &str) -> Option<u64> {
    let (_, id) = slot.consult_alone.take_if(|(alone, _)| alone == tag)?;
    Some(id)
}

/// Whether the start kept under `id` is still the one Leave ends.
pub(super) fn still_rings(id: u64) -> bool {
    cancel_placing()
        .as_ref()
        .is_some_and(|(placing, _)| *placing == id)
}

/// It was answered, and is about to be stored: the consent kept while it
/// rang is taken before a live update can reach it, and its mic is shut if
/// our agreement is needed, however the window is. The mute it starts with.
pub(super) fn starts_muted(
    slot: &mut CallSlot,
    call: &mut OutgoingCall,
    mute: &std::sync::Arc<std::sync::atomic::AtomicBool>,
) -> bool {
    adopt_early_consent_placed(slot, call);
    settle_start_gated(
        mute,
        call.recording_consent_required(),
        call.mute_flag().as_ref(),
        |m| call.set_muted(m),
    )
}

/// It was answered: the call in the window, muted as the window is, with
/// what it can do. (`stands`: nobody left it by then.)
pub(super) fn answered_alone(
    qt: &cxx_qt::CxxQtThread<calling::qobject::CallBackend>,
    slot: &mut CallSlot,
    mut call: OutgoingCall,
    mute: &std::sync::Arc<std::sync::atomic::AtomicBool>,
    stands: call_starting::Stands,
) {
    tracing::info!("the consult that went on by itself is answered");
    let muted = starts_muted(slot, &mut call, mute);
    show_started_mute(qt, muted);
    window_shows_audio(call.audio_on());
    let has = calling::TransferredHas::of(&call);
    let id = call.call_id().to_string();
    let e2ee = call.is_e2ee();
    let e2ee_numbers = call.e2ee_numbers().join(" ");
    slot.outgoing = Some(call);
    let _ = qt.queue(move |mut this| {
        // Left since: its window has ended.
        if !stands.still() {
            return;
        }
        calling::set_call_e2ee(e2ee);
        calling::set_call_e2ee_numbers(QString::from(e2ee_numbers.as_str()));
        this.as_mut().show_transferred_alone(has);
        // Muted while it rang: the other side is told.
        this.as_mut().unmute_as_shown(id, true);
    });
    tell_stored_consent(qt, slot);
}

/// The consult's call, over while its first call (or another) goes on:
/// taken out, to be hung up.
pub(super) fn take_consult(slot: &mut CallSlot) -> Option<OutgoingCall> {
    let call = slot.consult.take()?;
    if call_starting::goes_on_beside(slot) {
        call.supersede_media();
    }
    Some(call)
}

/// The consult is over with its first call (transferred to it, or parked):
/// one still ringing is withdrawn, one that is on returned to be hung up.
pub(super) fn withdraw(slot: &mut CallSlot) -> Option<OutgoingCall> {
    slot.consult_state = Consult::default();
    slot.consult_tag = None;
    if let Some(cancel) = slot.cancel_consult.take() {
        let _ = cancel.send(());
    }
    take_consult(slot)
}

/// The call shown is about to go, ended by the other side, while its
/// consult or a call on hold goes on.
pub(super) fn shown_call_goes(slot: &CallSlot) {
    if slot.consult.is_none() && slot.waiting_held.is_none() {
        return;
    }
    if let Some(call) = &slot.active {
        call.supersede_media();
    }
    if let Some(call) = &slot.outgoing {
        call.supersede_media();
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
#[path = "call_consult_logic_tests.rs"]
mod tests;
