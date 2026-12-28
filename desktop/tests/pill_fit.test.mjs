// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// pill_fit.mjs, the pills of a row that show beside "+N" (TASK-1368);
// tst_recap_window_pills.qml runs it on the recap window's.
import { test } from "node:test";
import assert from "node:assert/strict";
import { shown } from "../qml/pill_fit.mjs";

const five = [50, 100, 160, 80, 80];

test("all of them, and no button, when they fit to the pixel", () => {
    assert.deepEqual(shown(five, 1, 470 + 4 * 8, 8, 50), [0, 1, 2, 3, 4]);
});
test("one too many: the last goes, and the button needs its room too", () => {
    // Four pills are 390 and three gaps 24; the button and its gap 58.
    assert.deepEqual(shown(five, 1, 472, 8, 50), [0, 1, 2, 3]);
    assert.deepEqual(shown(five, 1, 471, 8, 50), [0, 1, 2]);
});
test("the picked one always shows, in its own place", () => {
    assert.deepEqual(shown(five, 4, 472, 8, 50), [0, 1, 2, 4]);
    assert.deepEqual(shown(five, 4, 471, 8, 50), [0, 1, 4]);
    assert.deepEqual(shown(five, 2, 230, 8, 50), [2]);
});
test("a long one lets no later one past it", () => {
    // (Fluent's list ends at the first that doesn't fit.)
    assert.deepEqual(shown([50, 300, 40, 40], 0, 260, 8, 50), [0]);
});
test("one shows however little room there is", () => {
    assert.deepEqual(shown(five, 3, 10, 8, 50), [3]);
    assert.deepEqual(shown(five, -1, 10, 8, 50), [0]);
});
test("nothing to show, and one alone", () => {
    assert.deepEqual(shown([], -1, 100, 8, 50), []);
    assert.deepEqual(shown([300], 0, 100, 8, 50), [0]);
});
