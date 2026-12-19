// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Teams' message grouping (desktop/qml/message_group.mjs, TASK-0615).
// `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { joins, GROUP_GAP_MS } from "../qml/message_group.mjs";

const t0 = Date.UTC(2026, 11, 9, 10, 0, 0);
const msg = (o = {}) => Object.assign({ id: String(o.at || t0), kind: "message", sender: "OST Test 2", sender_mri: "8:orgid:b", mine: false,
                                        time: new Date(o.at || t0).toISOString() }, o);
const after = (ms, o = {}) => msg(Object.assign({ at: t0 + ms }, o));

test("the same person within 5 minutes joins, up to and including 5 minutes", () => {
    assert.equal(joins(msg(), after(60000)), true);
    assert.equal(joins(msg(), after(GROUP_GAP_MS)), true);
    assert.equal(joins(msg(), after(GROUP_GAP_MS + 1)), false);
    // Out of order (an earlier arrival time) still joins, as Teams'.
    assert.equal(joins(msg(), after(-1000)), true);
});

test("another sender, a call or control row, or a divider breaks the group", () => {
    assert.equal(joins(msg(), after(1000, { sender_mri: "8:orgid:c", sender: "OST Test 3" })), false);
    assert.equal(joins(msg(), after(1000, { kind: "call" })), false);
    assert.equal(joins(msg({ kind: "event" }), after(1000)), false);
    assert.equal(joins(msg(), after(1000, { dayDivider: "Today" })), false);
    assert.equal(joins(msg(), after(1000, { lastRead: true })), false);
    // Same name, another person: the MRI decides.
    assert.equal(joins(msg(), after(1000, { sender_mri: "8:orgid:other" })), false);
});

test("a bot speaking for someone else, or for another app, breaks the group", () => {
    const bot = o => Object.assign({ sender_mri: "28:bot", sender: "Polls" }, o);
    assert.equal(joins(msg(bot({ on_behalf_of: "Ann" })), after(1000, bot({ on_behalf_of: "Bob" }))), false);
    assert.equal(joins(msg(bot({ on_behalf_of: "Ann" })), after(1000, bot({ on_behalf_of: "Ann" }))), true);
    assert.equal(joins(msg(bot({ sender_app: "a" })), after(1000, bot({ sender_app: "b" }))), false);
});

test("a message deleted by an admin stands alone on both sides", () => {
    assert.equal(joins(msg({ admin_deleted: true }), after(1000)), false);
    assert.equal(joins(msg(), after(1000, { admin_deleted: true })), false);
});

test("a missing time, replies, a reply also sent to the channel or a scheduled message break it", () => {
    assert.equal(joins(msg(), after(1000, { time: "" })), false);
    assert.equal(joins(msg({ thread_replies: 2 }), after(1000)), false);
    assert.equal(joins(msg(), after(1000, { shared_in_main: true, root_id: "1" })), false);
    assert.equal(joins(msg(), after(1000, { scheduled_at: t0 + 99999 })), false);
});
