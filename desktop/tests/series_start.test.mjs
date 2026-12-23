// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// A series' start in the meeting form (desktop/qml/series_start.mjs,
// TASK-1015): one Start date, as in Teams 26334's panel. `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import * as S from "../qml/series_start.mjs";

const at = (y, m, d, h = 0, min = 0) => new Date(y, m - 1, d, h, min);
const move = o => S.afterMove(Object.assign({ loading: false, occurrence: false, end: null }, o));

test("a series moves with the Start date to its day", () => {
    const r = move({ start: at(2027, 1, 11), from: at(2027, 1, 11, 10), to: at(2027, 1, 18, 10) });
    assert.deepEqual(r, { start: at(2027, 1, 18), end: null });
    // At midnight, whatever time the event starts.
    assert.deepEqual(move({ start: at(2027, 1, 11), from: at(2027, 1, 11, 10), to: at(2027, 1, 8, 17, 30) }).start, at(2027, 1, 8));
});

test("its Until stays, unless it would end before the new start", () => {
    const end = at(2027, 1, 15);
    assert.equal(move({ start: at(2027, 1, 11), end, from: at(2027, 1, 11, 10), to: at(2027, 1, 13, 10) }).end, end);
    assert.deepEqual(move({ start: at(2027, 1, 11), end, from: at(2027, 1, 11, 10), to: at(2027, 1, 20, 10) }).end, at(2027, 1, 20));
});

test("a series read from elsewhere that starts later keeps its dates while only the time changes", () => {
    // Graph's range starts a week after the first event: opened, its time moved, saved.
    assert.equal(move({ start: at(2027, 1, 18), from: at(2027, 1, 11, 10), to: at(2027, 1, 11, 11, 30) }), null);
    assert.equal(move({ start: at(2027, 1, 18), from: at(2027, 1, 11, 10), to: at(2027, 1, 11, 10) }), null);
});

test("nothing moves while the form loads, for one occurrence, or without a previous start", () => {
    const o = { start: at(2027, 1, 18), from: at(2027, 1, 11, 10), to: at(2027, 1, 25, 10) };
    assert.equal(move(Object.assign({}, o, { loading: true })), null);
    assert.equal(move(Object.assign({}, o, { occurrence: true })), null);
    assert.equal(move(Object.assign({}, o, { from: null })), null);
    assert.equal(move(Object.assign({}, o, { from: new Date(NaN) })), null);
    assert.equal(move(Object.assign({}, o, { start: null })), null);
});

test("a Start date moved onto the series' own start day changes nothing", () => {
    assert.equal(move({ start: at(2027, 1, 18), from: at(2027, 1, 11, 10), to: at(2027, 1, 18, 9) }), null);
});
