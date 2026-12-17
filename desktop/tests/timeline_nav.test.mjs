// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Teams' jump buttons and Ctrl+J in a chat (desktop/qml/timeline_nav.mjs,
// TASK-0614). `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import * as N from "../qml/timeline_nav.mjs";

const view = o => Object.assign({ lowest: 0, atNewest: true, lastRead: -1, lastReadSeen: false, filled: true, newestTime: 0 }, o);

test("Jump to newest shows after landing on the last read message, until the newest is on show", () => {
    let s = Object.assign(N.opened(), { landed: true, openedUnread: true });
    // Landed on the line (row 12) with the newest off screen.
    s = N.update(s, view({ lowest: 8, atNewest: false, lastRead: 12, lastReadSeen: true }), true);
    assert.equal(s.newestShown, true);
    assert.equal(s.lastReadShown, false, "never with take me to: Last read message");
    // Scrolled down to the newest: it goes, and stays gone this visit.
    s = N.update(s, view({ lowest: 0, atNewest: true, lastRead: 12 }), true);
    assert.equal(s.newestShown, false);
    s = N.update(s, view({ lowest: 9, atNewest: false, lastRead: 12 }), true);
    assert.equal(s.newestShown, false);
});

test("Jump to newest never shows without landing on the last read message (Teams' newest-button flag is off)", () => {
    const s = N.update(N.opened(), view({ lowest: 20, atNewest: false }), true);
    assert.equal(s.newestShown, false);
    // Nor before the rows are in.
    const t = N.update(Object.assign(N.opened(), { landed: true }), view({ lowest: 8, atNewest: false, filled: false }), true);
    assert.equal(t.newestShown, false);
});

test("the row above the newest on show counts as the newest on show", () => {
    assert.equal(N.latestInView(view({ lowest: 1, atNewest: false })), true);
    assert.equal(N.latestInView(view({ lowest: 2, atNewest: false })), false);
    assert.equal(N.latestInView(view({ lowest: 2, atNewest: false, lastRead: 1 })), true);
});

test("Jump to last read: take me to the newest, the chat opened unread, its line off screen", () => {
    let s = Object.assign(N.opened(), { openedUnread: true });
    s = N.update(s, view({ lastRead: 20, lastReadSeen: false }), false);
    assert.equal(s.lastReadShown, true);
    // The line comes into view: gone, and not back when it scrolls off.
    s = N.update(s, view({ lowest: 15, atNewest: false, lastRead: 20, lastReadSeen: true }), false);
    assert.equal(s.lastReadShown, false);
    s = N.update(s, view({ lastRead: 20, lastReadSeen: false }), false);
    assert.equal(s.lastReadShown, false);
});

test("Jump to last read never shows for a chat that opened read, or with no line", () => {
    assert.equal(N.update(N.opened(), view({ lastRead: 20 }), false).lastReadShown, false);
    assert.equal(N.update(Object.assign(N.opened(), { openedUnread: true }), view({ lastRead: -1 }), false).lastReadShown, false);
});

test("New messages: others' messages arriving away from the newest, gone once seen", () => {
    const t = ms => new Date(ms).toISOString();
    let s = N.opened();
    s = N.arrived(s, [{ mine: false, kind: "message", time: t(5000) }, { mine: true, kind: "message", time: t(6000) }, { mine: false, kind: "event", time: t(7000) }], false);
    assert.deepEqual(s.incoming, [5000]);
    assert.equal(N.newMessagesShown(s, view({ lowest: 10, atNewest: false })), true);
    // Not while at the newest (the view follows new messages there).
    assert.deepEqual(N.arrived(N.opened(), [{ mine: false, kind: "message", time: t(5000) }], true).incoming, []);
    // Scrolled until it is on show.
    s = N.update(s, view({ lowest: 0, atNewest: false, newestTime: 5000 }), true);
    assert.deepEqual(s.incoming, []);
});

test("New messages never shows with Jump to newest", () => {
    const s = Object.assign(N.opened(), { incoming: [5000], newestShown: true });
    assert.equal(N.newMessagesShown(s, view({ lowest: 10, atNewest: false })), false);
});

test("Ctrl+J goes between the last read message and the newest as Teams'", () => {
    // No line: the newest.
    assert.equal(N.ctrlJ(view({ lowest: 30, atNewest: false }), true), "newest");
    // At the newest: back to the last read.
    assert.equal(N.ctrlJ(view({ lastRead: 12 }), true), "lastRead");
    // Above the line: the newest.
    assert.equal(N.ctrlJ(view({ lowest: 20, atNewest: false, lastRead: 12 }), true), "newest");
    // On or below the line, short of the newest: by the setting.
    assert.equal(N.ctrlJ(view({ lowest: 8, atNewest: false, lastRead: 12, lastReadSeen: true }), true), "newest");
    assert.equal(N.ctrlJ(view({ lowest: 8, atNewest: false, lastRead: 12, lastReadSeen: true }), false), "lastRead");
});
