// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! What the drafts another device roamed mean for a chat's draft here
//! ([`roam_step`], the decision of ChatBackend's apply_roamed), and when a
//! change of its quote roams this device's ([`roaming_its_quote`]). Teams' rules
//! for the text; a draft's quote is part of it since TASK-1058.

use super::{
    Draft, HashMap, RemoteDraft, RoamSlot, RoamState, api,
    chat::post_fields_only,
    draft_boxes::{draft_chat, roams_key},
    draft_teams_form, quoted_id, same_draft_html,
};
use api::drafts::Roamed;

/// The roaming places at a start: the ids kept with the drafts (`all`), and
/// those of drafts sent or cleared here in an earlier run whose delete
/// wasn't answered (`kept`), which no list brings back (TASK-1381). One of
/// those that a draft has now isn't to be deleted: these are given back.
pub(super) fn places_at_start(
    all: &HashMap<String, Draft>,
    kept: Vec<crate::draft_deletes::Kept>,
    slots: &mut HashMap<String, RoamSlot>,
) -> Vec<String> {
    for (key, d) in all {
        let Some(r) = d.roam.as_ref().filter(|r| !r.id.is_empty()) else {
            continue;
        };
        // (A chat's place there is its one: of its two boxes' drafts, the
        // one Teams has, TASK-1112.)
        if roams_key(all, key) != *key {
            continue;
        }
        let slot = slots.entry(draft_chat(key).to_string()).or_default();
        if slot.id.is_none() {
            slot.id = Some(r.id.clone());
            // (Changed here since, it is another text there.)
            if d.time <= r.synced {
                slot.text = api::drafts::text_mark(&draft_teams_form(d).0);
            }
        }
    }
    let mut again = Vec::new();
    for k in kept {
        let slot = slots.entry(k.chat).or_default();
        if slot.id.as_deref() == Some(k.id.as_str()) {
            again.push(k.id);
        } else {
            slot.gone.insert(k.id);
        }
    }
    again
}

/// What the drafts just read (`list`) say about those still to be deleted
/// (`kept`), left by an earlier run or by a delete of this one that failed
/// (TASK-1381): the ones to delete now, each until [`RoamSlot::deleted`].
/// One deleted there already is done; one that another device wrote in since
/// is that device's, and arrives. One whose own save waits for its answer is
/// left to it, and one that the list doesn't show, whose chat has a text
/// again or whose delete is on its way already, to a later list.
pub(super) fn deletes_by_list(
    kept: Vec<crate::draft_deletes::Kept>,
    list: &[Roamed],
    slots: &mut HashMap<String, RoamSlot>,
) -> Vec<crate::draft_deletes::Kept> {
    use crate::draft_deletes::{ByList, by_list, forget};
    let mut deletes = Vec::new();
    for k in kept {
        let slot = slots.entry(k.chat.clone()).or_default();
        if slot.pending && slot.id.as_deref() == Some(k.id.as_str()) {
            continue;
        }
        match by_list(&k, list) {
            ByList::Wait => {}
            ByList::Gone => forget(&k.id),
            ByList::Theirs => {
                tracing::info!("DRAFT {} was written on elsewhere: not deleted", k.id);
                slot.discard(&k.id, true);
                forget(&k.id);
            }
            ByList::Delete => {
                if slot.lets_go(&k.id) && slot.deleting.insert(k.id.clone()) {
                    deletes.push(k);
                }
            }
        }
    }
    deletes
}

/// Whether the draft `k`, which a list said to delete, still is to be, asked
/// last before its delete: not once its chat has a text again (`slots`), nor
/// when it is `kept` no more (a later list had another device's text in it).
pub(super) fn still_to_delete(
    k: &crate::draft_deletes::Kept,
    kept: &[crate::draft_deletes::Kept],
    slots: &HashMap<String, RoamSlot>,
) -> bool {
    kept.iter().any(|q| q.id == k.id) && slots.get(&k.chat).is_none_or(|s| s.lets_go(&k.id))
}

