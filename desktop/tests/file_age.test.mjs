// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Teams' age of a file (desktop/qml/file_age.mjs, TASK-0689): every edge
// between two units, a second before and on it.

import assert from "node:assert/strict";
import test from "node:test";
import { fileAge } from "../qml/file_age.mjs";

const NOW = Date.UTC(2026, 11, 27, 12, 0, 0);
const S = 1000, MIN = 60 * S, H = 60 * MIN, D = 24 * H;
const said = (ms, now = NOW) => {
    const a = fileAge(new Date(now - ms).toISOString(), now);
    return a.count ? `${a.unit} ${a.count}` : a.unit;
};

test("each unit begins on its edge and rounds down", () => {
    const table = [
        [0, "moment"], [59 * S + 999, "moment"],
        [MIN, "minute 1"], [2 * MIN - S, "minute 1"], [H - S, "minute 59"],
        [H, "hour 1"], [90 * MIN, "hour 1"], [D - S, "hour 23"],
        [D, "yesterday 1"], [2 * D - S, "yesterday 1"],
        [2 * D, "day 2"], [14.5 * D, "day 14"], [30 * D - S, "day 29"],
        [30 * D, "date"], [400 * D, "date"],
    ];
    for (const [ms, want] of table) assert.equal(said(ms), want, `${ms} ms ago`);
});

test("a time still to come is a moment ago", () => {
    assert.equal(said(-5 * MIN), "moment");
});

test("yesterday is the second 24 hours, not the calendar day before", () => {
    const noon = new Date(2026, 11, 27, 12).getTime();
    assert.equal(said(13 * H, noon), "hour 13", "late the evening before");
    assert.equal(said(47 * H, noon), "yesterday 1", "two calendar days back");
});

test("the year is left out only in the same year", () => {
    const now = new Date(2026, 11, 27, 12);
    assert.equal(fileAge(new Date(2026, 0, 1, 0, 0, 1), now).thisYear, true);
    assert.equal(fileAge(new Date(2025, 11, 31, 23, 59, 59), now).thisYear, false);
});

test("no time is no age", () => {
    for (const bad of ["", undefined, null, "not a time"]) assert.equal(fileAge(bad, NOW).unit, "");
});
