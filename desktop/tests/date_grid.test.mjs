// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// A date popup's days by keyboard (date_grid.mjs, TASK-1162): where each key
// goes. The popups themselves: tst_date_picker_keys.qml.
// `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { dayFor, shown, slot, weeks } from "../qml/date_grid.mjs";

// The Qt names date_grid.mjs reads (Qt's values).
const Q = (globalThis.Qt = {
    Key_Home: 0x01000010, Key_End: 0x01000011, Key_Left: 0x01000012, Key_Up: 0x01000013, Key_Right: 0x01000014,
    Key_Down: 0x01000015, Key_PageUp: 0x01000016, Key_PageDown: 0x01000017, Key_Tab: 0x01000001,
    ControlModifier: 0x04000000, AltModifier: 0x08000000, MetaModifier: 0x10000000, ShiftModifier: 0x02000000,
});
const day = (y, m, d) => new Date(y, m - 1, d);
const text = d => d && [d.getFullYear(), d.getMonth() + 1, d.getDate()].join("-");
const LO = day(1900, 1, 1), HI = day(2999, 12, 31);
const go = (key, from, month, { lo = LO, hi = HI, rtl = false, modifiers = 0 } = {}) =>
    text(dayFor({ key: Q["Key_" + key], modifiers }, from, month, lo, hi, rtl));

test("the weeks shown are whole ones, from Sunday", () => {
    assert.equal(text(shown(day(2026, 12, 1), 0)), "2026-11-29");
    assert.equal(weeks(day(2026, 12, 1)), 5);
    assert.equal(weeks(day(2027, 1, 1)), 6);
    assert.equal(weeks(day(2026, 2, 1)), 4, "February 2026 starts on a Sunday");
    assert.equal(slot(day(2026, 12, 1), day(2026, 12, 1)), 2);
    assert.equal(slot(day(2026, 12, 1), day(2027, 1, 2)), 34, "a day of the month after, in its last week");
    assert.equal(slot(day(2026, 12, 1), day(2027, 1, 3)), -1);
    assert.equal(slot(day(2026, 12, 1), day(2026, 11, 28)), -1);
});

test("every day shown has its own place, also where the clocks change", () => {
    for (let m = 1; m <= 12; m++) {
        const first = day(2027, m, 1);
        for (let i = 0; i < 7 * weeks(first); i++) assert.equal(slot(first, shown(first, i)), i, m + "/" + i);
    }
});

test("arrows go a day or a week, Home and End to the week's ends", () => {
    const m = day(2026, 12, 1), d = day(2026, 12, 16);
    assert.equal(go("Left", d, m), "2026-12-15");
    assert.equal(go("Right", d, m), "2026-12-17");
    assert.equal(go("Up", d, m), "2026-12-9");
    assert.equal(go("Down", d, m), "2026-12-23");
    assert.equal(go("Home", d, m), "2026-12-13");
    assert.equal(go("End", d, m), "2026-12-19");
    assert.equal(go("Right", day(2026, 12, 31), m), "2027-1-1");
});

test("right to left, Left is the next day", () => {
    const m = day(2026, 12, 1), d = day(2026, 12, 16);
    assert.equal(go("Left", d, m, { rtl: true }), "2026-12-17");
    assert.equal(go("Right", d, m, { rtl: true }), "2026-12-15");
});

test("Page Up and Page Down go to the first and the last week shown", () => {
    const m = day(2026, 12, 1), d = day(2026, 12, 18);
    assert.equal(go("PageUp", d, m), "2026-12-4");
    assert.equal(go("PageDown", d, m), "2027-1-1");
    assert.equal(go("PageUp", day(2026, 12, 14), m), "2026-11-30", "a Monday: a day of the month before");
    assert.equal(go("PageUp", day(2026, 12, 4), m), "2026-12-4", "there already");
});

test("no key reaches a day that can't be picked", () => {
    const m = day(2028, 12, 1), lo = day(2028, 12, 12), hi = day(2028, 12, 28);
    const at = (key, d) => go(key, d, m, { lo, hi });
    assert.equal(at("Left", lo), "2028-12-12");
    assert.equal(at("Up", day(2028, 12, 18)), "2028-12-18");
    assert.equal(at("Home", day(2028, 12, 14)), "2028-12-12");
    assert.equal(at("PageUp", day(2028, 12, 18)), "2028-12-12", "a Monday: the first day to pick is a Tuesday");
    assert.equal(at("PageUp", day(2028, 12, 22)), "2028-12-15", "a Friday");
    assert.equal(at("Right", hi), "2028-12-28");
    assert.equal(at("End", day(2028, 12, 25)), "2028-12-28");
    assert.equal(at("PageDown", day(2028, 12, 16)), "2028-12-28", "a Saturday: the last day to pick is a Thursday");
    assert.equal(at("Right", day(2028, 11, 3)), "2028-11-4", "a day already outside moves");
});

test("other keys, and these with Ctrl, Alt or Meta, aren't the grid's", () => {
    const m = day(2026, 12, 1), d = day(2026, 12, 16);
    assert.equal(go("Tab", d, m), null);
    for (const k of ["ControlModifier", "AltModifier", "MetaModifier"]) assert.equal(go("PageUp", d, m, { modifiers: Q[k] }), null, k);
});
