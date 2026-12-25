// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// A series' own rule as read in the meeting form (desktop/qml/series_kept.mjs,
// TASK-1065): changing only how often it repeats, its start or its end keeps
// "the fourth Thursday, 12 times"; a new unit or weekday is a new rule.
// `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import * as K from "../qml/series_kept.mjs";

const at = (y, m, d) => new Date(y, m - 1, d);

// MeetingForm.qml's makeRecurrence.
function makeRecurrence(unit, interval, days, start, end) {
    const r = { unit: unit, interval: Math.max(1, interval), days: days.slice().sort(), start: start, end: end };
    if (unit === "day") { r.patternType = 1; r.daily = { interval: r.interval }; }
    else if (unit === "week") { r.patternType = 2; r.weekly = { interval: r.interval, daysOfTheWeek: r.days }; }
    else if (unit === "month") { r.patternType = 3; r.monthly = { interval: r.interval, dayOfMonth: start.getDate() }; }
    else { r.patternType = 5; r.yearly = { interval: r.interval, month: start.getMonth() + 1, dayOfMonth: start.getDate() }; }
    r.range = { startDate: start, endDate: end };
    return r;
}
// MeetingForm.qml's fromGraph result: the form's reading, marked as read.
const read = (unit, days, start, end = null) => Object.assign(makeRecurrence(unit, 1, days, start, end), { read: true });
// "The first Monday of every month, 12 times" from Monday January 4, 2027
// (the form reads "every month on day 4, no end").
const firstMonday12 = () => read("month", [1], at(2027, 1, 4));
// "Every Thursday, 10 times" from Thursday December 24, 2026.
const weekly10 = () => read("week", [4], at(2026, 12, 24));
const to = (was, unit, interval, days, start, end) => K.marked(was, makeRecurrence(unit, interval, days, start, end));

test("a new count keeps the first Monday x12 and the weekly x10 (Repeat every, or Custom's dialog)", () => {
    const m = firstMonday12();
    const r = to(m, "month", 2, m.days, m.start, m.end);
    assert.equal(r.read, true);
    assert.equal(r.intervalSet, true);
    assert.equal(r.rangeSet, undefined);
    assert.deepEqual(K.flags(r, true), { recurrenceKept: true, recurrenceRangeSet: false, recurrenceIntervalSet: true, recurrenceStartSet: false });
    const w = weekly10();
    const v = to(w, "week", 2, [4], w.start, w.end);
    assert.deepEqual(K.flags(v, true), { recurrenceKept: true, recurrenceRangeSet: false, recurrenceIntervalSet: true, recurrenceStartSet: false });
});

test("a new start keeps the rule and its count; an end set or removed is the form's", () => {
    const m = firstMonday12();
    const s = to(m, "month", 1, m.days, at(2027, 2, 1), null);
    assert.deepEqual(K.flags(s, true), { recurrenceKept: true, recurrenceRangeSet: false, recurrenceIntervalSet: false, recurrenceStartSet: true });
    const u = to(m, "month", 1, m.days, m.start, at(2027, 6, 30));
    assert.deepEqual(K.flags(u, true), { recurrenceKept: true, recurrenceRangeSet: true, recurrenceIntervalSet: false, recurrenceStartSet: false });
    const ended = read("week", [4], at(2026, 12, 24), at(2027, 3, 31));
    const removed = to(ended, "week", 1, [4], ended.start, null);
    assert.equal(removed.rangeSet, true);
});

test("what was changed stays through the next change", () => {
    const m = firstMonday12();
    const r = to(m, "month", 2, m.days, m.start, null);
    const then = to(r, "month", 2, m.days, at(2027, 2, 1), null);
    assert.deepEqual(K.flags(then, true), { recurrenceKept: true, recurrenceRangeSet: false, recurrenceIntervalSet: true, recurrenceStartSet: true });
    const after = to(then, "month", 3, m.days, then.start, null);
    assert.equal(after.startSet, true);
    // This and following (MeetingForm's scopedRecurrence): the event's day
    // is no new start, so "day 31" from the 30th stays day 31.
    const f = K.keepRead(then, makeRecurrence("month", 2, m.days, at(2027, 3, 1), null), false);
    assert.deepEqual(K.flags(f, true), { recurrenceKept: true, recurrenceRangeSet: false, recurrenceIntervalSet: true, recurrenceStartSet: false });
});

test("a new unit or weekday is a new rule, the form's", () => {
    const m = firstMonday12();
    assert.deepEqual(K.flags(to(m, "week", 1, [1], m.start, null), true), { recurrenceKept: false, recurrenceRangeSet: false, recurrenceIntervalSet: false, recurrenceStartSet: false });
    const w = weekly10();
    assert.deepEqual(K.flags(to(w, "week", 2, [4, 5], w.start, null), true), { recurrenceKept: false, recurrenceRangeSet: false, recurrenceIntervalSet: false, recurrenceStartSet: false });
});

