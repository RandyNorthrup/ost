// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
//
// Who a classic event form's two presenter fields offer
// (desktop/qml/event_people.mjs, TASK-0831): `node --test desktop/tests/`.
import test from "node:test";
import assert from "node:assert/strict";
import { isExternal, offered } from "../qml/event_people.mjs";

const mine = { name: "Mine", userType: "ADUser", tenantId: "t1" };
const guest = { name: "Guest", userType: "Guest", tenantId: "t1" };
const other = { name: "Other", userType: "ADUser", tenantId: "t2" };
const bare = { name: "Bare", userType: "ADUser", tenantId: "" };

test("guests and other organizations' people are external", () => {
    assert.deepEqual([mine, guest, other, bare].map(p => isExternal(p, "t1")), [false, true, true, false]);
    // Your organization not known yet: only a guest is told apart.
    assert.deepEqual([mine, guest, other].map(p => isExternal(p, "")), [false, true, false]);
});

test("each field offers its own, and nobody is in both", () => {
    const all = [mine, guest, other, bare];
    assert.deepEqual(offered(all, "org", "t1"), [mine, bare]);
    assert.deepEqual(offered(all, "outside", "t1"), [guest, other]);
    assert.deepEqual(offered(all, "", "t1"), all);
});
