// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// The cases of desktop/tests/local_date.test.mjs, run in one time zone (the
// test starts this script once per zone, with TZ set). Every case must hold
// in every zone. Exits non-zero, with the failure, on the first that doesn't.
import assert from "node:assert/strict";
import * as L from "../qml/local_date.mjs";

const ymd = d => [d.getFullYear(), d.getMonth() + 1, d.getDate()].join("-");
const isoDay = d => [d.getFullYear(), String(d.getMonth() + 1).padStart(2, "0"), String(d.getDate()).padStart(2, "0")].join("-");
const midnightOf = d => d.getHours() === 0 && d.getMinutes() === 0 && d.getSeconds() === 0;

// Each zone's spring-forward and fall-back Sundays in 2026 (Los Angeles,
// Berlin, Sydney): [year, month (0-based), day].
const DST_DAYS = [
    [2026, 2, 8], [2026, 10, 1],   // America/Los_Angeles
    [2026, 2, 29], [2026, 9, 25],  // Europe/Berlin
    [2026, 9, 4], [2026, 3, 5],    // Australia/Sydney
];

// A date-only string is that day here, not UTC's (a day early in the
// Americas).
{
    const d = L.parse("2026-11-20");
    assert.equal(ymd(d), "2026-11-20");
    assert.ok(midnightOf(d));
    assert.equal(L.parse("2026-11-20T10:00:00Z").getTime(), Date.parse("2026-11-20T10:00:00Z"));
    const x = new Date(2026, 4, 3, 9, 30);
    assert.equal(L.parse(x).getTime(), x.getTime());
    assert.equal(L.parse(x.getTime()).getTime(), x.getTime());
}

// An all-day event's dates: its own days.
for (const s of ["2026-11-27T00:00:00Z", "2026-11-27T00:00:00", "2026-11-27T00:00:00.0000000",
                 "2026-11-27T00:00:00-08:00", "2026-11-27T00:00:00+10:00", "2026-11-27"]) {
    const d = L.allDayDate(s);
    assert.equal(ymd(d), "2026-11-27", s);
    assert.ok(midnightOf(d), s);
}
// A local midnight sent in UTC.
assert.equal(ymd(L.allDayDate(new Date(2026, 10, 27).toISOString())), "2026-11-27");
assert.equal(ymd(L.addDays(L.allDayDate("2026-11-28T00:00:00Z"), -1)), "2026-11-27");

// Day columns across each DST week: the change's Sunday and the days
// around it, at times on either side of the change.
for (const [y, m, d] of DST_DAYS) {
    const week = new Date(y, m, d - 3);
    for (let i = 0; i < 7; i++) {
        for (const h of [0, 1, 3, 10, 23]) {
            const t = new Date(y, m, d - 3 + i, h, 30);
            assert.equal(L.dayIndex(week, t), i, `${ymd(week)} + ${i} at ${h}:30`);
        }
    }
    // The bar of an all-day event on the day after the change.
    assert.equal(L.dayIndex(week, L.allDayDate(isoDay(new Date(y, m, d + 1)) + "T00:00:00Z")), 4);
}

// Minutes into a day by the wall clock: 10:00 is 600 on the change's day
// too, and a day's end is 1440.
for (const [y, m, d] of DST_DAYS) {
    const day0 = new Date(y, m, d);
    assert.equal(L.minuteOfDay(new Date(y, m, d, 10, 0), day0), 600, ymd(day0));
    assert.equal(L.minuteOfDay(new Date(y, m, d, 23, 15), day0), 1395, ymd(day0));
    assert.equal(L.minuteOfDay(new Date(y, m, d + 1), day0), 1440, ymd(day0));
    assert.equal(L.minuteOfDay(new Date(y, m, d - 1, 22), day0), 0, ymd(day0));
    // A full day across the change is a day, whatever its hours.
    assert.ok(L.fullDayOrMore(day0, new Date(y, m, d + 1)), ymd(day0));
    assert.ok(!L.fullDayOrMore(new Date(y, m, d, 10), new Date(y, m, d + 1, 9, 59)), ymd(day0));
}

// An event inside the repeated hour of Los Angeles' fall-back day (01:45
// daylight to 01:15 standard time, 30 minutes): 30 minutes long in the
// grid here too, wherever here is.
{
    const s = new Date(Date.UTC(2026, 10, 1, 8, 45)), en = new Date(Date.UTC(2026, 10, 1, 9, 15));
    const [a, b] = L.spanOfDay(s, en, new Date(s.getFullYear(), s.getMonth(), s.getDate()));
    assert.equal(b - a, 30, `${a}-${b}`);
    // An ordinary event: its wall-clock minutes.
    assert.deepEqual(L.spanOfDay(new Date(2026, 2, 8, 10), new Date(2026, 2, 8, 11, 30), new Date(2026, 2, 8)), [600, 690]);
}

// Month grids' week rows (weeks from Sunday), DST months among them.
for (const [y, m, weeks] of [[2026, 1, 4], [2026, 2, 5], [2026, 3, 5], [2026, 7, 6], [2026, 9, 5], [2026, 10, 5], [2027, 0, 6]]) {
    assert.equal(L.monthWeeks(new Date(y, m, 1), 0), weeks, `${y}-${m + 1}`);
}
// From Monday: March 2026 starts on a Sunday, so it needs six.
assert.equal(L.monthWeeks(new Date(2026, 2, 1), 1), 6);

// hourLines: a day view's hour lines fall on local whole hours, one hour
// apart, from the first at or after the view's start (in Kolkata, +5:30, a
// UTC-hour rounding put them at local half hours).
{
    const from = new Date(2026, 11, 17, 9, 15).getTime();
    const lines = L.hourLines(from, 4).map(t => new Date(t));
    assert.equal(lines.length, 4);
    lines.forEach((d, i) => {
        assert.equal(d.getMinutes(), 0, "a whole local hour: " + d);
        assert.equal(d.getHours(), 10 + i, "10, 11, 12, 13 local: " + d);
    });
    assert.ok(lines[0].getTime() >= from);
    // a start on the hour is its own first line
    const onHour = new Date(2026, 11, 17, 9, 0).getTime();
    assert.equal(L.hourLines(onHour, 1)[0], onHour);
}
console.log("ok", process.env.TZ || "(system zone)");
