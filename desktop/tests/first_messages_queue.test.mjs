// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// New chat's messages for an open chat (Main.qml's sendFirstMessages): the
// first goes at once unless the box can't take it (another one waits in it
// for its clip: Conversation.adoptAndSend answers false, TASK-1083); the
// others wait their turn. None is lost and none goes twice.
// `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const MAIN = readFileSync(new URL("../qml/Main.qml", import.meta.url), "utf8");
const FN = MAIN.match(/^ {4}function sendFirstMessages\(json\) \{\n[\s\S]*?^ {4}\}$/m);

// What went at once and what waits, for `texts` sent into chat "c" whose
// queue is `waiting`, with a box that takes a message or not.
function send(texts, { takes, waiting = [] }) {
    const went = [];
    const firstMessages = { queues: waiting.length ? { c: waiting } : {}, restarts: 0, restart() { this.restarts++; } };
    const conversation = { chatId: "c", adoptAndSend(p) { if (takes) went.push(p); return takes; } };
    const heldMessages = { withIds: json => json };
    new Function("heldMessages", "conversation", "firstMessages", `${FN[0]}\nreturn sendFirstMessages`)(heldMessages, conversation, firstMessages)(JSON.stringify(texts));
    return { went, waits: firstMessages.queues.c || [], restarts: firstMessages.restarts };
}

test("the first goes at once, the others wait their turn", () => {
    assert.ok(FN, "Main.qml's sendFirstMessages");
    assert.deepEqual(send(["one"], { takes: true }), { went: ["one"], waits: [], restarts: 0 });
    assert.deepEqual(send(["one", "two"], { takes: true }), { went: ["one"], waits: ["two"], restarts: 1 });
});

test("while the box can't take it, it waits as the others do", () => {
    assert.deepEqual(send("one", { takes: false }), { went: [], waits: ["one"], restarts: 1 });
    assert.deepEqual(send(["one", "two"], { takes: false }), { went: [], waits: ["one", "two"], restarts: 1 });
});

test("behind those that wait already", () => {
    assert.deepEqual(send(["two"], { takes: true, waiting: ["one"] }), { went: [], waits: ["one", "two"], restarts: 1 });
});
