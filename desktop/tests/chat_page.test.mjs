// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// The chat list's paging (desktop/qml/chat_page.js, GitHub #283), with
// Node's own test runner: `node --test desktop/tests/`. The cases are what
// Teams desktop did on testpc1 on 2026-12-07 (ost-test1, whose Chats page
// is 20 chats long).
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import vm from "node:vm";

const SOURCE = readFileSync(new URL("../qml/chat_page.js", import.meta.url), "utf8")
    .replace(/^\.pragma library\s*$/m, "");
const lib = {};
vm.runInNewContext(SOURCE + "\nObject.assign(out, { page, noteOpened });", { out: lib });
const { page, noteOpened } = lib;

// 20 chats on the page, then three older meeting chats and two more.
const chats = [];
for (let i = 0; i < 20; i++) chats.push({ id: `chat${i}` });
chats.push({ id: "m513" }, { id: "m506" }, { id: "q16" }, { id: "old1", unread: true }, { id: "old2", unread: true, muted: true });
const ids = p => Array.from(p.shown, c => c.id);

test("the first page and See more", () => {
    const p = page(chats, 20, "chat3", []);
    assert.deepEqual(ids(p), chats.slice(0, 20).map(c => c.id));
    assert.equal(p.more, 5);
    // Unread and not muted.
    assert.equal(p.count, 1);
});

test("a meeting chat opened from search shows under the page while open", () => {
    const p = page(chats, 20, "m513", []);
    assert.deepEqual(ids(p).slice(20), ["m513"]);
    assert.equal(p.more, 4);
});

test("it stays after another chat is opened (the issue: it used to go)", () => {
    let opened = noteOpened(chats, 20, "m513", []);
    assert.deepEqual(Array.from(opened), ["m513"]);
    // Then "OST group test", on the page: nothing more held.
    opened = noteOpened(chats, 20, "chat2", opened);
    assert.deepEqual(Array.from(opened), ["m513"]);
    const p = page(chats, 20, "chat2", opened);
    assert.deepEqual(ids(p).slice(20), ["m513"]);
    assert.equal(p.more, 4);
});

test("several stay, in the order they were opened, not the list's order", () => {
    // Teams: 513, then Q16, then 506 (506 is the more recent of the two).
    let opened = [];
    for (const id of ["m513", "q16", "m506"]) opened = noteOpened(chats, 20, id, opened);
    const p = page(chats, 20, "chat2", opened);
    assert.deepEqual(ids(p).slice(20), ["m513", "q16", "m506"]);
    assert.equal(p.more, 2);
    // Opening one of them again doesn't move it or add it twice.
    assert.equal(noteOpened(chats, 20, "q16", opened), opened);
    assert.deepEqual(ids(page(chats, 20, "q16", opened)).slice(20), ["m513", "q16", "m506"]);
});

test("a held chat that reached the page shows once, in its place", () => {
    const moved = [{ id: "m513" }].concat(chats.filter(c => c.id !== "m513"));
    const p = page(moved, 20, "chat2", ["m513"]);
    assert.equal(ids(p).filter(id => id === "m513").length, 1);
    assert.equal(ids(p)[0], "m513");
});

test("See more takes held chats into the page", () => {
    const p = page(chats, 45, "chat2", ["m513"]);
    assert.equal(p.shown.length, chats.length);
    assert.equal(p.more, 0);
});

test("held chats the list no longer has (hidden, filtered out) aren't shown", () => {
    const p = page(chats.filter(c => c.id !== "m513"), 20, "chat2", ["m513"]);
    assert.equal(p.shown.length, 20);
});

test("chats on the page and unknown ids aren't held", () => {
    assert.deepEqual(Array.from(noteOpened(chats, 20, "chat19", [])), []);
    assert.deepEqual(Array.from(noteOpened(chats, 20, "nowhere", [])), []);
    assert.deepEqual(Array.from(noteOpened(chats, 20, "", [])), []);
});