test("nothing is kept for a repeat OST made, or one not changed", () => {
    const n = makeRecurrence("week", 1, [4], at(2026, 12, 24), null);
    assert.deepEqual(K.flags(to(n, "week", 2, [4], n.start, null), true), { recurrenceKept: false, recurrenceRangeSet: false, recurrenceIntervalSet: false, recurrenceStartSet: false });
    assert.deepEqual(K.flags(firstMonday12(), false), { recurrenceKept: false, recurrenceRangeSet: false, recurrenceIntervalSet: false, recurrenceStartSet: false });
    assert.deepEqual(K.flags(null, true), { recurrenceKept: false, recurrenceRangeSet: false, recurrenceIntervalSet: false, recurrenceStartSet: false });
});

test("a kept repeat asks for the words of the rule as read, with what its save sends", () => {
    const graph = { pattern: { type: "relativeMonthly", interval: 1, daysOfWeek: ["monday"], index: "first" },
                    range: { type: "numbered", numberOfOccurrences: 12 } };
    const was = Object.assign(firstMonday12(), { graph: graph });
    // Read: the series' own recurrence, nothing changed yet.
    assert.deepEqual(K.keptArgs(was), { read: graph, marks: [false, false, false] });
    // A new count, then an end: still the read rule (carried along), marked.
    const twice = K.marked(was, makeRecurrence("month", 2, [1], at(2027, 1, 4), null));
    assert.deepEqual(K.keptArgs(twice), { read: graph, marks: [true, false, false] });
    const ending = K.marked(twice, makeRecurrence("month", 2, [1], at(2027, 1, 4), at(2027, 6, 7)));
    assert.deepEqual(K.keptArgs(ending), { read: graph, marks: [true, true, false] });
    // A new unit is the form's rule, with the form's words.
    assert.equal(K.keptArgs(K.marked(was, makeRecurrence("week", 1, [1], at(2027, 1, 4), null))), null);
    // A repeat the form made, or a reading without Graph's recurrence: the form's words.
    assert.equal(K.keptArgs(makeRecurrence("month", 1, [1], at(2027, 1, 4), null)), null);
    assert.equal(K.keptArgs(firstMonday12()), null);
    assert.equal(K.keptArgs(null), null);
});

test("a series read with a day choice stays as read only while that choice does (TASK-1098)", () => {
    const fourth = { by: "relative", place: 3 };
    const withChoice = (r, c) => Object.assign(r, { choice: c });
    // "The fourth Thursday" from Thu Dec 24, 2026, opened.
    const was = withChoice(read("month", [4], at(2026, 12, 24)), fourth);
    // The same choice and a new count: still the read rule.
    assert.equal(K.marked(was, withChoice(makeRecurrence("month", 2, [4], was.start, null), { ...fourth })).read, true);
    // "Last" picked instead: a new rule, the form's.
    assert.equal(K.marked(was, withChoice(makeRecurrence("month", 1, [4], was.start, null), { by: "relative", place: 4 })).read, undefined);
    // By date picked: a new rule.
    assert.equal(K.marked(was, withChoice(makeRecurrence("month", 1, [4], was.start, null), { by: "date" })).read, undefined);
    // Only following a moved start: still the read rule, its start marked.
    const moved = K.marked(was, withChoice(makeRecurrence("month", 1, [4], at(2026, 12, 31), null), { by: "relative", place: 4, followed: true }));
    assert.equal(moved.read, true);
    assert.equal(moved.startSet, true);
    // A rule the form can't show (null) stays as read while untouched.
    const odd = withChoice(read("month", [1, 2, 3, 4, 5], at(2027, 2, 1)), null);
    assert.equal(K.marked(odd, withChoice(makeRecurrence("month", 2, [1, 2, 3, 4, 5], odd.start, null), null)).read, true);
    assert.equal(K.choiceKey(null), "");
    assert.equal(K.choiceKey({ by: "date" }), "date");
    assert.equal(K.choiceKey(fourth), "relative:3");
});

test("a month's or year's series moved by the Start date takes the new start's day; a day's, a week's or an unshowable rule keeps its own (TASK-1098)", () => {
    const moved = (unit, choice) => {
        const r = Object.assign(makeRecurrence(unit, 1, unit === "week" ? [4] : [], at(2026, 12, 31), null), { choice: choice });
        return K.startMoved(K.keepRead(Object.assign(read(unit, r.days, at(2026, 12, 24)), { choice: choice, graph: { pattern: {} } }), r));
    };
    // The radio shows the new start's day, and the save sends it (Teams'
    // calrel2: Last for Dec 31): a new start.
    for (const [unit, choice] of [["month", { by: "relative", place: 4 }], ["month", { by: "date" }], ["year", { by: "relative", place: 4 }], ["year", { by: "date" }]]) {
        const r = moved(unit, choice);
        assert.equal(r.startSet, true, `${unit} ${choice.by}`);
        assert.equal(K.flags(r, true).recurrenceStartSet, true);
        assert.deepEqual(K.keptArgs(r).marks, [false, false, true]);
    }
    // Only the range moves (TASK-1015).
    assert.equal(moved("week", null).startSet, undefined);
    assert.equal(moved("day", null).startSet, undefined);
    // "The first weekday" (no choice): the rule as read, not one guessed.
    assert.equal(moved("month", null).startSet, undefined);
    // A repeat OST made has no rule as read to keep.
    assert.equal(K.startMoved(makeRecurrence("month", 1, [], at(2026, 12, 31), null)).startSet, undefined);
});
