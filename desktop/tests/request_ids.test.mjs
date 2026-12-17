// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Per-instance request ids (desktop/qml/request_ids.mjs, review H7d).
import { test } from "node:test";
import assert from "node:assert/strict";
import { seed, isAnswerTo } from "../qml/request_ids.mjs";

test("each instance has its own ids", () => {
    const a = seed("compose-app"), b = seed("compose-app");
    assert.notEqual(a, b);
    assert.ok(a.startsWith("compose-app:") && a.endsWith(":"));
});

test("only the newest request's answer is taken", () => {
    const s = seed("compose-app-panel");
    const first = s + 1, second = s + 2;
    assert.equal(isAnswerTo(second, second), true);
    assert.equal(isAnswerTo(first, second), false, "an older query's late answer");
    assert.equal(isAnswerTo(seed("compose-app-panel") + 2, second), false, "another window's");
    assert.equal(isAnswerTo("compose-app-task", ""), false, "nothing asked");
    assert.equal(isAnswerTo("", ""), false);
});
