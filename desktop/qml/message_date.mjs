// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Teams 26304's day rule for a message's date (866788 `Yq`, and `r6`,
// which adds the time): shared by chat and post headers, call rows, date
// dividers and search's message cards (TASK-0450, TASK-0451). Tested by
// desktop/tests/message_date.test.mjs.
//
// - today: the time alone (or "Today" for a divider);
// - yesterday (the calendar day before): "Yesterday";
// - fewer than 7 whole days back (date-fns differenceInDays, so a message
//   7 calendar days back at a later hour than now is still 6 whole days):
//   the weekday. On winpc at 3:35 AM on 12/2, a post from 11/25 8:07 AM
//   reads "Wednesday 8:07 AM";
// - this year: the date without the year; before: with it.
//
// The chat list, the activity feed and Find in chat have no weekday at all
// (theme.sliceStamp; FindPane.when).

/// Fields compared in order, as date-fns' compareLocalAsc: -1, 0 or 1.
function compareLocal(a, b) {
    const d = a.getFullYear() - b.getFullYear() || a.getMonth() - b.getMonth() || a.getDate() - b.getDate()
        || a.getHours() - b.getHours() || a.getMinutes() - b.getMinutes() || a.getSeconds() - b.getSeconds()
        || a.getMilliseconds() - b.getMilliseconds();
    return d < 0 ? -1 : d > 0 ? 1 : 0;
}

/// Local calendar days from `d` to `now` (date-fns
/// differenceInCalendarDays(now, d)): 0 today, 1 yesterday.
export function calendarDays(d, now) {
    // (By the local dates' fields, so a daylight saving change between
    // them doesn't count.)
    const ms = Date.UTC(now.getFullYear(), now.getMonth(), now.getDate()) - Date.UTC(d.getFullYear(), d.getMonth(), d.getDate());
    return Math.round(ms / 86400000);
}

/// Whole days from `d` to `now` (date-fns differenceInDays(now, d)): the
/// calendar days, less one when the last day isn't full (the time of day
/// of `d` is later than now's).
export function wholeDays(d, now) {
    const left = new Date(now.getTime());
    const sign = compareLocal(left, d);
    const diff = Math.abs(calendarDays(d, left));
    left.setDate(left.getDate() - sign * diff);
    const notFull = compareLocal(left, d) === -sign ? 1 : 0;
    const r = sign * (diff - notFull);
    return r === 0 ? 0 : r;
}

/// Which day part Teams writes for a message sent at `d`, seen at `now`:
/// "today", "yesterday", "weekday", "date" (this year) or "dateYear".
export function dayKind(d, now) {
    const days = calendarDays(d, now);
    if (days === 0) return "today";
    if (days === 1) return "yesterday";
    if (wholeDays(d, now) < 7) return "weekday";
    return d.getFullYear() === now.getFullYear() ? "date" : "dateYear";
}
