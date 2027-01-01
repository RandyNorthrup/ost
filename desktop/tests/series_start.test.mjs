// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// A series' start in the meeting form (desktop/qml/series_start.mjs,
// TASK-1015): one Start date, as in Teams 26334's panel. `node --test desktop/tests/`.
// The clock changes of March and November must fall inside the spans
// tested (TASK-1147): the file runs again in a Node started in Los Angeles'
// zone (a process reads its zone once, so setting TZ in this one isn't read
// everywhere), which first checks the zone has both changes, so new zone
// data that drops them fails here and doesn't leave the rows testing
// nothing. (Not Vancouver: newer zone data keeps British Columbia at UTC-7
// all year. Not a POSIX rule such as "PST8PDT,M3.2.0,M11.1.0": Node's ICU
// reads only a zone's name or offset, not the rule, so a made-up rule
// changes nothing.)
import { test } from "node:test";
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import * as S from "../qml/series_start.mjs";

const ZONE = "America/Los_Angeles";
if (process.env.OST_SERIES_START_ZONE !== ZONE) {
    test("the same tests in Los Angeles' zone, with its clock changes", () => {
        // (Without the runner's NODE_TEST_CONTEXT, or the child reports to
        // this runner and exits 0 whatever failed.)
        const env = { ...process.env, TZ: ZONE, OST_SERIES_START_ZONE: ZONE };
        delete env.NODE_TEST_CONTEXT;
        const r = spawnSync(process.execPath, ["--test", fileURLToPath(import.meta.url)], { env: env, encoding: "utf8" });
        assert.equal(r.status, 0, r.stdout + r.stderr);
    });
} else {
    test("the zone has both clock changes", () => {
        assert.equal(new Date(2027, 0, 20).getTimezoneOffset(), 480, "January: UTC-8");
        assert.equal(new Date(2027, 6, 1).getTimezoneOffset(), 420, "July: UTC-7");
    });
}

const at = (y, m, d, h = 0, min = 0) => new Date(y, m - 1, d, h, min);
const move = o => S.afterMove(Object.assign({ loading: false, occurrence: false, end: null }, o));

test("a series moves with the Start date to its day", () => {
    const r = move({ start: at(2027, 1, 11), from: at(2027, 1, 11, 10), to: at(2027, 1, 18, 10) });
    assert.deepEqual(r, { start: at(2027, 1, 18), end: null });
    // At midnight, whatever time the event starts.
    assert.deepEqual(move({ start: at(2027, 1, 11), from: at(2027, 1, 11, 10), to: at(2027, 1, 8, 17, 30) }).start, at(2027, 1, 8));
});

test("its Until stays, unless the new start is after it: then it keeps its distance in days", () => {
    // Outlook's form in Teams 26334 (TASK-1147): a Start moved past Until takes Until along.
    const end = at(2027, 1, 15);
    assert.equal(move({ start: at(2027, 1, 11), end, from: at(2027, 1, 11, 10), to: at(2027, 1, 13, 10) }).end, end);
    assert.equal(move({ start: at(2027, 1, 11), end, from: at(2027, 1, 11, 10), to: at(2027, 1, 15, 10) }).end, end);
    assert.deepEqual(move({ start: at(2027, 1, 11), end, from: at(2027, 1, 11, 10), to: at(2027, 1, 20, 10) }).end, at(2027, 1, 24));
    // An endless series stays endless (T1 leg C).
    assert.equal(move({ start: at(2027, 1, 11), from: at(2027, 1, 11, 10), to: at(2027, 3, 20, 10) }).end, null);
});

test("a new weekly series' one weekday goes with the Start date, several stay", () => {
    // Read in Outlook's form in Teams 26334 (TASK-1260, 2026-12-28): Start from Mon Dec 28 to Fri Jan 8, then Thu Jan 14.
    assert.deepEqual(S.daysAfterMove([1], at(2027, 1, 8, 10)), [5], "the default day");
    assert.deepEqual(S.daysAfterMove([5], at(2027, 1, 14, 10)), [4], "moved again");
    assert.deepEqual(S.daysAfterMove([2], at(2027, 1, 8, 10)), [5], "a day picked by hand");
    assert.deepEqual(S.daysAfterMove([1, 2, 3], at(2027, 1, 8, 10)), [1, 2, 3], "three days, none of them the new one");
    assert.deepEqual(S.daysAfterMove([0], at(2027, 1, 10, 10)), [0], "Sunday is a day too");
});

