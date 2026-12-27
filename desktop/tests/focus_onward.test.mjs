// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// A view that went with the keyboard in it (focus_onward.mjs, TASK-0857).
import test from "node:test";
import assert from "node:assert/strict";
import { leave } from "../qml/focus_onward.mjs";

globalThis.Qt = { TabFocusReason: 1 };

/// Items of these names in one Tab chain, those of `inside` in the view.
function chain(names, inside) {
    const view = { parent: null }, got = [];
    const all = names.map(name => ({ name, activeFocusOnTab: name !== "holder", parent: inside.includes(name) ? view : null, forceActiveFocus: () => got.push(name) }));
    all.forEach((it, i) => { it.nextItemInFocusChain = () => all[(i + 1) % all.length]; });
    return { view, got, item: name => all.find(it => it.name === name) };
}

test("on to the first stop after the view", () => {
    const c = chain(["before", "join", "close", "after"], ["join", "close"]);
    leave(c.view, c.item("join"));
    assert.deepEqual(c.got, ["after"]);
});

test("not onto what only holds the view", () => {
    const c = chain(["join", "holder", "after"], ["join"]);
    leave(c.view, c.item("join"));
    assert.deepEqual(c.got, ["after"]);
});

test("past the last stop, round to the first", () => {
    const c = chain(["before", "join", "close"], ["join", "close"]);
    leave(c.view, c.item("close"));
    assert.deepEqual(c.got, ["before"]);
});

test("a focus elsewhere, or none, stays", () => {
    const c = chain(["before", "join"], ["join"]);
    leave(c.view, c.item("before"));
    leave(c.view, null);
    assert.deepEqual(c.got, []);
});

test("nowhere else to go", () => {
    const c = chain(["join", "close"], ["join", "close"]);
    leave(c.view, c.item("join"));
    assert.deepEqual(c.got, []);
    leave(c.view, { parent: c.view, nextItemInFocusChain: () => null });
    assert.deepEqual(c.got, []);
});
