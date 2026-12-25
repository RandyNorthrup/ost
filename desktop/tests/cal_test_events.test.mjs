// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// The calendar harness's own events (desktop/qml/cal_test_events.mjs,
// TASK-0835): a run's own subject, and a cancel checked by the id of the
// event it opened. `node --test desktop/tests/*.test.mjs`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { runSubject, bySubject, cancelledEvent, madeSince } from "../qml/cal_test_events.mjs";

const BASE = "OST calendar test: created from OST";

test("each run's meeting has a subject of its own", () => {
    const a = runSubject(BASE, new Date("2026-12-15T10:16:00.123Z"));
    const b = runSubject(BASE, new Date("2026-12-15T14:16:00Z"));
    assert.equal(a, "OST calendar test: created from OST 20261215T101600Z");
    assert.notEqual(a, b);
    assert.ok(a.startsWith(BASE + " "));
});

test("two events with one subject: the check follows the cancelled one's id", () => {
    // The 2026-12-15 case: two --calendar-test meetings, the first cancelled.
    const first = { id: "AAkALgA1", subject: BASE, is_cancelled: false };
    const second = { id: "AAkALgA2", subject: BASE, is_cancelled: false };
    const before = [first, second];
    const found = bySubject(before, BASE);
    assert.equal(found.ambiguous, true);
    assert.equal(found.event, null);
    assert.deepEqual(found.ids, ["AAkALgA1", "AAkALgA2"]);
    // After the cancel the first is gone (or marked cancelled); the second stays.
    const gone = [second];
    const marked = [{ ...first, is_cancelled: true }, second];
    assert.equal(cancelledEvent(gone, first), true);
    assert.equal(cancelledEvent(marked, first), true);
    // The old check by subject found the other meeting and said false.
    const bySubjectCheck = evs => { const e = evs.find(x => x.subject === BASE); return !e || e.is_cancelled; };
    assert.equal(bySubjectCheck(gone), false);
    // And the one not cancelled reads as not cancelled.
    assert.equal(cancelledEvent(gone, second), false);
});

test("one event or none by subject; no id is never cancelled", () => {
    const only = { id: "X", subject: "Other" };
    assert.deepEqual(bySubject([only], "Other"), { event: only, ids: ["X"], ambiguous: false });
    assert.deepEqual(bySubject([only], "Missing"), { event: null, ids: [], ambiguous: false });
    assert.deepEqual(bySubject(null, "Other"), { event: null, ids: [], ambiguous: false });
    assert.equal(cancelledEvent([only], { id: "" }), false);
});

// The work-week trap (live, 2026-12-19, a Saturday): the calendar's default view, the work week,
// leaves the weekend out, so tomorrow's meeting was never found. The harness's lookups use
// LOOKUP_VIEW, which must hold every day of the week, weekends included, whichever day the week
// starts on; the work week (Monday to Friday) holds no Saturday or Sunday.
import { LOOKUP_VIEW } from "../qml/cal_test_events.mjs";
import { readFileSync } from "node:fs";
import vm from "node:vm";

const layout = (() => {
    const src = readFileSync(new URL("../qml/calendar_layout.js", import.meta.url), "utf8").replace(/^\.pragma library\s*$/m, "");
    const out = {};
    vm.runInNewContext(src + "\nObject.assign(out, { weekStartOf, workWeekDays });", { out, Date });
    return out;
})();
// The days a view shows for a day, as CalendarView.daysFor lays them out (week: 7 days from the
// week's first day; workweek: its work days).
const daysOf = (view, d, weekStart) => view === "workweek"
    ? Array.from(layout.workWeekDays(d, weekStart, [1, 2, 3, 4, 5]))
    : Array.from({ length: 7 }, (_, i) => { const s = layout.weekStartOf(d, weekStart); return new Date(s.getFullYear(), s.getMonth(), s.getDate() + i); });
const ymd = d => `${d.getFullYear()}-${d.getMonth() + 1}-${d.getDate()}`;

test("the harness's lookup view holds a weekend meeting; the default work week doesn't", () => {
    assert.equal(LOOKUP_VIEW, "week");
    const sunday = new Date(2026, 11, 20, 15, 0), saturday = new Date(2026, 11, 26, 10, 0);
    for (const weekStart of [0, 1]) {
        for (const d of [sunday, saturday, new Date(2026, 11, 22, 9, 0)]) {
            assert.ok(daysOf(LOOKUP_VIEW, d, weekStart).some(x => ymd(x) === ymd(d)), `${ymd(d)} in ${LOOKUP_VIEW} (week from ${weekStart})`);
        }
        for (const d of [sunday, saturday]) {
            assert.ok(!daysOf("workweek", d, weekStart).some(x => ymd(x) === ymd(d)), `the trap: ${ymd(d)} not in the work week`);
        }
    }
});

test("--calendar-test and --cal-cancel set the lookup view", () => {
    const read = f => readFileSync(new URL(`../qml/${f}`, import.meta.url), "utf8");
    assert.match(read("HarnessMode_calendar_test.qml"), /needCalendar\(\)\.view = CalTestEvents\.LOOKUP_VIEW/);
    assert.match(read("HarnessMode_cal_test.qml"), /else if \(arg\("cal-cancel"\)\) needCalendar\(\)\.view = CalTestEvents\.LOOKUP_VIEW/);
});

test("an event whose id changes form is followed by its iCalUId: not cancelled, not reported so", () => {
    // (Codex on #786: a new work-account event opened under its REST id can come back under its
    // immutable id with the same iCalUId, uncancelled; the old check said true as the id vanished.)
    const opened = { id: "AAMkREST152", ical_uid: "040000008200E0", subject: "S" };
    const refreshed = [{ id: "AAkALgIMMUTABLE", ical_uid: "040000008200E0", subject: "S", is_cancelled: false }];
    assert.equal(cancelledEvent(refreshed, opened), false);
    assert.equal(cancelledEvent([{ ...refreshed[0], is_cancelled: true }], opened), true);
    assert.equal(cancelledEvent([], opened), true);
});

test("the meeting just made is the new one with the subject, never a rerun's older one", () => {
    const older = { id: "OLD", ical_uid: "U-OLD", subject: "OST guard check 1" };
    const made = { id: "NEW", ical_uid: "U-NEW", subject: "OST guard check 1" };
    const other = { id: "X", ical_uid: "U-X", subject: "Something else" };
    assert.deepEqual(madeSince([older], [older, made, other], "OST guard check 1"), { event: made, ambiguous: false });
    // (Its id changed form since: still the older one by its iCalUId, so not new.)
    assert.deepEqual(madeSince([older], [{ ...older, id: "OLD-IMM" }], "OST guard check 1"), { event: null, ambiguous: false });
    assert.equal(madeSince([], [older, made], "OST guard check 1").ambiguous, true);
});