test("a series read from elsewhere that starts later keeps its dates while only the time changes", () => {
    // Graph's range starts a week after the first event: opened, its time moved, saved.
    assert.equal(move({ start: at(2027, 1, 18), from: at(2027, 1, 11, 10), to: at(2027, 1, 11, 11, 30) }), null);
    assert.equal(move({ start: at(2027, 1, 18), from: at(2027, 1, 11, 10), to: at(2027, 1, 11, 10) }), null);
});

test("nothing moves while the form loads, for one occurrence, or without a previous start", () => {
    const o = { start: at(2027, 1, 18), from: at(2027, 1, 11, 10), to: at(2027, 1, 25, 10) };
    assert.equal(move(Object.assign({}, o, { loading: true })), null);
    assert.equal(move(Object.assign({}, o, { occurrence: true })), null);
    assert.equal(move(Object.assign({}, o, { from: null })), null);
    assert.equal(move(Object.assign({}, o, { from: new Date(NaN) })), null);
    assert.equal(move(Object.assign({}, o, { start: null })), null);
});

test("a Start date moved onto the series' own start day changes nothing", () => {
    assert.equal(move({ start: at(2027, 1, 18), from: at(2027, 1, 11, 10), to: at(2027, 1, 18, 9) }), null);
});

test("a meeting made a series while editing starts on its own Start date", () => {
    // Recurring on a one-off meeting on Wednesday Jan 13, 2027 at 10 AM.
    const d = S.defaultSeries(at(2027, 1, 13, 10), true);
    assert.deepEqual(d, { unit: "week", days: [3], start: at(2027, 1, 13), end: at(2027, 7, 7) });
    // Where Teams' own New meeting window makes it (a channel meeting's): no end.
    assert.equal(S.defaultSeries(at(2027, 1, 13, 10), false).end, null);
    // The repeat list on the same meeting: every choice from its own day.
    for (const i of [1, 2, 3, 4, 5, 6]) assert.deepEqual(S.preset(i, at(2027, 1, 13, 10), null, false).start, at(2027, 1, 13), `choice ${i}`);
    assert.deepEqual(S.preset(1, at(2027, 1, 13, 10), null, false).days, [1, 2, 3, 4, 5]);
    assert.deepEqual(S.preset(2, at(2027, 1, 13, 10), null, false), { unit: "day", interval: 1, days: [3], start: at(2027, 1, 13), end: null, day: at(2027, 1, 13) });
    assert.equal(S.preset(0, at(2027, 1, 13, 10), null, false), null);
});

test("Custom on a series keeps its own start and end; another choice starts it on the Start date", () => {
    // A series read from elsewhere, its range a week after the event.
    const series = { unit: "week", interval: 2, days: [3, 5], start: at(2027, 1, 20), end: at(2027, 3, 31) };
    assert.deepEqual(S.preset(6, at(2027, 1, 13, 10), series, false), Object.assign({}, series, { day: series.start }));
    // (A series read with its own day: Custom keeps it apart from its range's start.)
    const later = Object.assign({}, series, { day: at(2027, 1, 7) });
    assert.deepEqual(S.preset(6, at(2027, 1, 13, 10), later, false).day, at(2027, 1, 7));
    // Its own unit again keeps its end; another unit is a new repeat.
    assert.deepEqual(S.preset(3, at(2027, 1, 13, 10), series, false), { unit: "week", interval: 1, days: [3], start: at(2027, 1, 13), end: at(2027, 3, 31), day: at(2027, 1, 13) });
    assert.deepEqual(S.preset(3, at(2027, 1, 13, 10), Object.assign({}, series, { end: null }), true).end, null);
    assert.deepEqual(S.preset(2, at(2027, 1, 13, 10), series, true).end, at(2027, 4, 13));
    assert.equal(S.preset(2, at(2027, 1, 13, 10), series, false).end, null);
});

test("a new series starts where Teams 26334's form starts one: on the event's own day", () => {
    // cal54 (testpc2, OST Test 2, 2026-12-23): Teams' CreateCalendarEvent for a daily series on
    // Wed Dec 23, 2026 10:00 sent RecurrenceRange StartDate "2026-12-23", and for a weekly one
    // at 17:00 WeeklyRecurrence DaysOfWeek "Wednesday" with StartDate "2026-12-23"; Graph's
    // masters started on Dec 23. OST's Daily and Weekly choices for the same events agree.
    assert.deepEqual(S.preset(2, at(2026, 12, 23, 10), null, false), { unit: "day", interval: 1, days: [3], start: at(2026, 12, 23), end: null, day: at(2026, 12, 23) });
    assert.deepEqual(S.preset(3, at(2026, 12, 23, 17), null, false), { unit: "week", interval: 1, days: [3], start: at(2026, 12, 23), end: null, day: at(2026, 12, 23) });
    assert.deepEqual(S.defaultSeries(at(2026, 12, 23, 17), true).start, at(2026, 12, 23));
});

