// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Drafts' keys (TASK-1014): a chat's draft is kept under its chat's id, a
// channel post's reply under "{channel};messageid={post}" (Teams' reply
// chain, as a thread view keeps it). desktop/tests/draft_keys.test.mjs
// runs it under Node.

const REPLY = ";messageid=";

/// A reply's draft key as {channel, post}; null for any other.
export function replyOf(id) {
    const at = String(id).indexOf(REPLY)
    if (at <= 0) return null
    const post = String(id).slice(at + REPLY.length)
    return post ? { channel: String(id).slice(0, at), post: post } : null
}

/// Whether a draft belongs under Drafts' Channels (a channel's own, or a
/// reply in one), not Chats.
export function inChannel(id) {
    const r = replyOf(id)
    return (r ? r.channel : String(id)).endsWith("@thread.tacv2")
}

/// The Teams link (openTeamsLink's JSON) that opens a reply's draft where
/// it is kept: its post in its channel, its thread open (a threads
/// channel's thread view has the text in its box). "" for a chat's draft,
/// which opens as its chat.
export function openLink(id) {
    const r = replyOf(id)
    return r ? JSON.stringify({ kind: "message", thread: r.channel, message: r.post, parent: r.post }) : ""
}
