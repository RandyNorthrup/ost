// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// The calendar's layout rules (desktop/qml/calendar_layout.js, TASK-0407),
// with Node's own test runner: `node --test desktop/tests/`. The cases are
// what Teams showed for ost-test1's calendar on 2026-11-29 (Teams on the
// web and desktop, read over CDP).
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import vm from "node:vm";

const SOURCE = readFileSync(new URL("../qml/calendar_layout.js", import.meta.url), "utf8")
    .replace(/^\.pragma library\s*$/m, "");
const lib = {};
vm.runInNewContext(SOURCE + "\nObject.assign(out, { workWeekStart, linesOf, shareLines, tileLines, tileFields, overflowKeys, toolbarLabels, paneOverlay, OVERFLOW_PADDING });", { out: lib, Date });
// Arrays and objects from the script's own realm, as plain ones here.
const plain = v => v instanceof Date || typeof v !== "object" ? v : JSON.parse(JSON.stringify(v));
const L = Object.fromEntries(Object.entries(lib).map(([k, f]) => [k, typeof f === "function" ? (...a) => plain(f(...a)) : f]));

const day = d => [d.getFullYear(), d.getMonth() + 1, d.getDate()].join("-");

test("Work week on a Sunday opens on the coming week", () => {
    assert.equal(day(L.workWeekStart(new Date(2026, 10, 29))), "2026-11-30");
});

test("Work week on a Saturday stays on the week that is ending", () => {
    // Teams: picking Saturday 11/28 shows November 23–27.
    assert.equal(day(L.workWeekStart(new Date(2026, 10, 28))), "2026-11-23");
});

test("Work week on a weekday shows its own week", () => {
    assert.equal(day(L.workWeekStart(new Date(2026, 11, 2, 15, 30))), "2026-11-30");
    assert.equal(day(L.workWeekStart(new Date(2026, 10, 30))), "2026-11-30");
    assert.equal(day(L.workWeekStart(new Date(2026, 11, 4))), "2026-11-30");
});

test("Work week across a month and a year", () => {
    assert.equal(day(L.workWeekStart(new Date(2027, 0, 3))), "2027-1-4");
    assert.equal(day(L.workWeekStart(new Date(2027, 0, 1))), "2026-12-28");
});

test("Work week follows the week's first day and the work days", () => {
    // A Monday-first week: Sunday belongs to the week that is ending.
    assert.equal(day(L.workWeekStart(new Date(2026, 10, 29), 1)), "2026-11-23");
    // Tuesday to Saturday work days.
    assert.equal(day(L.workWeekStart(new Date(2026, 10, 29), 0, [2, 3, 4, 5, 6])), "2026-12-1");
});

test("lines: under one line is none, part of a line is a line", () => {
    assert.equal(L.linesOf(0), 0);
    assert.equal(L.linesOf(15), 0);
    assert.equal(L.linesOf(16), 1);
    assert.equal(L.linesOf(17), 2);
});

const pick = r => [r.subject, r.location, r.organizer, r.organizerInline];

test("an hour-long meeting 163 wide: subject, location, organizer", () => {
    // "Release go/no-go": 75 tall, each field one line.
    assert.deepEqual(pick(L.tileLines(67, { subject: 16, location: 16, organizer: 16 }, { location: true, organizer: true }, false)), [1, 1, 1, false]);
});

test("an hour-long meeting 80 wide: the subject wraps, location and organizer get a line each", () => {
    // "Design review": "Design / review", "Microsoft T", "OST Test 1".
    assert.deepEqual(pick(L.tileLines(67, { subject: 32, location: 48, organizer: 16 }, { location: true, organizer: true }, false)), [2, 1, 1, false]);
});

test("an hour-long appointment 80 wide: the location keeps two lines", () => {
    // "Release prep" (not a meeting): "Release / prep", "Microsoft / Teams".
    assert.deepEqual(pick(L.tileLines(67, { subject: 32, location: 48, organizer: 0 }, { location: true, organizer: false }, false)), [2, 2, 0, false]);
});

test("a 45-minute meeting: the organizer follows the location on its line", () => {
    // "Roadmap planning": 55 tall, "Microsoft Teams Meeting OST Test 1".
    assert.deepEqual(pick(L.tileLines(47, { subject: 16, location: 16, organizer: 16 }, { location: true, organizer: true }, false)), [1, 1, 0, true]);
});

test("a tall event with only a subject gives it every line", () => {
    assert.deepEqual(pick(L.tileLines(147, { subject: 16, location: 0, organizer: 0 }, { location: false, organizer: false }, false)), [9, 0, 0, false]);
});

test("a long event shows each field whole when it fits", () => {
    assert.deepEqual(pick(L.tileLines(147, { subject: 32, location: 48, organizer: 16 }, { location: true, organizer: true }, false)), [2, 3, 1, false]);
});

