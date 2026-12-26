// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// F6's sections (section_cycle.mjs, TASK-1111). `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { cycle, within, inPopup } from "../qml/section_cycle.mjs";

// A stand-in for the window: items with a parent, visible or not, and the
// one with the keyboard.
function scene() {
    const s = { focus: null };
    s.item = (name, parent, visible = true) => ({ name, parent, visible, toString: () => name + "(0x1)" });
    s.root = s.item("QQuickRootItem", null);
    s.section = (name, visible = true, takes = true) => {
        const root = s.item(name, s.root, visible), inner = s.item(name + ".first", root);
        return [root, () => { if (takes) s.focus = inner; }];
    };
    return s;
}

test("F6 goes to each section in turn and round, Shift+F6 back", () => {
    const s = scene();
    const list = ["search", "rail", "pane", "toolbar", "grid"].map(n => s.section(n));
    const seen = [];
    for (let i = 0; i < 6; i++) seen.push(cycle(list, () => s.focus, 1).parent.name);
    assert.deepEqual(seen, ["search", "rail", "pane", "toolbar", "grid", "search"]);
    const back = [];
    for (let i = 0; i < 3; i++) back.push(cycle(list, () => s.focus, -1).parent.name);
    assert.deepEqual(back, ["grid", "toolbar", "pane"]);
});

test("a section not shown, or one that doesn't take the keyboard, is passed over", () => {
    const s = scene();
    const list = [s.section("search"), s.section("rail"), s.section("pane", false), s.section("toolbar", true, false), s.section("grid"), null];
    s.focus = list[1][0];
    assert.equal(cycle(list, () => s.focus, 1).parent.name, "grid");
    assert.equal(cycle(list, () => s.focus, 1).parent.name, "search");
});

test("the keyboard in a popup (a menu, a dialog) stays there", () => {
    const s = scene();
    const overlay = s.item("QQuickOverlay", s.root), menu = s.item("QQuickPopupItem", overlay), entry = s.item("MenuItem", menu);
    const list = [s.section("search"), s.section("rail")];
    s.focus = entry;
    assert.ok(inPopup(entry));
    assert.equal(cycle(list, () => s.focus, 1), null);
    assert.equal(cycle(list, () => s.focus, -1), null);
    assert.equal(s.focus, entry);
});

test("within is the item or inside it", () => {
    const s = scene();
    const a = s.item("a", s.root), b = s.item("b", a);
    assert.ok(within(b, a) && within(a, a) && !within(a, b) && !within(null, a));
});
