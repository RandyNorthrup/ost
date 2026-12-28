// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// A list's mark kept by its item's key (TASK-1272).
import { test } from "node:test";
import assert from "node:assert/strict";
import { at, enter, moved } from "../qml/mark_key.mjs";

const mri = (p) => p.mri;
const rows = (...names) => names.map((n) => ({ mri: "8:orgid:" + n, name: n }));

test("the mark follows its item wherever a new answer puts it", () => {
    assert.equal(at(rows("dee", "dev"), "8:orgid:dev", mri), 1);
    assert.equal(at(rows("dan", "dot", "dev"), "8:orgid:dev", mri), 2);
    assert.deepEqual(enter(rows("dan", "dot", "dev"), "8:orgid:dev", mri), { take: 2 });
});

test("gone: Enter marks the first, it acts on nobody", () => {
    assert.equal(at(rows("dan", "dee"), "8:orgid:dev", mri), -1);
    assert.deepEqual(enter(rows("dan", "dee"), "8:orgid:dev", mri), { mark: 0 });
});

test("no mark: the first, or nothing when the list says so", () => {
    assert.equal(at(rows("dan"), "", mri), -1);
    assert.deepEqual(enter(rows("dan", "dee"), "", mri), { take: 0 });
    assert.equal(enter(rows("dan", "dee"), "", mri, false), null);
});

test("no rows: nothing to act on", () => {
    assert.equal(enter([], "8:orgid:dev", mri), null);
    assert.equal(enter([], "", mri), null);
    assert.equal(enter(undefined, "", mri), null);
    assert.equal(at(undefined, "x", mri), -1);
});

test("a hover marks only when the pointer moved", () => {
    assert.equal(moved(null, { x: 5, y: 5 }), false, "the first point is only seen");
    assert.equal(moved({ x: 5, y: 5 }, { x: 5, y: 5 }), false, "a row made under a still pointer");
    assert.equal(moved({ x: 5, y: 5 }, { x: 5, y: 6 }), true);
});
