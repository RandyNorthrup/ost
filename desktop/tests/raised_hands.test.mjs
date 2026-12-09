// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Raised hands numbered as Teams numbers them (TASK-0597).
// `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { handOrder, handNumber, NUMBERED } from "../qml/raised_hands.mjs";

test("hands go in the order they were raised (typeRank), not the roster's", () => {
    // As the meeting of 2026-12-08: OST Test 3 raised first (67322), then
    // OST Test Room (88100); here the roster lists the room first.
    const roster = [
        { id: "8:orgid:room", hand: "e72e02b6", hand_rank: 88100 },
        { id: "8:orgid:nobody", hand: null },
        { id: "8:orgid:test3", hand: "7d571c8a", hand_rank: 67322 },
        { id: "8:orgid:test2", hand: "21b502de", hand_rank: 123931 },
    ];
    assert.deepEqual(handOrder(roster), ["8:orgid:test3", "8:orgid:room", "8:orgid:test2"]);
});

test("a hand without a rank goes last, ties keep the roster's order", () => {
    const roster = [
        { id: "a", hand: "raised" },
        { id: "b", hand: "x", hand_rank: 5 },
        { id: "c", hand: "y", hand_rank: 5 },
        { id: "d", hand: "z", hand_rank: 2 },
    ];
    assert.deepEqual(handOrder(roster), ["d", "b", "c", "a"]);
    assert.deepEqual(handOrder(undefined), []);
});

test("only the first 20 raised hands are numbered", () => {
    assert.equal(NUMBERED, 20);
    assert.equal(handNumber(-1), 0);
    assert.equal(handNumber(0), 1);
    assert.equal(handNumber(19), 20);
    assert.equal(handNumber(20), 0);
});
