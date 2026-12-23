// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// A message that couldn't go, back in an empty compose box
// (Conversation.returnToBox). desktop/tests/returned_message.test.mjs.

/// Its quote, delivery option and schedule as it was sent, one set back to
/// normal (or taken off) too, so a second Send sends the same (not an
/// option the box was given since).
export function sentOptions(d) {
    return {
        quote: d && d.quote ? d.quote : null,
        importance: d && (d.importance === "high" || d.importance === "urgent") ? d.importance : "",
        scheduleAt: d && d.scheduleAt > 0 ? d.scheduleAt : 0,
    };
}
