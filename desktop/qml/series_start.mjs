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
/// from elsewhere is kept). Otherwise the series starts on `to`'s day. Its end
/// ("Until") stays, unless the new start is after it: then it moves on with
/// the start, as many days after it as it was before (Outlook's form in Teams
/// 26334, TASK-1147: a range may not end before it starts).
export function afterMove({ loading, occurrence, start, end, from, to }) {
    if (loading || occurrence || !start || !from || !to) return null;
    if (Number.isNaN(from.getTime()) || Number.isNaN(to.getTime()) || sameDay(from, to)) return null;
    const s = dayOf(to);
    if (s.getTime() === start.getTime()) return null;
    return { start: s, end: end && end.getTime() < s.getTime() ? addDays(s, daysBetween(start, end)) : end };
}

function addDays(d, n) {
    return new Date(d.getFullYear(), d.getMonth(), d.getDate() + n);
}

/// The weekdays of a new weekly series once its Start date moves to `to`, as
/// Outlook's form in Teams 26334 has them (TASK-1260, testpc2, 2026-12-28):
/// one weekday goes with the Start date, whether the form chose it or a
/// person did (Tuesday picked, Start moved to a Friday: Fridays); several
/// stay (Monday to Wednesday did). Only for a series made in the form: what
/// Teams does with one that was there before isn't measured.
export function daysAfterMove(days, to) {
    return days && days.length === 1 ? [to.getDay()] : days;
}

/// Whole days from `a` to `b` (both at midnight; a clock change in between
/// doesn't count).
function daysBetween(a, b) {
    return Math.round((Date.UTC(b.getFullYear(), b.getMonth(), b.getDate()) - Date.UTC(a.getFullYear(), a.getMonth(), a.getDate())) / 86400000);
}

/// `n` months after `d`, on the same day or the month's last if it has fewer
/// days (Nov 30 + 3 months: Feb 28).
export function addMonths(d, n) {
    const m = d.getMonth() + n, last = new Date(d.getFullYear(), m + 1, 0).getDate();
    return new Date(d.getFullYear(), m, Math.min(d.getDate(), last));
}

/// The end ("Until") Outlook's form in Teams 26334 gives a series of `unit`
/// starting on `start`'s day (TASK-1147, from its own code: three months for
/// a daily one, 25 weeks for a weekly one and for Custom, twelve months for a
/// monthly one, none for a yearly one), or null. Counted from the Start date as it is when the
/// repeat is chosen, whatever the interval and the weekdays: T1 (testpc2,
/// 2026-12-25) saved daily from Dec 31 until Mar 31, 2027 and weekly, made
/// a series on Fri Dec 25 before its Start moved to Jan 1, until Jun 18.
export function defaultEnd(unit, start) {
    const s = dayOf(start);
    if (unit === "day") return addMonths(s, 3);
    if (unit === "week") return addDays(s, 25 * 7);
    if (unit === "month") return addMonths(s, 12);
    return null;
}


/// A series made from a meeting that isn't one yet (Series, Recurring, or
/// the repeat list, in a new form or while editing): weekly on its weekday
/// from its own Start date, until Outlook's default end (`ends`) or with
/// none (Teams' own New meeting window, a channel meeting's, gives none:
/// its scheduling form's repeat list sends no end date).
export function defaultSeries(eventStart, ends) {
    const s = dayOf(eventStart);
    return { unit: "week", days: [s.getDay()], start: s, end: ends ? defaultEnd("week", s) : null };
}

/// The repeat list's choice `i` (1 Every weekday, 2 Daily, 3 Weekly,
/// 4 Monthly, 5 Yearly, 6 Custom) as Set recurrence opens with it: from the
/// meeting's own Start date, until that unit's default end when `ends`
/// (Every weekday and Custom are weekly ones), but for Custom on a series,
/// which keeps its own start and end (a series read from elsewhere keeps its
/// dates), and for a series' own unit, which keeps its end (an endless series
/// stays endless), and its own day (`day`: a range can start before the
/// series' first meeting).
export function preset(i, eventStart, series, ends) {
    const s = dayOf(eventStart), day = [s.getDay()];
    if (i === 6 && series) return { unit: series.unit, interval: series.interval, days: series.days, start: series.start, end: series.end, day: series.day || series.start };
    const p = [null, { unit: "week", days: [1, 2, 3, 4, 5] }, { unit: "day", days: day }, { unit: "week", days: day },
               { unit: "month", days: day }, { unit: "year", days: day }, { unit: "week", days: day }][i];
    if (!p) return null;
    // (The same unit again on a series keeps its end, as Outlook's list does.)
    const end = series && series.unit === p.unit ? series.end : ends ? defaultEnd(p.unit, s) : null;
    return { unit: p.unit, interval: 1, days: p.days, start: s, end: end, day: s };
}

/// The series once its unit changes to `unit` in the form, as Outlook's form
/// in Teams 26334 makes it: anew from the event's Start date (its weekday for
/// a weekly one), keeping the interval (a yearly one's is 1), until that
/// unit's default end when `ends`; an end picked before is replaced, and none
/// is kept without `ends`.
export function afterUnit(unit, interval, eventStart, end, ends) {
    const s = dayOf(eventStart);
    return { unit: unit, interval: unit === "year" ? 1 : interval, days: [s.getDay()], start: s, end: ends ? defaultEnd(unit, s) : end };
}
