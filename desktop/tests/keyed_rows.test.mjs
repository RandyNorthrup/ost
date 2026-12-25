// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// A Repeater's rows kept by message id (desktop/qml/keyed_rows.js,
// TASK-0918), with Node's own test runner: `node --test desktop/tests/`.
// A fake ListModel records what was done to it, and each row's "delegate"
// is the object the model holds: kept rows keep theirs.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import vm from "node:vm";

const SOURCE = readFileSync(new URL("../qml/keyed_rows.js", import.meta.url), "utf8")
    .replace(/^\.pragma library\s*$/m, "");
const lib = {};
vm.runInNewContext(SOURCE + "\nObject.assign(out, { sync, keysOf });", { out: lib });
const { sync, keysOf } = lib;

/// What a QML ListModel offers keyed_rows.js, each row an object of its own
/// (standing in for the delegate made for it).
class FakeModel {
    constructor() { this.rows = []; }
    get count() { return this.rows.length; }
    clear() { this.rows = []; }
    append(items) { for (const it of items) this.rows.push({ ...it }); }
    insert(i, it) { this.rows.splice(i, 0, { ...it }); }
    remove(i) { this.rows.splice(i, 1); }
    get(i) { return this.rows[i]; }
    setProperty(i, k, v) { this.rows[i][k] = v; }
}

const reply = (id, text, extra = {}) => ({ id, text, ...extra });

test("a new reply keeps the other rows (and an edit open in one)", () => {
    const model = new FakeModel(), store = new Map(), state = {};
    sync(model, store, state, [reply("1", "a"), reply("2", "b")], "thread");
    const editing = model.get(0);
    const r = sync(model, store, state, [reply("1", "a"), reply("2", "b"), reply("3", "c")], "thread");
    assert.deepEqual({ ...r }, { fresh: false, added: 1, changed: 0, removed: 0 });
    assert.equal(model.get(0), editing);
    assert.deepEqual(model.rows.map(x => x.rowKey), ["1", "2", "3"]);
    assert.equal(store.get("3").text, "c");
});

test("a reaction changes its row in place: same row, rowRev up, message read again", () => {
    const model = new FakeModel(), store = new Map(), state = {};
    sync(model, store, state, [reply("1", "a"), reply("2", "b")], "thread");
    const row = model.get(1);
    const r = sync(model, store, state, [reply("1", "a"), reply("2", "b", { reactions: [{ key: "like", count: 1 }] })], "thread");
    assert.deepEqual({ ...r }, { fresh: false, added: 0, changed: 1, removed: 0 });
    assert.equal(model.get(1), row);
    assert.equal(row.rowRev, 1);
    assert.equal(store.get("2").reactions[0].key, "like");
    assert.equal(model.get(0).rowRev, 0);
});

test("the scheduled replies read again (the same list) change nothing", () => {
    const model = new FakeModel(), store = new Map(), state = {};
    const rows = [reply("1", "a"), reply("d1", "later", { scheduled_at: 5 })];
    sync(model, store, state, rows, "thread");
    const kept = model.rows.slice();
    const r = sync(model, store, state, JSON.parse(JSON.stringify(rows)), "thread");
    assert.deepEqual({ ...r }, { fresh: false, added: 0, changed: 0, removed: 0 });
    assert.deepEqual(model.rows, kept);
    assert.ok(model.rows.every((x, i) => x === kept[i]));
});

test("a deleted or sent row goes; the rest stay", () => {
    const model = new FakeModel(), store = new Map(), state = {};
    sync(model, store, state, [reply("1", "a"), reply("2", "b"), reply("3", "c")], "thread");
    const third = model.get(2);
    const r = sync(model, store, state, [reply("1", "a"), reply("3", "c")], "thread");
    assert.deepEqual({ ...r }, { fresh: false, added: 0, changed: 0, removed: 1 });
    assert.equal(model.get(1), third);
    assert.equal(store.has("2"), false);
});

test("another thread, or rows in another order, start afresh", () => {
    const model = new FakeModel(), store = new Map(), state = {};
    sync(model, store, state, [reply("1", "a"), reply("2", "b")], "thread");
    assert.equal(sync(model, store, state, [reply("1", "a"), reply("2", "b")], "other").fresh, true);
    assert.equal(sync(model, store, state, [reply("2", "b"), reply("1", "a")], "other").fresh, true);
    assert.deepEqual(model.rows.map(x => x.rowKey), ["2", "1"]);
    assert.deepEqual([...store.keys()].sort(), ["1", "2"]);
});

test("a repeated id is numbered, so keys stay unique", () => {
    assert.deepEqual(keysOf([{ id: "1" }, { id: "1" }, { id: 2 }, {}]), ["1", "1#2", "2", ""]);
});
