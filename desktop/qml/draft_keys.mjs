// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Drafts' keys (TASK-1014): a chat's draft is kept under its chat's id, a
// channel post's reply under "{channel};messageid={post}" (Teams' reply
// chain, as a thread view keeps it). A posts channel's reply boxes keep no
// drafts of their own: one opening empty takes its post's kept draft (a
// reply that couldn't go, or another device's), which stays kept until the
// box is empty again (sent, or emptied), so a box closed by accident gives
// it back the next time. desktop/tests/draft_keys.test.mjs runs it under
// Node.

import { isChannelIn } from "./collab_pane.mjs";

const REPLY = ";messageid=";
// A chat open in a window of its own has two boxes, that window's and the
// main window's, and each its own draft (TASK-1112): the window's is under
// "{chat};window" (ChatBackend's draft_boxes).
const WINDOW = ";window";

/// The draft key of `chat`'s own window.
export function windowKey(chat) { return String(chat) + WINDOW }

/// The chat whose own window the draft `id` is in; "" for any other.
export function windowOf(id) { return String(id).endsWith(WINDOW) ? String(id).slice(0, -WINDOW.length) : "" }

/// Whether the draft (or kept box) `id` is `chat`'s: its own, its window's
/// or one of its threads'.
export function isOf(id, chat) { return id === chat || id === windowKey(chat) || String(id).startsWith(chat + REPLY) }

/// A reply's draft key as {channel, post}; null for any other.
export function replyOf(id) {
    const at = String(id).indexOf(REPLY)
    if (at <= 0) return null
    const post = String(id).slice(at + REPLY.length)
    return post ? { channel: String(id).slice(0, at), post: post } : null
}

/// Whether a draft belongs under Drafts' Channels (a channel's own, or a
/// reply in one), not Chats.
export function inChannel(id, teamsJson) {
    const r = replyOf(id)
    return isChannelIn(r ? r.channel : String(id), teamsJson)
}

/// Into `box` (a reply box, empty) the kept draft of `key` (a reply's),
/// from `backend` (chatBackend). Returns whether it took one.
export function takeKept(backend, box, key) {
    if (!replyOf(key) || !box.empty) return false
    let d
    try { d = JSON.parse(backend.draftJson(key) || "null") } catch (e) { return false }
    if (!d) return false
    box.setDraftState(d)
    // Its quote, delivery option and schedule too: a reply box sends with
    // its own (sendAsReply), so a reply that couldn't be scheduled went at
    // once, unquoted and unflagged (Codex on #901).
    box.quote = d.quote || null
    box.importance = d.importance || ""
    box.scheduleAt = d.scheduleAt > 0 ? d.scheduleAt : 0
    box.keptDraftKey = key
    box.keptDraftText = String(d.text || "")
    return true
}

/// `box`'s kept draft (takeKept's) gone once the box is empty again: its
/// reply sent, or emptied by the person.
export function boxEmptied(backend, box) {
    if (!box.empty || !box.keptDraftKey) return
    // (Only while it is still the box's own: another box's reply kept
    // beside it since, keepBox, stays.)
    let d
    try { d = JSON.parse(backend.draftJson(box.keptDraftKey) || "null") } catch (e) { d = null }
    if (d && String(d.text || "") === box.keptDraftText) backend.setDraft(box.keptDraftKey, "")
    box.keptDraftKey = ""
    box.keptDraftText = ""
}

/// The Teams link (openTeamsLink's JSON) that opens a reply's draft where
/// it is kept: its post in its channel, its thread open (a threads
/// channel's thread view has the text in its box). "" for a chat's draft,
/// which opens as its chat.
export function openLink(id) {
    const r = replyOf(id)
    return r ? JSON.stringify({ kind: "message", thread: r.channel, message: r.post, parent: r.post }) : ""
}

/// What `box` holds at a refused sign-in, as keepBoxBeside takes it: its
/// text, formatting and pictures, quote, delivery option and schedule,
/// post fields (`post`, a post composer's), whether the draft there is its
/// own (`mayOwn` and it took it, or an earlier refusal kept it as its own:
/// replaced as a whole), and the text it had from it (keepBoxBeside checks
/// the draft is still that).
function held(box, key, post, mayOwn) {
    const d = box.draftState()
    return JSON.stringify({ text: d.text, html: d.html, media: d.media || [], quote: box.quote || null,
                            importance: box.importance || "", scheduleAt: box.scheduleAt > 0 ? box.scheduleAt : 0,
                            post: post, owns: !!mayOwn && box.keptDraftKey === key,
                            took: box.keptDraftKey === key ? box.keptDraftText || "" : "" })
}

/// A refused sign-in, before the drafts are sealed (Codex on #976): the
/// reply being written in `box` (a reply box) kept under `key` (its post's,
/// "{channel};messageid={post}") beside what is kept there already
/// (another box's reply under the same post: both stay, chatBackend's
/// keepBoxBeside), so the same account signing in again finds it in that
/// thread (takeKept). The box keeps the draft as its own (gone once the box
/// is empty again, boxEmptied) only when nothing else is in it. Files and
/// cloud files stay out (a draft can't hold them, as a chat's can't).
/// Returns whether it kept it.
export function keepBox(backend, box, key) {
    if (!replyOf(key)) return false
    const how = backend.keepBoxBeside(key, held(box, key, null, true))
    if (!how) return false
    owns(backend, box, how === "own" ? key : "")
    return true
}

/// The same for a channel's own window's new post (`box`, a post
/// composer): kept as its channel's draft with the post's fields (a title
/// alone too), as the channel's box in the main window keeps one
/// (TASK-1024), beside a draft the channel holds already, never over it.
/// Returns whether it kept it.
export function keepPost(backend, box, channel) {
    if (!channel || replyOf(channel)) return false
    let post
    try { post = JSON.parse(box.postFields()) } catch (e) { post = null }
    // (Never its own: the window doesn't open the channel's draft.)
    return !!backend.keepBoxBeside(channel, held(box, channel, post, false))
}

/// `box` keeps `key`'s draft as its own ("" for none), with the text it
/// has there now.
function owns(backend, box, key) {
    let d
    try { d = key ? JSON.parse(backend.draftJson(key) || "null") : null } catch (e) { d = null }
    box.keptDraftKey = d ? key : ""
    box.keptDraftText = d ? String(d.text || "") : ""
}
