// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// OneDrive's tiles and their pictures (TASK-0470): a picture that comes
// in updates only the tiles showing that file, and tiles are laid out as
// rows so only the rows on screen are built. `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import * as Thumbs from "../qml/thumb_store.mjs";
import * as L from "../qml/onedrive_layout.mjs";

// 300 tiles, each watching its own file's picture (what the tiles on
// screen do), and how often any tile hears of a picture.
function tiles(store, n) {
    const heard = new Array(n).fill(0);
    const shown = new Array(n).fill("");
    const stop = [];
    for (let i = 0; i < n; i++) {
        stop.push(Thumbs.watch(store, "id" + i, p => { heard[i]++; shown[i] = p; }));
    }
    return { heard, shown, stop };
}

test("one picture reaches only its own tile", () => {
    const store = Thumbs.create();
    const t = tiles(store, 300);
    const paths = store.paths;
    assert.equal(Thumbs.deliver(store, "id42", "file:///t/42.jpg"), 1);
    assert.equal(t.heard.reduce((a, b) => a + b, 0), 1, "no other tile hears of it");
    assert.equal(t.shown[42], "file:///t/42.jpg");
    assert.equal(store.paths, paths, "the store is not copied");
});

test("N pictures cost N tile updates, not N × N", () => {
    for (const n of [10, 300, 3000]) {
        const store = Thumbs.create();
        const t = tiles(store, n);
        for (let i = 0; i < n; i++) Thumbs.deliver(store, "id" + i, "file:///t/" + i + ".jpg");
        const updates = t.heard.reduce((a, b) => a + b, 0);
        assert.equal(updates, n, `${n} pictures: ${updates} updates`);
        assert.ok(t.heard.every(h => h === 1));
    }
});

test("a tile made later finds the picture that came in; one scrolled away hears nothing", () => {
    const store = Thumbs.create();
    const t = tiles(store, 3);
    t.stop[1]();
    assert.equal(Thumbs.deliver(store, "id1", "file:///t/1.jpg"), 0);
    assert.equal(t.heard[1], 0);
    assert.equal(Thumbs.path(store, "id1"), "file:///t/1.jpg");
    assert.equal(Thumbs.path(store, "nope"), "");
});

test("each picture is asked for once, and again after a failure", () => {
    const store = Thumbs.create();
    assert.equal(Thumbs.claim(store, "a"), true);
    assert.equal(Thumbs.claim(store, "a"), false);
    Thumbs.release(store, "a");
    assert.equal(Thumbs.claim(store, "a"), true);
    Thumbs.deliver(store, "b", "file:///b.jpg");
    assert.equal(Thumbs.claim(store, "b"), false, "one that came in isn't asked for");
    assert.equal(Thumbs.claim(store, ""), false);
});

test("tile rows: folders first, files from a new row 40 below", () => {
    const items = [{ is_folder: true }, { is_folder: true }, { is_folder: true }]
        .concat(Array.from({ length: 11 }, () => ({ is_folder: false })));
    // A 1000 px card fits 5 (5 × 176 + 4 × 8 = 912).
    assert.equal(L.tileColumns(1000), 5);
    assert.equal(L.tileColumns(100), 1);
    const rows = L.tileRows(items, 5);
    assert.deepEqual(rows.map(r => r.items.length), [3, 5, 5, 1]);
    assert.deepEqual(rows.map(r => r.top), [0, 40, 0, 0]);
    // The folders' only row and the files' last have no gap under them.
    assert.deepEqual(rows.map(r => r.height), [171, 40 + 171 + 8, 179, 171]);
    // As tall as the Column of two Flows it replaces: 171, 40, 3 rows.
    assert.equal(rows.reduce((a, r) => a + r.height, 0), 171 + 40 + 3 * 171 + 2 * 8);
    assert.deepEqual(L.tileRows([], 5), []);
    assert.deepEqual(L.tileRows([{ is_folder: false }], 5).map(r => r.top), [0]);
});
