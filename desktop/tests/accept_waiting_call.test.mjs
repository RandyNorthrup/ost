// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Main.qml's acceptWaitingCall, run as it is written there: the second call
// is accepted whether or not there is a call window yet (TASK-1138).
// `node --test desktop/tests/accept_waiting_call.test.mjs`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const MAIN = readFileSync(new URL("../qml/Main.qml", import.meta.url), "utf8");
const body = /\n {4}function acceptWaitingCall\(video\) \{\n([\s\S]*?)\n {4}\}\n/.exec(MAIN);
assert.ok(body);
function accept(callWindow, did) {
    const callBackend = { acceptWaitingCall: video => did.push(["accept", video]) };
    new Function("callWindow", "callBackend", "video", body[1])(callWindow, callBackend, true);
    return did;
}

test("two calls ring and no call window was made yet: the second is accepted", () => {
    assert.deepEqual(accept(null, []), [["accept", true]]);
});

test("the first call's panes in the window close before", () => {
    const did = [];
    const win = { side: "chat", closeAllPrivateTabs: () => did.push("private chats") };
    assert.deepEqual(accept(win, did), ["private chats", ["accept", true]]);
    assert.equal(win.side, "");
});
