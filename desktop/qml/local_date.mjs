// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Dates by their local calendar fields, so a daylight saving change never
// moves an event a day or an hour (TASK-0463): a day isn't always 24 hours
// (23 in a spring-forward week, 25 in a fall-back one), and JavaScript
// reads a bare "YYYY-MM-DD" as UTC midnight, the day before in the
// Americas. Shared by Theme.qml, CalendarView.qml and MeetingForm.qml;
// tested by desktop/tests/local_date.test.mjs in several time zones.

const DAY_ONLY = /^(\d{4})-(\d{2})-(\d{2})$/;
const DATE_PREFIX = /^(\d{4})-(\d{2})-(\d{2})/;

/// A Date from a date, a time in ms, or an ISO string: a date-only string
/// ("2026-11-20") is that day's local midnight, not UTC's.
export function parse(v) {
    if (typeof v === "string") {
        const m = DAY_ONLY.exec(v.trim());
        if (m) return new Date(Number(m[1]), Number(m[2]) - 1, Number(m[3]));
    }
    return new Date(v);
}

/// An all-day event's own date as a local midnight: the date as written
/// when the time is midnight or has no offset ("2026-11-27T00:00:00Z" is
/// the 27th everywhere, as the event is), else the local date of the
/// moment (a local midnight sent in UTC).
export function allDayDate(iso) {
    const s = String(iso || "");
    const m = DATE_PREFIX.exec(s);
    if (!m) return parse(iso);
    const rest = s.slice(10);
    const offset = /(Z|[+-]\d{2}:?\d{2})$/i.test(rest);
    if (!offset || /^(T00:00(:00(\.0+)?)?)?(Z|[+-]\d{2}:?\d{2})?$/i.test(rest))
        return new Date(Number(m[1]), Number(m[2]) - 1, Number(m[3]));
    const d = new Date(s);
    return isNaN(d) ? new Date(Number(m[1]), Number(m[2]) - 1, Number(m[3])) : new Date(d.getFullYear(), d.getMonth(), d.getDate());
}

/// Calendar days from `from` to `to` by their local dates (0 the same day,
/// 1 the next), whatever the hours between them.
export function dayIndex(from, to) {
    const a = Date.UTC(from.getFullYear(), from.getMonth(), from.getDate());
    const b = Date.UTC(to.getFullYear(), to.getMonth(), to.getDate());
    return Math.round((b - a) / 86400000);
}

/// `d` moved by `n` calendar days, keeping its time of day.
export function addDays(d, n) {
    const x = new Date(d.getTime());
    x.setDate(x.getDate() + n);
    return x;
}

/// Minutes into the day that starts at `day0` (a local midnight) that `t`
/// is, by the wall clock (10:00 is 600 on a DST day too): 0 before the day,
/// 1440 after it.
export function minuteOfDay(t, day0) {
    const i = dayIndex(day0, t);
    if (i < 0) return 0;
    if (i > 0) return 1440;
    return t.getHours() * 60 + t.getMinutes() + t.getSeconds() / 60;
}

/// The minutes of the day starting at `day0` that the event from `s` to
/// `en` covers, as [from, to] by the wall clock; an event inside the hour a
/// fall-back change repeats (01:45 to the second 01:15) runs its own length
/// on from its start.
export function spanOfDay(s, en, day0) {
    const a = minuteOfDay(s, day0);
    const b = minuteOfDay(en, day0);
    if (b > a || en.getTime() <= s.getTime()) return [a, b];
    return [a, Math.min(1440, a + (en.getTime() - s.getTime()) / 60000)];
}

/// Whether `en` is a whole calendar day or more after `s` (the same time
/// of day the next day or later), however long that day is.
export function fullDayOrMore(s, en) {
    return en.getTime() >= addDays(s, 1).getTime();
}

/// The week rows a month grid needs for the month that holds `monthStart`,
/// weeks starting on `weekStart` (0 Sunday).
export function monthWeeks(monthStart, weekStart) {
    const ws = weekStart || 0;
    const first = new Date(monthStart.getFullYear(), monthStart.getMonth(), 1);
    const days = new Date(monthStart.getFullYear(), monthStart.getMonth() + 1, 0).getDate();
    const lead = (first.getDay() - ws + 7) % 7;
    return Math.ceil((lead + days) / 7);
}

/// The first `count` local whole hours at or after `fromMs` (ms each), one
/// local hour apart: a day view's hour lines. Whole local hours, not whole
/// UTC ones, so a zone half or a quarter of an hour off UTC (Kolkata,
/// Kathmandu) labels its lines at its own hours (#433's RSVP day view).
export function hourLines(fromMs, count) {
    const d = new Date(fromMs);
    if (d.getMinutes() || d.getSeconds() || d.getMilliseconds()) {
        d.setMinutes(0, 0, 0);
        d.setHours(d.getHours() + 1);
    }
    const out = [];
    for (let i = 0; i < count; i++) {
        out.push(d.getTime());
        d.setHours(d.getHours() + 1);
    }
    return out;
}
