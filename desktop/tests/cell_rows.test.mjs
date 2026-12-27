// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// cell_rows.mjs, rows with buttons in them as one Tab stop (TASK-0857), on
// stand-in items; tst_manage_team_keys.qml and tst_personal_people_keys.qml
// run it on real ones.
import { test } from "node:test";
import assert from "node:assert/strict";
import { goTo, settled, keyPressed } from "../qml/cell_rows.mjs";

// The Qt names it reads (Qt's values).
const Q = (globalThis.Qt = {
    Key_Left: 0x01000012, Key_Up: 0x01000013, Key_Right: 0x01000014, Key_Down: 0x01000015,
    Key_Home: 0x01000010, Key_End: 0x01000011, Key_Return: 0x01000004, Key_Enter: 0x01000005,
    Key_Space: 0x20, ControlModifier: 0x04000000, AltModifier: 0x08000000, MetaModifier: 0x10000000, TabFocusReason: 1,
});

let focus = null;
/// A list of rows, each { id: its cells' names }; "-x" is a hidden cell.
function listOf(rows) {
    const l = { at: "", atIndex: 0, col: 0, left: 0, emptied() { l.left++; } };
    l.set = rs => {
        l.rows = Object.entries(rs).map(([id, names]) => {
            const row = { id, parent: l };
            row.cells = names.map(n => ({ name: id + "." + n.replace("-", ""), visible: !n.startsWith("-"), enabled: true, forceActiveFocus() { focus = this; } }));
            return row;
        });
        l.count = l.rows.length;
    };
    l.keyOf = i => l.rows[i].id;
    l.rowAt = i => l.rows[i];
    l.set(rows);
    focus = l;
    return l;
}
const key = (k, modifiers = 0, isAutoRepeat = false) => ({ key: Q[k], modifiers, isAutoRepeat });
const pressed = [];
const press = (l, k, rtl = false, e = key(k)) => keyPressed(l, e, focus, rtl, it => pressed.push(it.name));

test("Tab in: the first row's first cell, then the one it was on", () => {
    const l = listOf({ a: ["n", "h"], b: ["n", "h"] });
    settled(l, focus);
    assert.equal(focus.name, "a.n");
    press(l, "Key_Down");
    press(l, "Key_Right");
    settled(l, l);
    assert.equal(focus.name, "b.h");
});

test("the arrows stop at the edges, and pass over hidden cells", () => {
    const l = listOf({ a: ["n", "-h", "m"], b: ["n"], c: ["n", "h", "m"] });
    settled(l, focus);
    assert.ok(press(l, "Key_Left"));
    assert.equal(focus.name, "a.n");
    press(l, "Key_Right");
    assert.equal(focus.name, "a.m");
    press(l, "Key_Right");
    assert.equal(focus.name, "a.m");
    press(l, "Key_Down");
    assert.equal(focus.name, "b.n", "a row with fewer cells: its nearest");
    press(l, "Key_End");
    assert.equal(focus.name, "c.n");
    press(l, "Key_Down");
    assert.equal(focus.name, "c.n");
    press(l, "Key_Home");
    press(l, "Key_Up");
    assert.equal(focus.name, "a.n");
});

test("right to left, Left goes on", () => {
    const l = listOf({ a: ["n", "h"] });
    settled(l, focus);
    press(l, "Key_Left", true);
    assert.equal(focus.name, "a.h");
    press(l, "Key_Right", true);
    assert.equal(focus.name, "a.n");
});

test("rows made anew: the same row, else the one in its place, else out", () => {
    const l = listOf({ a: ["n"], b: ["n"], c: ["n"] });
    settled(l, focus);
    press(l, "Key_Down");
    l.set({ z: ["n"], a: ["n"], b: ["n"], c: ["n"] });
    settled(l, l);
    assert.equal(focus.name, "b.n");
    l.set({ z: ["n"], a: ["n"], c: ["n"] });
    settled(l, l);
    assert.equal(focus.name, "c.n");
    l.set({ z: ["n"] });
    settled(l, l.rows[0]);
    assert.equal(focus.name, "z.n", "the view gave its row the focus");
    l.set({});
    settled(l, l);
    assert.equal(l.left, 1);
});

test("the one in its place: on its first cell, not on what the gone one was asked", () => {
    const l = listOf({ a: ["name", "call"], b: ["name", "call"], c: ["name", "call"] });
    settled(l, focus);
    press(l, "Key_Down");
    press(l, "Key_Right");
    assert.equal(focus.name, "b.call");
    l.set({ a: ["name", "call"], c: ["name", "call"] });
    settled(l, l);
    assert.equal(focus.name, "c.name");
});

test("rows whose first cell acts at once: out of the list, and back in by Tab", () => {
    const l = listOf({ a: ["unblock"], b: ["unblock"] });
    l.actsAtOnce = true;
    settled(l, focus);
    assert.equal(focus.name, "a.unblock", "Tab in: its first");
    l.set({ a: ["unblock"], b: ["unblock"] });
    settled(l, l);
    assert.equal(focus.name, "a.unblock", "the same one again");
    focus = l;
    l.set({ b: ["unblock"] });
    settled(l, l);
    assert.equal(l.left, 1);
    assert.equal(focus, l, "on none of its cells");
    settled(l, l);
    assert.equal(focus.name, "b.unblock", "Tab in again");
});

test("another list's row isn't its own", () => {
    const l = listOf({}), other = listOf({ a: ["n"] });
    settled(l, other.rows[0]);
    assert.equal(l.left, 0);
    assert.equal(keyPressed(l, key("Key_Return"), l, false, () => {}), false);
});

test("a cell with the focus is left alone", () => {
    const l = listOf({ a: ["n", "h"] });
    goTo(l, 0, 1);
    l.at = "";
    settled(l, focus);
    assert.equal(focus.name, "a.h");
});

test("Enter and Space press once; a held key's repeats don't; other keys pass", () => {
    const l = listOf({ a: ["n"] });
    assert.equal(press(l, "Key_Return"), false, "nothing under it yet");
    settled(l, focus);
    pressed.length = 0;
    assert.ok(press(l, "Key_Return") && press(l, "Key_Space"));
    assert.ok(press(l, "Key_Enter", false, key("Key_Enter", 0, true)));
    assert.deepEqual(pressed, ["a.n", "a.n"]);
    assert.equal(press(l, "Key_Down", false, key("Key_Down", Q.ControlModifier)), false);
    assert.equal(keyPressed(l, { key: 65, modifiers: 0 }, focus, false, () => {}), false);
});
