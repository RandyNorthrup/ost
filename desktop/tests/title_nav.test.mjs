// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// The title bar's history and slash commands (TASK-0632).
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { HISTORY_MAX, samePlace, visit, backPlaces, forwardPlaces, SLASH_COMMANDS, slashMatches } from "../qml/title_nav.mjs";

const chat = id => ({ view: "chat", chatId: id, page: "" });
const settings = page => ({ view: "settings", chatId: "", page: page });

test("places: apps, chats and Settings pages", () => {
    assert.ok(samePlace(chat("a"), chat("a")));
    assert.ok(!samePlace(chat("a"), chat("b")));
    // A chat's or channel's tab is a place of its own ("Chat > Shared").
    assert.ok(!samePlace(chat("a"), Object.assign(chat("a"), { tab: "Shared" })));
    assert.ok(samePlace(Object.assign(chat("a"), { tab: "" }), chat("a")));
    assert.ok(samePlace({ view: "calendar" }, { view: "calendar" }));
    assert.ok(!samePlace(settings("general"), settings("privacy")));
    assert.ok(!samePlace(null, chat("a")));
});

test("history keeps Teams' 10 places and drops what's ahead on a new visit", () => {
    let h = { stack: [], index: -1 };
    for (let i = 0; i < 14; i++) h = visit(h.stack, h.index, chat("c" + i));
    assert.equal(HISTORY_MAX, 10);
    assert.equal(h.stack.length, 10);
    assert.equal(h.stack[0].chatId, "c4");
    assert.equal(h.index, 9);
    // The same place again changes nothing.
    assert.deepEqual(visit(h.stack, h.index, chat("c13")), h);
    // Back three, then somewhere new: the three ahead go.
    h = visit(h.stack, 6, settings("privacy"));
    assert.equal(h.stack.length, 8);
    assert.deepEqual(h.stack[7], settings("privacy"));
});

test("the menus list the places nearest first with their indexes", () => {
    const stack = [chat("a"), { view: "onedrive" }, settings("general"), settings("privacy"), chat("b")];
    assert.deepEqual(backPlaces(stack, 3).map(p => p.index), [2, 1, 0]);
    assert.deepEqual(forwardPlaces(stack, 3).map(p => p.index), [4]);
    assert.deepEqual(backPlaces(stack, 0), []);
    assert.deepEqual(forwardPlaces(stack, 4), []);
});

test("slash commands in Teams' order, narrowed by what's typed", () => {
    assert.deepEqual(SLASH_COMMANDS.map(c => c.name), ["goto", "available", "chat", "call", "away", "busy", "dnd", "brb", "offline"]);
    const apps = [{ name: "Praise" }, { name: "Power BI" }, { name: "Weather" }];
    assert.deepEqual(slashMatches("/", SLASH_COMMANDS, apps).map(c => c.name).length, 12);
    assert.deepEqual(slashMatches("/go", SLASH_COMMANDS, apps).map(c => c.name), ["goto"]);
    assert.deepEqual(slashMatches("/B", SLASH_COMMANDS, apps).map(c => c.name), ["busy", "brb"]);
    assert.deepEqual(slashMatches("/p", SLASH_COMMANDS, apps).map(c => c.name), ["Praise", "Power BI"]);
    assert.deepEqual(slashMatches("/zz", SLASH_COMMANDS, apps), []);
    const status = Object.fromEntries(SLASH_COMMANDS.filter(c => c.status).map(c => [c.name, c.status]));
    assert.deepEqual(status, { available: "Available", away: "Away", busy: "Busy", dnd: "DoNotDisturb", brb: "BeRightBack", offline: "Offline" });
});

test("an app still opening becomes the place it opens", () => {
    let h = visit([], -1, { view: "chat", chatId: "" });
    h = visit(h.stack, h.index, { view: "chat", chatId: "a" });
    assert.deepEqual(h.stack.map(p => p.chatId), ["a"]);
    h = visit(h.stack, h.index, { view: "settings", page: "" });
    h = visit(h.stack, h.index, { view: "settings", page: "privacy" });
    assert.deepEqual(h.stack.map(p => p.view + ":" + (p.page || p.chatId)), ["chat:a", "settings:privacy"]);
    assert.equal(h.index, 1);
});

// Main.qml keeps its history in NavHistory.qml and tells it each change
// the way tst_nav_history.qml drives it: the app bar's change through
// appChanged (Chat counts once the chat it opens on is selected: TASK-1241),
// a chat's change a turn later. No handler records the switch itself.
test("Main.qml: the app bar's change and a chat's go through NavHistory as its test drives them", () => {
    const main = readFileSync(new URL("../qml/Main.qml", import.meta.url), "utf8");
    assert.match(main, /NavHistory \{ id: nav; function here\(\) \{ return window\.navCurrent\(\) \} \}/);
    const changed = main.match(/\n {8}onCurrentChanged: \{\n([\s\S]*?)\n {8}\}/);
    assert.ok(changed, "the app bar's onCurrentChanged");
    assert.match(changed[1], /^ +nav\.appChanged\(current\)$/m);
    assert.doesNotMatch(changed[1], /navRecord|nav\.record/);
    assert.match(main, /function onCurrentChatIdChanged\(\) \{ Qt\.callLater\(window\.navRecord\) \}/);
    assert.match(main, /function navRecord\(\) \{ nav\.record\(\) \}/);
    assert.doesNotMatch(main, /\bnavStack = |\bnavIndex = (?!i\b)/, "only NavHistory changes the history (Back and Forward set navIndex = i)");
});
