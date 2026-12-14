// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// The Files tab's "is this answer ours?" check (desktop/qml/channel_files.mjs,
// review H7c): `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { replyIsHere } from "../qml/channel_files.mjs";

const here = { drive_id: "d1", id: "f1" };

test("a load for this channel is shown", () => {
    assert.equal(replyIsHere({ channel: "19:a@thread.tacv2", drive_id: "d1", item_id: "root", items: [] }, "19:a@thread.tacv2", null), true);
});

test("a late load for the channel left before is not", () => {
    assert.equal(replyIsHere({ channel: "19:a@thread.tacv2", items: [{ name: "x" }] }, "19:b@thread.tacv2", here), false);
    assert.equal(replyIsHere({ channel: "19:a@thread.tacv2", error: "Forbidden" }, "19:b@thread.tacv2", here), false);
});

test("a change's reload is shown for the folder open here only", () => {
    assert.equal(replyIsHere({ drive_id: "d1", item_id: "f1", items: [] }, "19:b@thread.tacv2", here), true);
    assert.equal(replyIsHere({ drive_id: "d1", item_id: "f2", items: [] }, "19:b@thread.tacv2", here), false);
    assert.equal(replyIsHere({ drive_id: "d1", item_id: "f1", items: [] }, "19:b@thread.tacv2", null), false);
    assert.equal(replyIsHere({}, "19:b@thread.tacv2", here), false);
    assert.equal(replyIsHere(null, "19:b@thread.tacv2", here), false);
});
