// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// A Flickable follows the keyboard's focus (focus_scroll.mjs, TASK-0857).
import test from "node:test";
import assert from "node:assert/strict";
import { reveal } from "../qml/focus_scroll.mjs";

function view(contentY) {
    const contentItem = { parent: null };
    return { contentItem, contentY, height: 100, contentHeight: 500, originY: 0, topMargin: 0, bottomMargin: 0 };
}
const at = (flick, y, height) => ({ parent: flick.contentItem, height, mapToItem: () => ({ x: 0, y }) });

test("an item in sight scrolls nothing", () => {
    const f = view(50);
    reveal(f, at(f, 70, 20));
    assert.equal(f.contentY, 50);
});

test("an item below or above comes just into sight, with a margin", () => {
    const f = view(0);
    reveal(f, at(f, 200, 20));
    assert.equal(f.contentY, 128);
    reveal(f, at(f, 40, 20));
    assert.equal(f.contentY, 32);
});

test("never past either end", () => {
    const f = view(50);
    reveal(f, at(f, 2, 20));
    assert.equal(f.contentY, 0);
    reveal(f, at(f, 480, 20));
    assert.equal(f.contentY, 400);
    const short = { ...view(0), contentHeight: 60 };
    reveal(short, at(short, 50, 10));
    assert.equal(short.contentY, 0);
});

test("the ends of a list whose content doesn't start at 0, and its margins", () => {
    const f = { ...view(-250), originY: -300 };
    reveal(f, at(f, -298, 20));
    assert.equal(f.contentY, -300);
    reveal(f, at(f, 178, 20));
    assert.equal(f.contentY, 100);
    const m = { ...view(50), topMargin: 6, bottomMargin: 5 };
    reveal(m, at(m, 0, 20));
    assert.equal(m.contentY, -6);
    reveal(m, at(m, 480, 20));
    assert.equal(m.contentY, 405);
});

test("an item taller than the view shows from its top", () => {
    const f = view(0);
    reveal(f, at(f, 200, 300));
    assert.equal(f.contentY, 192);
});

test("nothing for an item elsewhere, none, or the content itself", () => {
    const f = view(50);
    reveal(f, { parent: null, height: 20, mapToItem: () => ({ x: 0, y: 400 }) });
    reveal(f, null);
    reveal(f, f.contentItem);
    assert.equal(f.contentY, 50);
});