// TASK-1147: Outlook's form in Teams 26334 ends a new series three months on
// for daily, 25 weeks for weekly and Custom, twelve months for monthly, and
// not at all for yearly, from the Start date as it is when the unit is picked
// (its code: the task's notes).
test("a new repeat's default end, per unit, as Outlook's form works it out", () => {
    const rows = [
        // unit, Start, end
        ["day", at(2026, 12, 31), at(2027, 3, 31)],   // T1 leg A (testpc2, 2026-12-25)
        ["day", at(2026, 12, 23), at(2027, 3, 23)],   // cal54
        ["week", at(2026, 12, 25), at(2027, 6, 18)],  // T1 leg B: the Series made on Fri Dec 25
        ["week", at(2026, 12, 22), at(2027, 6, 15)],  // cal53
        ["day", at(2026, 11, 30), at(2027, 2, 28)],   // no Feb 30: the month's last day
        ["day", at(2027, 11, 30), at(2028, 2, 29)],   // a leap year's
        ["day", at(2027, 1, 31), at(2027, 4, 30)],
        ["day", at(2027, 12, 31), at(2028, 3, 31)],
        ["month", at(2027, 1, 31), at(2028, 1, 31)],
        ["month", at(2028, 2, 29), at(2029, 2, 28)],
        ["week", at(2027, 2, 20), at(2027, 8, 14)],   // across the March clock change
        ["year", at(2027, 1, 1), null],
    ];
    for (const [unit, start, end] of rows)
        assert.deepEqual(S.defaultEnd(unit, start), end, `${unit} from ${start.toDateString()}`);
    // From the day, whatever the time.
    assert.deepEqual(S.defaultEnd("day", at(2026, 12, 31, 23, 30)), at(2027, 3, 31));
});

test("the repeat list's choices end as Outlook's form ends them, from the Start date", () => {
    const start = at(2026, 12, 31, 10);
    const ends = [null, at(2027, 6, 24), at(2027, 3, 31), at(2027, 6, 24), at(2027, 12, 31), null, at(2027, 6, 24)];
    for (const i of [1, 2, 3, 4, 5, 6]) assert.deepEqual(S.preset(i, start, null, true).end, ends[i], `choice ${i}`);
    // Without default ends (a channel meeting's form): none.
    for (const i of [1, 2, 3, 4, 5, 6]) assert.equal(S.preset(i, start, null, false).end, null, `choice ${i}`);
});

test("a new unit starts the repeat anew from the Start date with that unit's end", () => {
    // T1 leg A: Series on Fri Dec 25 (weekly until Jun 18), Start to Dec 31, then "day".
    assert.deepEqual(S.afterUnit("day", 1, at(2026, 12, 31, 10), at(2027, 6, 18), true),
        { unit: "day", interval: 1, days: [4], start: at(2026, 12, 31), end: at(2027, 3, 31) });
    // The interval stays (a yearly one's is 1); an end picked before is replaced.
    assert.deepEqual(S.afterUnit("week", 2, at(2027, 1, 6, 17), at(2027, 2, 1), true),
        { unit: "week", interval: 2, days: [3], start: at(2027, 1, 6), end: at(2027, 6, 30) });
    assert.deepEqual(S.afterUnit("year", 3, at(2027, 1, 6, 17), at(2027, 2, 1), true).interval, 1);
    assert.equal(S.afterUnit("year", 1, at(2027, 1, 6, 17), at(2027, 2, 1), true).end, null);
    // Without default ends the end stays as it was.
    assert.equal(S.afterUnit("day", 1, at(2026, 12, 31, 10), null, false).end, null);
});

test("a Start moved past Until keeps its distance in days, across a clock change too", () => {
    const rows = [
        // range start, Until, new Start, new Until
        [at(2027, 1, 11), at(2027, 1, 15), at(2027, 1, 20, 10), at(2027, 1, 24)],
        [at(2027, 3, 1), at(2027, 3, 10), at(2027, 3, 20, 9), at(2027, 3, 29)],      // the span holds the Mar 14 change
        [at(2027, 3, 13), at(2027, 3, 15), at(2027, 3, 16, 9), at(2027, 3, 18)],     // the move crosses it
        [at(2027, 10, 30), at(2027, 11, 6), at(2027, 11, 20, 9), at(2027, 11, 27)],  // November's
    ];
    for (const [start, end, to, want] of rows)
        assert.deepEqual(move({ start, end, from: new Date(start.getFullYear(), start.getMonth(), start.getDate(), 9), to }).end, want, `${start.toDateString()} -> ${to.toDateString()}`);
});