/// The drafts in a drafts list (`page`), newest first, a channel reply's by
/// "{channel};messageid={post}" (Teams' -4.{post} reply chain), as the
/// thread view keeps it. Without a chat's whose last save here still waits
/// for its answer (`slots`): the list may be from before it, and the next
/// one decides. And without those deleted from here: a message just sent
/// came back as its chat's draft, to be sent once more, from a list read
/// before its draft was gone.
pub(super) fn drafts_read(
    page: &serde_json::Value,
    slots: &HashMap<String, RoamSlot>,
) -> Vec<Roamed> {
    let mut roamed = api::drafts::roamed_from(page);
    for r in roamed.iter_mut().filter(|r| !r.reply_to.is_empty()) {
        r.chat = format!("{};messageid={}", r.chat, r.reply_to);
    }
    roamed.retain(|r| {
        slots
            .get(&r.chat)
            .is_none_or(|s| !s.pending && (r.deleted || !s.gone.contains(&r.id)))
    });
    roamed.sort_by_key(|r| std::cmp::Reverse(r.time_ms));
    roamed
}

/// `r` as this device shows it, from the message `raw` the list has for it
/// (`me` and `name`: yours): its text, its form for the box, and what its
/// quote card quotes. None when it can't be shown.
pub(super) fn remote_draft(
    r: &Roamed,
    raw: &serde_json::Value,
    me: &str,
    name: &str,
) -> Option<RemoteDraft> {
    let v = api::messages::message_view(raw, me, name)?;
    Some(RemoteDraft {
        id: r.id.clone(),
        client_message_id: r.client_message_id.clone(),
        text: v.text,
        edit_html: v.edit_html,
        edit_media: v
            .edit_media
            .iter()
            .filter_map(|m| serde_json::to_value(m).ok())
            .collect(),
        time: r.time_ms.max(0) as u64,
        quote: v.quote,
    })
}

/// What to do about another device's drafts for one chat; an index is into
/// the drafts read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum RoamStep {
    /// Nothing.
    Leave,
    /// The draft this device shares was deleted elsewhere: its place is
    /// forgotten, and it goes here too when it hasn't changed here since.
    Cleared { remove: bool },
    /// That draft becomes this chat's (`taken_draft`).
    Adopt(usize),
    /// That draft is this one but for its quote, changed there: this one
    /// takes the quote alone ([`with_their_quote`]).
    Quote(usize),
    /// This one stays, and that one is offered (Teams' "Saved draft").
    Conflict(usize),
    /// That draft is this one: this one takes its place.
    Same(usize),
}

/// The decision for `chat`: its draft here (`local`), the service id it
/// last roamed as (`known`), the drafts read (`roamed`, newest first) and
/// whether one can be shown (`readable`).
///
/// First the draft this device shares: deleted elsewhere, or changed there
/// since they were in step (taken when this one hasn't changed since, its
/// quote alone when only that did, else a conflict). Then another device's
/// own: taken when there's none here, marked when it's the same, else a
/// conflict, once for each version. One with nothing written here yet is no
/// conflict either: it takes theirs ([`takes_their_text`], TASK-1034).
///
/// The same text with no quote there is no other draft, whatever this one
/// quotes: an OST from before TASK-1058 roams a draft without its quote, and
/// this one's quote stays. Only a quote that came from there, and is gone
/// there now, was taken away there, and goes here too.
pub(super) fn roam_step(
    local: Option<&Draft>,
    known: Option<&str>,
    chat: &str,
    roamed: &[Roamed],
    readable: impl Fn(&Roamed) -> bool,
) -> RoamStep {
    let ours = known.and_then(|k| roamed.iter().position(|r| r.id == k && r.chat == chat));
    if let Some(i) = ours {
        let r = &roamed[i];
        let place = local.and_then(|d| d.roam.as_ref());
        let synced = place.map(|p| p.synced).unwrap_or_default();
        let untouched = local.is_some_and(|d| synced > 0 && d.time <= synced);
        if r.deleted {
            return RoamStep::Cleared { remove: untouched };
        }
        let differs = local.is_none_or(|d| {
            let Some(theirs) = quote_beside_same_text(d, r) else {
                return true;
            };
            let (theirs, ours) = (theirs.as_deref(), quoted_id(d.quote.as_ref()));
            let was = quoted_id(place.and_then(|p| p.roamed_quote.as_ref()));
            theirs != ours
                && match theirs {
                    None => untouched && was == ours,
                    // (Theirs as it was before this one's changed here: this
                    // one's is on its way.)
                    Some(_) => untouched || theirs != was,
                }
        });
        if r.time_ms.max(0) as u64 > synced && differs && readable(r) {
            return match local {
                Some(d) if !untouched && !takes_their_text(d, r) => RoamStep::Conflict(i),
                Some(d) if quote_beside_same_text(d, r).is_some() => RoamStep::Quote(i),
                _ => RoamStep::Adopt(i),
            };
        }
    }
    let Some(i) = roamed
        .iter()
        .position(|r| r.chat == chat && !r.deleted && Some(r.id.as_str()) != known)
    else {
        return RoamStep::Leave;
    };
    let r = &roamed[i];
    if !readable(r) {
        return RoamStep::Leave;
    }
    let Some(d) = local else {
        return RoamStep::Adopt(i);
    };
    let same = quote_beside_same_text(d, r)
        .is_some_and(|q| q.is_none() || q.as_deref() == quoted_id(d.quote.as_ref()));
    if same {
        return if known.is_none() {
            RoamStep::Same(i)
        } else {
            RoamStep::Leave
        };
    }
    if takes_their_text(d, r) {
        return RoamStep::Adopt(i);
    }
    let offered = d.conflict.as_ref().map(|c| (c.id.as_str(), c.time));
    if offered == Some((r.id.as_str(), r.time_ms.max(0) as u64)) {
        RoamStep::Leave
    } else {
        RoamStep::Conflict(i)
    }
}

