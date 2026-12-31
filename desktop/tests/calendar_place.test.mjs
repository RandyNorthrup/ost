// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Which calendar a calendar action's answer belongs to
// (desktop/qml/calendar_place.mjs, TASK-0414): the main window's calendar
// and the Calendar window's (Open in new window) share one backend, whose
// answers come back in any order. `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import * as P from "../qml/calendar_place.mjs";

test("a window's actions carry its key, the rest of the args untouched", () => {
    const key = P.windowKey(3);
    assert.equal(key, "calwin:3");
    assert.deepEqual(JSON.parse(P.tag(JSON.stringify({ id: "AAMk", patch: { showAs: "free" } }), key)),
                     { id: "AAMk", patch: { showAs: "free" }, _from: "calwin:3" });
    // Args that aren't an object become one.
    assert.deepEqual(JSON.parse(P.tag("", key)), { _from: "calwin:3" });
    assert.deepEqual(JSON.parse(P.tag("[1]", key)), { _from: "calwin:3" });
    assert.deepEqual(JSON.parse(P.tag("not json", key)), { _from: "calwin:3" });
});

test("an answer goes to the calendar that asked, whatever order answers come in", () => {
    const win = P.windowKey(1);
    // The main window's own (and Main's Meet now, an agent's meeting, …).
    assert.equal(P.route("", win), "main");
    assert.equal(P.route("", ""), "main");
    // The window's, while it's open.
    assert.equal(P.route(win, win), "window");
    // A window that has closed (or an older one): nobody's.
    assert.equal(P.route(win, ""), "none");
    assert.equal(P.route(P.windowKey(2), win), "none");
});

// TASK-1091: a closed Calendar window's new meeting whose options weren't
// set is still said (in the main window's calendar, Main.qml); its other
// answers go nowhere.
test("a new meeting's options not set outlive its window", () => {
    const failed = JSON.stringify({ joinUrl: "J", subject: "Plan", set: [], failed: ["AutoAdmittedUsers"], error: "500", picks: { AutoAdmittedUsers: "OrganizerOnly" } });
    assert.equal(P.outlivesWindow("newMeetingOptions", failed), true);
    assert.equal(P.outlivesWindow("retryMeetingOptions", failed), true);
    assert.equal(P.outlivesWindow("newMeetingOptions", JSON.stringify({ joinUrl: "J", set: ["AutoAdmittedUsers"], failed: [] })), false);
    // (Gone or changed: said too, so its line doesn't wait for a Try again.)
    assert.equal(P.outlivesWindow("newMeetingOptions", JSON.stringify({ joinUrl: "J", failed: [], gone: true })), true);
    assert.equal(P.outlivesWindow("retryMeetingOptions", JSON.stringify({ joinUrl: "J", failed: [], changed: true })), true);
    // The schedule answer itself no longer carries them: the form closed at once.
    assert.equal(P.outlivesWindow("schedule", failed), false);
    assert.equal(P.outlivesWindow("update", failed), false);
    assert.equal(P.outlivesWindow("newMeetingOptions", "not json"), false);
    assert.equal(P.outlivesWindow("newMeetingOptions", ""), false);
});

// TASK-1358: the view shows one meeting's page after another, so what a
// page asks for carries the page's number as well, and the answer names it.
test("a page's actions carry its number, in the main window's calendar too", () => {
    const win = P.windowKey(3);
    assert.deepEqual(JSON.parse(P.tag(JSON.stringify({ id: "AAMk", _page: 7 }), win)), { id: "AAMk", _from: "calwin:3#7" });
    assert.deepEqual(JSON.parse(P.tag(JSON.stringify({ id: "AAMk", _page: 7 }), "")), { id: "AAMk", _from: "#7" });
    assert.deepEqual(JSON.parse(P.tag(JSON.stringify({ id: "AAMk" }), "")), { id: "AAMk" });
    assert.equal(P.pageOf("calwin:3#7"), 7);
    assert.equal(P.pageOf("#7"), 7);
    // (Asked for by no page.)
    assert.equal(P.pageOf("calwin:3"), 0);
    assert.equal(P.pageOf(""), 0);
    assert.equal(P.pageOf(undefined), 0);
});

test("the page doesn't change which calendar an answer goes to", () => {
    const win = P.windowKey(1);
    assert.equal(P.route("#7", win), "main");
    assert.equal(P.route("#7", ""), "main");
    assert.equal(P.route(win + "#7", win), "window");
    assert.equal(P.route(win + "#7", ""), "none");
    assert.equal(P.route(P.windowKey(2) + "#7", win), "none");
});

// Both windows' calendars send their actions through tag() and give the
// answer's page on: without either, a page takes every answer again.
test("both calendars tag what they ask for and pass the page on", () => {
    const qml = f => readFileSync(new URL("../qml/" + f, import.meta.url), "utf8");
    const main = qml("Main.qml"), win = qml("CoreAppWindow.qml");
    assert.match(main, /onCalendarAction: \(op, args\) => calendarBackend\.calendarAction\(op, CalPlace\.tag\(args, ""\)\)/);
    assert.match(main, /calendarView\.actionDone\(op, result, error, CalPlace\.pageOf\(from\)\)/);
    assert.match(win, /onCalendarAction: \(op, args\) => Backends\.calendar\.calendarAction\(op, CalPlace\.tag\(args, win\.calendarKey\)\)/);
    assert.match(win, /actionDone\(op, result, error, CalPlace\.pageOf\(Backends\.calendar\.calendarActionFrom\)\)/);
});
