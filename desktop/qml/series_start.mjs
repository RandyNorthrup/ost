// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// A series' start in the meeting form (TASK-1015). Teams 26334's time panel
// has one Start date for a series and no separate range start (cal54pre,
// testpc2, 2026-12-23): a series starts on the event's Start date, and moving
// that date moves the series with it. A series read from elsewhere (Outlook,
// Graph) may start its range later than its first event; it keeps that start
// until someone moves the Start date, so opening and saving it changes no date.

/// The local day a time falls on, at midnight.
export function dayOf(d) {
    return new Date(d.getFullYear(), d.getMonth(), d.getDate());
}

function sameDay(a, b) {
    return a.getFullYear() === b.getFullYear() && a.getMonth() === b.getMonth() && a.getDate() === b.getDate();
}

/// The series' new start and end once the event's start moves from `from` to
/// `to`, or null when the series stays as it is: while the form loads, for one
/// occurrence of a series (its own start isn't the series'), without a
/// previous start, and when only the time changed (a later range start read
/// from elsewhere is kept). Otherwise the series starts on `to`'s day; an
/// end ("Until") that would fall before it moves to that day, as a range may
/// not end before it starts.
export function afterMove({ loading, occurrence, start, end, from, to }) {
    if (loading || occurrence || !start || !from || !to) return null;
    if (Number.isNaN(from.getTime()) || Number.isNaN(to.getTime()) || sameDay(from, to)) return null;
    const s = dayOf(to);
    if (s.getTime() === start.getTime()) return null;
    return { start: s, end: end && end.getTime() < s.getTime() ? new Date(s) : end };
}

