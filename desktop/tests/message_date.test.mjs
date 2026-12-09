// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Teams 26304's day rule for a message's date (desktop/qml/message_date.mjs,
// TASK-0450, TASK-0451): whole days for the weekday, as date-fns'
// differenceInDays in Teams' 866788. `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import * as D from "../qml/message_date.mjs";

// Local times (month is 1-based here).
const at = (mo, day, h, mi = 0, y = 2026) => new Date(y, mo - 1, day, h, mi);

test("winpc's case: 11/25 8:07 AM seen at 3:35 AM on 12/2 is the weekday", () => {
    const now = at(12, 2, 3, 35), sent = at(11, 25, 8, 7);
    assert.equal(D.calendarDays(sent, now), 7);
    assert.equal(D.wholeDays(sent, now), 6);
    assert.equal(D.dayKind(sent, now), "weekday");
});

test("7 calendar days back at an earlier hour (or the same minute) is the date", () => {
    const now = at(12, 2, 9, 0);
    assert.equal(D.wholeDays(at(11, 25, 8, 59), now), 7);
    assert.equal(D.dayKind(at(11, 25, 8, 59), now), "date");
    assert.equal(D.dayKind(at(11, 25, 9, 0), now), "date");
    // One minute later than now: not a whole 7 days yet.
    assert.equal(D.wholeDays(at(11, 25, 9, 1), now), 6);
    assert.equal(D.dayKind(at(11, 25, 9, 1), now), "weekday");
    // A second later still counts (date-fns compares to the millisecond).
    const s = new Date(2026, 10, 25, 9, 0, 1);
    assert.equal(D.dayKind(s, now), "weekday");
});

test("8 calendar days back is the date at any hour", () => {
    const now = at(12, 2, 3, 35);
    assert.equal(D.wholeDays(at(11, 24, 23, 59), now), 7);
    assert.equal(D.dayKind(at(11, 24, 23, 59), now), "date");
    assert.equal(D.dayKind(at(11, 24, 0, 0), now), "date");
});

test("today, yesterday and the days between go by the calendar", () => {
    const now = at(12, 2, 3, 35);
    assert.equal(D.dayKind(at(12, 2, 0, 0), now), "today");
    assert.equal(D.dayKind(at(12, 2, 23, 0), now), "today");
    // Yesterday late in the evening: under a whole day, still "Yesterday".
    assert.equal(D.wholeDays(at(12, 1, 23, 0), now), 0);
    assert.equal(D.dayKind(at(12, 1, 23, 0), now), "yesterday");
    assert.equal(D.dayKind(at(12, 1, 0, 0), now), "yesterday");
    // Two calendar days back is a weekday whatever the hour.
    assert.equal(D.dayKind(at(11, 30, 23, 0), now), "weekday");
    assert.equal(D.dayKind(at(11, 26, 0, 0), now), "weekday");
});

test("past 7 days: the date, with the year before this one", () => {
    const now = at(1, 3, 10, 0, 2027);
    // 12/27 at a later hour: 7 calendar days, 6 whole: still the weekday.
    assert.equal(D.dayKind(at(12, 27, 11, 0), now), "weekday");
    assert.equal(D.dayKind(at(12, 27, 9, 0), now), "dateYear");
    assert.equal(D.dayKind(at(12, 20, 9, 0), now), "dateYear");
    assert.equal(D.dayKind(at(1, 3, 9, 0, 2026), at(6, 1, 9, 0)), "date");
});

test("whole days match date-fns differenceInDays across months and years", () => {
    assert.equal(D.wholeDays(at(1, 31, 12), at(3, 1, 11)), 28);
    assert.equal(D.wholeDays(at(1, 31, 12), at(3, 1, 12)), 29);
    assert.equal(D.wholeDays(at(12, 31, 23, 0, 2025), at(1, 1, 22, 0)), 0);
    assert.equal(D.calendarDays(at(12, 31, 23, 0, 2025), at(1, 1, 0, 30)), 1);
    // Across a daylight saving change (11/1 in the US) it's the local
    // clock that counts.
    assert.equal(D.wholeDays(at(10, 29, 2), at(11, 5, 1)), 6);
    assert.equal(D.wholeDays(at(10, 29, 0, 30), at(11, 5, 1)), 7);
    // A later date than now (a clock ahead): negative.
    assert.equal(D.wholeDays(at(12, 4, 10), at(12, 2, 9)), -2);
});
