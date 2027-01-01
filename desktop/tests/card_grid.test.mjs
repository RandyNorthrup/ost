// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Cards in rows as one Tab stop (card_grid.mjs, TASK-0857).
import test from "node:test";
import assert from "node:assert/strict";
import { move, land } from "../qml/card_grid.mjs";

const Qt = { Key_Left: 1, Key_Up: 2, Key_Right: 3, Key_Down: 4, Key_Home: 5, Key_End: 6 };
globalThis.Qt = Qt; // (as the module finds it in the app)

test("the arrows in a grid: reading order, rows, stopping at the edges", () => {
    // 0 1 2
    // 3 4 5
    // 6 7
    const go = (key, at) => move(key, at, 8, 3, false);
    assert.equal(go(Qt.Key_Right, 2), 3);
    assert.equal(go(Qt.Key_Left, 3), 2);
    assert.equal(go(Qt.Key_Left, 0), 0);
    assert.equal(go(Qt.Key_Right, 7), 7);
    assert.equal(go(Qt.Key_Down, 1), 4);
    assert.equal(go(Qt.Key_Up, 4), 1);
    assert.equal(go(Qt.Key_Up, 1), 1);
    assert.equal(go(Qt.Key_Down, 5), 7, "onto a short last row's last card");
    assert.equal(go(Qt.Key_Down, 6), 6);
    assert.equal(go(Qt.Key_Home, 4), 0);
    assert.equal(go(Qt.Key_End, 4), 7);
    assert.equal(go(99, 4), -1, "another key isn't the grid's");
});

test("right to left, Left goes on", () => {
    assert.equal(move(Qt.Key_Left, 3, 8, 3, true), 4);
    assert.equal(move(Qt.Key_Right, 3, 8, 3, true), 2);
});

test("a list has no Left and Right; without cards no key is the grid's", () => {
    assert.equal(move(Qt.Key_Right, 1, 5, 1, false), -1);
    assert.equal(move(Qt.Key_Down, 1, 5, 1, false), 2);
    assert.equal(move(Qt.Key_Down, 4, 5, 1, false), 4);
    assert.equal(move(Qt.Key_Home, 0, 0, 1, false), -1);
});

test("made anew: with its card, or on the one in its place", () => {
    assert.equal(land(["n", "a", "b"], "b", 1), 2);
    assert.equal(land(["a", "c"], "b", 1), 1);
    assert.equal(land(["a"], "c", 2), 0);
    assert.equal(land([], "a", 0), -1);
});
