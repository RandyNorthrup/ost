// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// The calendar harness's own events (desktop/qml/cal_test_events.mjs,
// TASK-0835): a run's own subject, and a cancel checked by the id of the
// event it opened. `node --test desktop/tests/*.test.mjs`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { runSubject, bySubject, cancelledById } from "../qml/cal_test_events.mjs";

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
    assert.equal(cancelledById(gone, first.id), true);
    assert.equal(cancelledById(marked, first.id), true);
    // The old check by subject found the other meeting and said false.
    const bySubjectCheck = evs => { const e = evs.find(x => x.subject === BASE); return !e || e.is_cancelled; };
    assert.equal(bySubjectCheck(gone), false);
    // And the one not cancelled reads as not cancelled.
    assert.equal(cancelledById(gone, second.id), false);
});

test("one event or none by subject; no id is never cancelled", () => {
    const only = { id: "X", subject: "Other" };
    assert.deepEqual(bySubject([only], "Other"), { event: only, ids: ["X"], ambiguous: false });
    assert.deepEqual(bySubject([only], "Missing"), { event: null, ids: [], ambiguous: false });
    assert.deepEqual(bySubject(null, "Other"), { event: null, ids: [], ambiguous: false });
    assert.equal(cancelledById([only], ""), false);
});