/// Whether `d` has nothing written yet, so `r` is no other version of it: a
/// channel post's fields, a delivery option, a schedule or a quote alone,
/// which stay when `r` is taken (`taken_draft`). But a quote picked here
/// would go for another one there, so that is asked.
fn takes_their_text(d: &Draft, r: &Roamed) -> bool {
    let theirs = api::messages::split_quote(&r.content).0;
    let (theirs, ours) = (quoted_id(theirs.as_ref()), quoted_id(d.quote.as_ref()));
    post_fields_only(d) && (theirs.is_none() || ours.is_none() || theirs == ours)
}

/// The message `r` quotes (its id, if any), when its text is `d`'s; None
/// when the text is another.
fn quote_beside_same_text(d: &Draft, r: &Roamed) -> Option<Option<String>> {
    let (quote, text) = api::messages::split_quote(&r.content);
    let (_, ours) = api::messages::split_quote(&draft_teams_form(d).0);
    same_draft_html(&ours, &text).then(|| quote.map(|q| q.message_id))
}

/// `d` with what `rd` quotes, in step with it at `now`: the rest of it is
/// the same, and stays as this device has it. A picture that isn't uploaded
/// yet roams without its file, so `rd` has none to show in its place.
pub(super) fn with_their_quote(d: Draft, rd: &RemoteDraft, now: u64) -> Draft {
    Draft {
        time: rd.time.min(now),
        quote: rd.quote.clone(),
        roam: Some(RoamState {
            id: rd.id.clone(),
            client_message_id: rd.client_message_id.clone(),
            synced: now,
            roamed_quote: rd.quote.clone(),
        }),
        ..d
    }
}

/// `change` (the box's options saved) made to the drafts, and whether
/// `chat`'s then roams again for its quote: set, changed or dismissed with
/// the text as it was, which roams by itself. The draft is then changed
/// here, at `now`, since the service's copy, which still quotes what it
/// did. A quote whose name or text alone is another (a meeting's masking)
/// is the same quote. `now` is None where drafts don't roam: none does.
pub(super) fn roaming_its_quote<T>(
    drafts: &mut HashMap<String, Draft>,
    chat: &str,
    now: Option<u64>,
    change: impl FnOnce(&mut HashMap<String, Draft>) -> T,
) -> (T, bool) {
    let was = drafts.get(chat).map(|d| d.quote.clone());
    let done = change(drafts);
    let (Some(now), Some(was), Some(d)) = (now, was, drafts.get_mut(chat)) else {
        return (done, false);
    };
    if quoted_id(was.as_ref()) == quoted_id(d.quote.as_ref()) {
        return (done, false);
    }
    d.time = now;
    if let Some(place) = d.roam.as_mut()
        && was.is_some()
    {
        place.roamed_quote = was;
    }
    (done, true)
}

#[cfg(test)]
#[path = "backend_roam_step_tests.rs"]
mod tests;
