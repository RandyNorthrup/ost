// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Teams' message grouping ("attached", 212529 `mn`/`Cn`/`Mn` and `En`;
// TASK-0615): whether a chat message joins the one before it (same group:
// no name line or picture, 2 px under it, the corners squared where they
// meet). Conversation.qml's annotate() asks it for each row; tested by
// desktop/tests/message_group.test.mjs.

/// The 5-minute threshold (Teams' `Ot` minutes; `<=`, consecutive
/// messages, so a group can run on indefinitely).
export const GROUP_GAP_MS = 5 * 60 * 1000;

const isRow = m => m.kind === "call" || m.kind === "event";
const from = m => String(m.sender_mri || "").toLowerCase() || "name:" + String(m.sender || "");

/// Whether `cur` joins `prev` (the message right before it in time).
/// `cur.dayDivider` / `cur.lastRead`: a date divider or the "Last read"
/// line sits between them.
export function joins(prev, cur) {
    if (!prev || !cur) return false;
    // Control messages and calls stand alone; so do scheduled messages
    // (OST's own rows, not in Teams' list).
    if (isRow(cur) || isRow(prev) || cur.scheduled_at || prev.scheduled_at) return false;
    // A divider between them.
    if (cur.dayDivider || cur.lastRead) return false;
    // Another sender.
    if (from(cur) !== from(prev) || !!cur.mine !== !!prev.mine) return false;
    // A bot speaking for another person (`onBehalfOf` with
    // mentionType "person").
    if (String(cur.sender_mri || "").startsWith("28:") && (cur.on_behalf_of || "") !== (prev.on_behalf_of || "")) return false;
    // Another app (appMetaData.id).
    if ((cur.sender_app || "") !== (prev.sender_app || "")) return false;
    // A reply also sent to the channel (sharedFrom/sharedTo).
    if (cur.shared_in_main && cur.id !== cur.root_id) return false;
    // Deleted by an admin or for data spillage: never attached, on either
    // side (Teams' `En` forces `attached: false`).
    if (cur.admin_deleted || prev.admin_deleted) return false;
    // In chats, a message with replies.
    if ((cur.thread_replies || 0) > 0 || (prev.thread_replies || 0) > 0) return false;
    // Either time missing.
    if (!cur.time || !prev.time) return false;
    const a = new Date(prev.time).getTime(), b = new Date(cur.time).getTime();
    if (!isFinite(a) || !isFinite(b)) return false;
    return b - a <= GROUP_GAP_MS;
}
