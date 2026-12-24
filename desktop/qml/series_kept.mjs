// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// A series' own rule as read, in the meeting form (TASK-1065). The form shows
// a series read from elsewhere lossily ("the fourth Thursday" as a day of the
// month, "12 times" as no end); `read` marks a repeat as that reading, and
// while its unit and weekdays stay, Rust sends the series' own pattern and
// range kind (recurrenceKept) with what was changed of it: the count
// (`intervalSet`, Repeat every) and the end (`rangeSet`, an end date set or
// removed). A start date changed in Set recurrence moves the range's start
// under the same rule. A new unit or weekday is a new rule, the form's.
// Node's tests: desktop/tests/series_kept.test.mjs.

/// `to`, a repeat made from `from`, keeps `from`'s reading and what was
/// already changed of it.
export function keepRead(from, to) {
    if (!from || !from.read) return to;
    to.read = true;
    if (from.rangeSet) to.rangeSet = true;
    if (from.intervalSet) to.intervalSet = true;
    return to;
}

const time = d => (d ? d.getTime() : 0);

/// `made`, the repeat the form made from new values, after `was`: still the
/// rule as read while its unit and weekdays are, marked with what changed.
export function marked(was, made) {
    if (was && was.read && made.unit === was.unit
        && String(made.days.slice().sort()) === String(was.days.slice().sort())) {
        keepRead(was, made);
        if (time(made.end) !== time(was.end)) made.rangeSet = true;
        if (made.interval !== was.interval) made.intervalSet = true;
    }
    return made;
}

/// The form's flags for Rust (MeetingForm's recurrenceKept,
/// recurrenceRangeSet, recurrenceIntervalSet): only for a changed repeat.
export function flags(r, edited) {
    const kept = !!(edited && r && r.read);
    return {
        recurrenceKept: kept,
        recurrenceRangeSet: kept && !!r.rangeSet,
        recurrenceIntervalSet: kept && !!r.intervalSet,
    };
}
