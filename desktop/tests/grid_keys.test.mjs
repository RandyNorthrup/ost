// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// grid_keys.mjs, a grid of choices as one Tab stop (TASK-0857), on stand-in
// items; tst_roving_grid.qml runs it on real ones.
import { test } from "node:test";
import assert from "node:assert/strict";

// The Qt names it reads (Qt's values).
const Q = (globalThis.Qt = {
    Key_Left: 0x01000012, Key_Up: 0x01000013, Key_Right: 0x01000014, Key_Down: 0x01000015,
    Key_Home: 0x01000010, Key_End: 0x01000011, Key_Return: 0x01000004, Key_Enter: 0x01000005,
    Key_Space: 0x20, Key_Tab: 0x01000001,
    ShiftModifier: 0x02000000, ControlModifier: 0x04000000, AltModifier: 0x08000000, MetaModifier: 0x10000000,
    TabFocusReason: 1, BacktabFocusReason: 2, OtherFocusReason: 7,
});
const { step, tileStep, turned, entered, settled, keyPressed } = await import("../qml/grid_keys.mjs");

/// Where the keys go from `at`, one after the other.
function walk(keys, at, counts, cols) {
    return keys.map(k => {
        at = step(Q["Key_" + k], at, counts, cols);
        return `${at.s}.${at.i}`;
    });
}

test("in one grid the arrows go in reading order and by row, and stop at the ends", () => {
    // 0 1 2 / 3 4 5 / 6 7
    assert.deepEqual(walk(["Right", "Right", "Right", "Left"], { s: 0, i: 0 }, [8], 3), ["0.1", "0.2", "0.3", "0.2"]);
    assert.deepEqual(walk(["Down", "Down", "Down", "Up"], { s: 0, i: 2 }, [8], 3), ["0.5", "0.7", "0.7", "0.4"]);
    assert.deepEqual(walk(["End", "Right", "Home", "Left", "Up"], { s: 0, i: 4 }, [8], 3), ["0.7", "0.7", "0.0", "0.0", "0.0"]);
});

test("Up and Down keep the column from section to section, over an empty one", () => {
    const counts = [2, 0, 7, 3];
    assert.deepEqual(walk(["Down", "Down", "Down", "Down"], { s: 0, i: 1 }, counts, 3), ["2.1", "2.4", "2.6", "3.0"]);
    assert.deepEqual(walk(["Up", "Up", "Up", "Up", "Up"], { s: 3, i: 2 }, counts, 3), ["2.6", "2.3", "2.0", "0.0", "0.0"]);
    assert.deepEqual(walk(["Right", "Left"], { s: 0, i: 1 }, counts, 3), ["2.0", "0.1"]);
    assert.deepEqual(walk(["Home", "End"], { s: 2, i: 1 }, counts, 3), ["0.0", "3.2"]);
});

test("with no item yet a key goes to the first or the last; nothing to go to, or no arrow, is no move", () => {
    assert.deepEqual(walk(["Right"], null, [0, 4], 3), ["1.0"]);
    assert.deepEqual(walk(["Up"], null, [0, 4], 3), ["1.3"]);
    assert.deepEqual(walk(["Down"], { s: 1, i: 9 }, [0, 4], 3), ["1.0"], "a place that is gone");
    assert.equal(step(Q.Key_Down, null, [0, 0], 3), null);
    assert.equal(step(Q.Key_Tab, { s: 0, i: 0 }, [4], 3), null);
});

let focus = null;
function item(key, parent, x = 0) {
    const it = { stopKey: key, parent, visible: true, enabled: true };
    it.mapToItem = () => ({ x });
    it.forceActiveFocus = reason => { focus = it; it.reason = reason; };
    return it;
}
function grid(keys, more = {}) {
    const g = { parent: null, cols: 2, at: undefined, atIndex: 0, chosen: undefined, chooses: false, onward: null, step: null, ...more };
    g.items = keys.map((k, i) => item(k, g, (i % 2) * 50));
    g.make = ks => { g.items = ks.map((k, i) => item(k, g, (i % 2) * 50)); focus = g; };
    return g;
}
const key = (k, modifiers = 0, isAutoRepeat = false) => ({ key: Q["Key_" + k], modifiers, isAutoRepeat });

test("Tab lands on the first, the one left, or the chosen one", () => {
    const g = grid(["a", "b", "c"]);
    entered(g, g);
    assert.equal(focus.stopKey, "a");
    keyPressed(g, key("Down"), focus, () => {});
    assert.equal(focus.stopKey, "c");
    entered(g, g);
    assert.equal(focus.stopKey, "c");
    g.items = [item("a", g), item("b", g)];
    entered(g, g);
    assert.equal(focus.stopKey, "b", "the one left is gone: the nearest");
    g.chosen = "a";
    entered(g, g.items[1]);
    assert.equal(focus.stopKey, "a");
});

