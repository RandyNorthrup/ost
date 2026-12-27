// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Store header update badge helpers (desktop/qml/store_updates.mjs, TASK-0722).
import { test } from "node:test";
import assert from "node:assert/strict";
import {
    normalize,
    fromManageApps,
    parseReply,
    pruneSeen,
    reconcileSeen,
    unseenCount,
} from "../qml/store_updates.mjs";

test("normalize deduplicates, lowercases ids, drops incomplete entries and sorts", () => {
    assert.deepEqual(
        normalize([
            { id: "App-B", version: "2.0" },
            { id: "app-b", version: "2.0" },
            { id: "App-A", version: "1.1" },
            { id: "", version: "1.0" },
            { id: "App-C", version: "" },
            null,
        ]),
        [
            { id: "app-a", version: "1.1" },
            { id: "app-b", version: "2.0" },
        ],
    );
});

test("parseReply rejects errors, malformed JSON, and missing updates array", () => {
    assert.deepEqual(parseReply("{bad"), { ok: false });
    assert.deepEqual(parseReply(JSON.stringify({ error: "503" })), { ok: false });
    assert.deepEqual(parseReply(JSON.stringify({ count: 2 })), { ok: false });
    assert.deepEqual(
        parseReply(JSON.stringify({
            account: "8:orgid:Alice",
            updates: [{ id: "App-A", version: "2.0" }],
            seen: [{ id: "App-A", version: "2.0" }],
        })),
        {
            ok: true,
            account: "8:orgid:alice",
            updates: [{ id: "app-a", version: "2.0" }],
            seen: [{ id: "app-a", version: "2.0" }],
        },
    );
});

test("new update after Manage your apps was opened counts only the new update", () => {
    const a2 = { id: "app-a", version: "2.0" };
    const b3 = { id: "app-b", version: "3.0" };
    const c1 = { id: "app-c", version: "1.5" };
    const seen = [a2];
    assert.equal(unseenCount([a2], seen), 0);
    assert.equal(unseenCount([a2, b3], seen), 1);
    assert.equal(unseenCount([a2, b3, c1], seen), 2);
});

test("removed or updated apps are pruned and replacement updates count", () => {
    const a2 = { id: "app-a", version: "2.0" };
    const a21 = { id: "app-a", version: "2.1" };
    const b3 = { id: "app-b", version: "3.0" };
    assert.deepEqual(pruneSeen([a2], [b3]), []);
    assert.equal(unseenCount([b3], reconcileSeen([a2], [], [b3])), 1);
    assert.equal(unseenCount([a21], reconcileSeen([a2], [a2], [a21])), 1);
    assert.deepEqual(reconcileSeen([a2], null, [a2, b3]), [a2]);
});

test("fromManageApps extracts only apps with update and update_version", () => {
    assert.deepEqual(
        fromManageApps([
            { id: "App-1", update: true, update_version: "2.0" },
            { id: "App-2", update: false, update_version: "" },
            { id: "App-3", update: true, update_version: "" },
        ]),
        [{ id: "app-1", version: "2.0" }],
    );
});