test("icons at the bottom take the last spare line", () => {
    // Natural lines fill the tile exactly: with the series icon the
    // organizer, the last field, can't give one up (one line), so it stays.
    assert.deepEqual(pick(L.tileLines(67, { subject: 32, location: 16, organizer: 16 }, { location: true, organizer: true }, true)), [2, 1, 1, false]);
    // A two-line location gives one up for the icon.
    assert.deepEqual(pick(L.tileLines(67, { subject: 32, location: 32, organizer: 0 }, { location: true, organizer: false }, true)), [2, 1, 0, false]);
});

test("shareLines takes from the organizer, the location, the subject, then drops them", () => {
    assert.deepEqual(L.shareLines(32, 48, 48, 48, false), { subject: 1, location: 1, organizer: 0 });
    assert.deepEqual(L.shareLines(16, 48, 48, 48, false), { subject: 1, location: 0, organizer: 0 });
    assert.deepEqual(L.shareLines(80, 48, 48, 48, false), { subject: 3, location: 1, organizer: 1 });
});

test("tile fields: past events lose the location, canceled ones both", () => {
    assert.deepEqual(L.tileFields(true, true, true, false, false), { location: true, organizer: true });
    assert.deepEqual(L.tileFields(true, true, true, true, false), { location: false, organizer: true });
    assert.deepEqual(L.tileFields(true, true, true, false, true), { location: false, organizer: false });
    assert.deepEqual(L.tileFields(true, false, true, false, false), { location: true, organizer: false });
});

// Teams' toolbar items at 1280 (CSS px, ost-test1, "Filter applied").
const items = (range, labels) => [
    { key: "toggle", w: 32, p: 3 }, { key: "div1", w: 16, p: 9 },
    { key: "today", w: labels ? 78 : 32, p: 1 }, { key: "nav", w: 64, p: 1 },
    { key: "range", w: range, p: 1 }, { key: "sync", w: 36, p: 3 },
    { key: "view", w: 139, p: 1 }, { key: "filter", w: 151, p: 1 },
    { key: "div2", w: 16, p: 9 }, { key: "meet", w: labels ? 140 : 56, p: 3 }, { key: "new", w: labels ? 120 : 56, p: 3 }];
const room = container => container - L.OVERFLOW_PADDING;

test("toolbar overflow as Teams at 1600, 1400, 1300 and 1200", () => {
    // The toolbar is the frame less the 235 pane and 18 px.
    assert.deepEqual(L.overflowKeys(room(1279), items(266, true), 32), []);
    assert.deepEqual(L.overflowKeys(room(1079), items(266, true), 32), ["filter"]);
    assert.deepEqual(L.overflowKeys(room(979), items(266, true), 32), ["filter", "view"]);
    assert.deepEqual(L.overflowKeys(room(879), items(266, true), 32), ["filter", "view", "range"]);
    // A shorter range ("November 23–27, 2026") still fits at 1200.
    assert.deepEqual(L.overflowKeys(room(879), items(197, true), 32), ["filter", "view"]);
});

test("toolbar overflow at a 1000 px window: the view button stays clear of the range", () => {
    // The pane folds (the toolbar spans 913) and the labels go.
    assert.deepEqual(L.overflowKeys(room(913), items(266, false), 32), ["filter"]);
    // 900: the view menu goes too.
    assert.deepEqual(L.overflowKeys(room(813), items(266, false), 32), ["filter", "view"]);
});

test("toolbar overflow thresholds match Teams' to the pixel", () => {
    // Filter shows from a 1160 px toolbar, Work week from 1041.
    assert.deepEqual(L.overflowKeys(room(1160), items(266, true), 32), []);
    assert.deepEqual(L.overflowKeys(room(1159), items(266, true), 32), ["filter"]);
    assert.deepEqual(L.overflowKeys(room(1041), items(266, true), 32), ["filter"]);
    assert.deepEqual(L.overflowKeys(room(1040), items(266, true), 32), ["filter", "view"]);
});

test("toolbar overflow with Copilot's pane open", () => {
    // 1920 wide: Copilot's pane leaves a 1021 px toolbar; only Filter goes.
    assert.deepEqual(L.overflowKeys(room(1021), items(197, true), 32), ["filter"]);
    // Narrow: everything of priority 1, then New; the pane toggle and Meet
    // now stay (as measured on winpc).
    assert.deepEqual(L.overflowKeys(room(380), items(197, true), 32), ["filter", "view", "range", "nav", "today", "new"]);
});

test("labels and the folded pane follow the frame's width", () => {
    assert.equal(L.toolbarLabels(1000), true);
    assert.equal(L.toolbarLabels(999), false);
    assert.equal(L.paneOverlay(932, false, 5), true);
    assert.equal(L.paneOverlay(1000, false, 5), false);
    assert.equal(L.paneOverlay(932, false, 1), false);
    assert.equal(L.paneOverlay(691, false, 1), true);
    assert.equal(L.paneOverlay(1079, true, 7), true);
    assert.equal(L.paneOverlay(1080, true, 7), false);
});
