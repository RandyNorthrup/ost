// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import { test } from "node:test";
import assert from "node:assert/strict";
import { viewStart, columnWidth, tileLines, halfHourLines } from "../qml/rsvp_day.mjs";

const at = s => Date.parse(s);

test("the view starts half an hour before today's meeting, not at now", () => {
    // cal32: opened 18:33 UTC, the invitation at 20:30 UTC.
    assert.equal(viewStart(at("2026-12-18T20:30:00Z"), at("2026-12-18T18:33:00Z")), at("2026-12-18T20:00:00Z"));
});

test("another day's meeting starts the view the same way", () => {
    assert.equal(viewStart(at("2026-12-21T17:00:00Z"), at("2026-12-18T18:33:00Z")), at("2026-12-21T16:30:00Z"));
});

test("a start off the quarter hour rounds down to it", () => {
    assert.equal(viewStart(at("2026-12-18T20:40:00Z"), 0), at("2026-12-18T20:00:00Z"));
    assert.equal(viewStart(at("2026-12-18T20:50:00Z"), 0), at("2026-12-18T20:15:00Z"));
});

test("without a start the view begins an hour before now", () => {
    assert.equal(viewStart(NaN, at("2026-12-18T18:33:00Z")), at("2026-12-18T17:33:00Z"));
});

test("events share the grid but its last 16 px", () => {
    assert.equal(columnWidth(253.47, 1), 237.47);
    assert.ok(Math.abs(columnWidth(253.47, 2) - 118.735) < 1e-9);
    assert.equal(columnWidth(253.47, 0), 237.47);
});

test("a tall tile shows the place and the organizer under a one-line title", () => {
    // cal32: 45 min at 81 px an hour, less 4: 56.75.
    assert.deepEqual(tileLines(56.75, "Microsoft Teams Meeting", "OST Test 3"), { titleLines: 1, lines: ["Microsoft Teams Meeting", "OST Test 3"] });
});

test("the title takes the lines nothing else needs", () => {
    assert.deepEqual(tileLines(56.75, "Microsoft Teams Meeting", ""), { titleLines: 2, lines: ["Microsoft Teams Meeting"] });
    // cal32's busy block: 30 min, 36.48 tall, no place: its title over two.
    assert.deepEqual(tileLines(36.48, "", ""), { titleLines: 2, lines: [] });
});

test("a short tile keeps its title first and drops what does not fit", () => {
    assert.deepEqual(tileLines(20, "Room 1", "OST Test 3"), { titleLines: 1, lines: [] });
    assert.deepEqual(tileLines(36.48, "Room 1", "OST Test 3"), { titleLines: 1, lines: ["Room 1"] });
});

test("the half-hour lines fall on the local half hours from the view's start", () => {
    for (const from of [new Date(2026, 11, 18, 12, 0).getTime(), new Date(2026, 11, 18, 15, 15).getTime(), new Date(2026, 11, 18, 9, 30).getTime()]) {
        const lines = halfHourLines(from, 3);
        assert.equal(lines.length, 3);
        lines.forEach(at => assert.equal(new Date(at).getMinutes(), 30));
        assert.ok(lines[0] >= from && lines[0] < from + 60 * 60000);
        assert.equal(lines[1] - lines[0], 60 * 60000);
    }
    // cal32: a view from 12 PM has its dashed lines at 12:30, 1:30, 2:30.
    assert.deepEqual(halfHourLines(new Date(2026, 11, 18, 12, 0).getTime(), 3).map(at => new Date(at).getHours()), [12, 13, 14]);
});