test("made anew, the keyboard stays on its item; gone, it goes onward or to the one in its place", () => {
    const g = grid(["a", "b", "c"]);
    entered(g, g);
    keyPressed(g, key("Right"), focus, () => {});
    g.make(["x", "a", "b", "c"]);
    settled(g, focus);
    assert.equal(focus.stopKey, "b");
    assert.equal(g.atIndex, 2);
    g.make(["a", "c"]);
    settled(g, focus);
    assert.equal(focus.stopKey, "c");
    const search = item("search", null);
    g.onward = search;
    g.make(["a"]);
    settled(g, focus);
    assert.equal(focus, search);
    settled(g, focus);
    assert.equal(focus, search, "somewhere else already: left alone");
});

test("Enter and Space press once a press; with Ctrl, or on no item, nothing", () => {
    const g = grid(["a", "b"]);
    entered(g, g);
    const pressed = [];
    const press = it => pressed.push(it.stopKey);
    assert.equal(keyPressed(g, key("Return"), focus, press), true);
    assert.equal(keyPressed(g, key("Return", 0, true), focus, press), true, "a held key's repeats are taken");
    assert.equal(keyPressed(g, key("Space"), focus, press), true);
    assert.deepEqual(pressed, ["a", "a"]);
    assert.equal(keyPressed(g, key("Return", Q.ControlModifier), focus, press), false);
    assert.equal(keyPressed(g, key("Return"), g, press), false);
    assert.equal(keyPressed(g, key("Tab"), focus, press), false);
    assert.equal(keyPressed(grid([]), key("Down"), g, press), false);
    assert.equal(pressed.length, 2);
});

test("the arrows choose where the grid says so, and not at an end", () => {
    const g = grid(["a", "b"], { chooses: true });
    const pressed = [];
    entered(g, g);
    for (const k of ["Right", "Right", "Left"]) keyPressed(g, key(k), focus, it => pressed.push(it.stopKey));
    assert.deepEqual(pressed, ["b", "a"]);
});

test("a grid's own step, and Left for Right where the items run right to left", () => {
    const g = grid(["a", "b", "c"], { step: (k, i, s) => (k === Q.Key_Down ? s.length - 1 : -1) });
    entered(g, g);
    assert.equal(keyPressed(g, key("Down"), focus, () => {}), true);
    assert.equal(focus.stopKey, "c");
    assert.equal(keyPressed(g, key("Right"), focus, () => {}), false);
    const rtl = [item("a", null, 50), item("b", null, 0)];
    assert.equal(turned(Q.Key_Left, rtl, 2), Q.Key_Right);
    assert.equal(turned(Q.Key_Right, rtl, 2), Q.Key_Left);
    assert.equal(turned(Q.Key_Up, rtl, 2), Q.Key_Up);
    assert.equal(turned(Q.Key_Left, rtl, 1), Q.Key_Left);
    assert.equal(turned(Q.Key_Left, rtl.reverse(), 2), Q.Key_Left);
});
test("pictures of any size: Up and Down go to the one above or below the middle", () => {
    const t = (x, y, width, height) => ({ x, y, width, height });
    const go = (s, key, i, gap = 2) => tileStep(Q["Key_" + key], i, s, gap);
    // Rows of their own widths: 0 1 / 2 3 4 / 5
    const river = [t(0, 0, 60, 50), t(62, 0, 138, 50), t(0, 52, 40, 70), t(42, 52, 100, 70), t(144, 52, 56, 70), t(0, 124, 50, 60)];
    assert.equal(go(river, "Down", 0), 2);
    assert.equal(go(river, "Down", 1), 3);
    assert.equal(go(river, "Up", 4), 1);
    assert.equal(go(river, "Down", 2), 5);
    assert.equal(go(river, "Down", 4), 5, "nothing below it: the last");
    assert.equal(go(river, "Down", 5), 5);
    assert.equal(go(river, "Up", 0), 0);
    assert.deepEqual(["Right", "Left", "Home", "End"].map(k => go(river, k, 3)), [4, 2, 0, 5]);
    assert.deepEqual([go(river, "Left", 0), go(river, "Right", 5)], [0, 5]);
    // Columns: 0, 3, 4 and 1, 2
    const columns = [t(0, 0, 50, 80), t(52, 0, 50, 30), t(52, 32, 50, 90), t(0, 82, 50, 20), t(0, 104, 50, 40)];
    assert.equal(go(columns, "Down", 0), 3, "its own column, not the nearest in the order");
    assert.equal(go(columns, "Down", 1), 2);
    assert.equal(go(columns, "Up", 4), 3);
    assert.equal(go(columns, "Down", 2), 2, "the last one is higher than its end");
    assert.equal(go(river, "Tab", 3), -1, "another key isn't the pictures'");
    assert.equal(go(river, "Down", -1), 0, "nowhere yet: the first");
    // A middle over the space between two: a panorama, 1 2, a panorama
    const between = [t(0, 0, 200, 50), t(0, 52, 99, 50), t(101, 52, 99, 50), t(0, 104, 200, 50)];
    assert.equal(go(between, "Down", 0), 1, "the row below isn't passed over");
    assert.equal(go(between, "Up", 3), 1, "nor the one above");
    const wide = [t(0, 0, 104, 50), t(0, 70, 40, 50), t(60, 70, 140, 50), t(0, 140, 200, 50)];
    assert.equal(go(wide, "Down", 0, 20), 2, "the nearer of the two");
});
