// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// A scheduled message's edit box adds no files or clip and keeps the
// message's own files as they are (TASK-1165): each of the three edit
// boxes that sends a scheduled message's edit (a chat's message list, a
// channel's posts list and a post window) says it is one (ComposeBox's
// scheduledEdit), with the same flag that sends it through editScheduled.
// tst_scheduled_edit_box.qml tests what the box does with it. Node's own
// test runner: `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const read = name => readFileSync(new URL(`../qml/${name}`, import.meta.url), "utf8");
const boxes = [
    ["Conversation.qml", "msg.scheduledMsg"],
    ["ChannelPosts.qml", "scheduledReply"],
    ["PostThread.qml", "scheduledReply"],
];

for (const [file, flag] of boxes) {
    test(`${file}: its scheduled message's edit box is a scheduled edit`, () => {
        const src = read(file);
        const sends = src.split("\n").filter(l => l.includes("Backends.chat.editScheduled(")).length;
        assert.ok(sends >= 1, "it edits scheduled messages");
        // The box that sends editScheduled when `flag` holds sets
        // scheduledEdit by the same flag, once for each such box.
        const marks = src.split("\n").filter(l => l.trim() === `scheduledEdit: ${flag}`).length;
        const editors = src.split("\n").filter(l => l.includes(`if (${flag}) Backends.chat.editScheduled(`)).length;
        assert.equal(editors, 1, `one box sends a scheduled edit on ${flag}`);
        assert.equal(marks, 1, `that box sets scheduledEdit: ${flag}`);
    });
}
