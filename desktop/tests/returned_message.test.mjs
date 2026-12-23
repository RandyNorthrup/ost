// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// A message that couldn't go, back in its compose box
// (desktop/qml/returned_message.mjs). `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { sentOptions } from "../qml/returned_message.mjs";

// Back in an empty box, its options are the ones it was sent with: one set
// back to normal comes back normal, over what the box was given since.
test("a message back takes its options as sent, cleared ones too", () => {
    const quote = { message_id: "1797900000001", preview: "quoted" };
    assert.deepEqual(sentOptions({ quote, importance: "urgent", scheduleAt: 1797900000000 }), { quote, importance: "urgent", scheduleAt: 1797900000000 });
    assert.deepEqual(sentOptions({ importance: "", quote: null, scheduleAt: 0 }), { quote: null, importance: "", scheduleAt: 0 });
    assert.deepEqual(sentOptions({ importance: "bogus" }), { quote: null, importance: "", scheduleAt: 0 });
    assert.deepEqual(sentOptions(null), { quote: null, importance: "", scheduleAt: 0 });
});

// Conversation.returnToBox: an empty box takes exactly those options, after
// the message; what was typed since stays after it, through the importer.
test("the box takes the message back through the importer", () => {
    const conv = readFileSync(new URL("../qml/Conversation.qml", import.meta.url), "utf8");
    const back = conv.slice(conv.indexOf("function returnToBox(d)"));
    const fresh = back.slice(0, back.indexOf("return\n"));
    assert.ok(fresh.includes("const o = ReturnedMessage.sentOptions(d)"));
    assert.ok(fresh.includes("compose.importance = o.importance"));
    assert.ok(fresh.indexOf("compose.importance = o.importance") > fresh.indexOf("compose.setDraftState(d)"));
    const since = back.slice(back.indexOf("return\n"), back.indexOf("\n    }\n"));
    assert.ok(since.includes("compose.prependHtml(d.html"));
    assert.ok(!since.includes("insertHtmlAt"));
});
