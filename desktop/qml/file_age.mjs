// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// How long ago a file was shared or changed, as Teams' search words it
// (its module 70312 `sL`, Teams 26334; TASK-0689). Whole units, rounded
// down: "14 days ago" for fourteen and a half. "Yesterday" is the second
// 24 hours, not the calendar day before, and from 30 days on it is the
// date, with the year only when that isn't this year's.
//
// The words are SearchView.qml's `ago`; tested by
// desktop/tests/file_age.test.mjs.

const MINUTE = 60;
const HOUR = 60 * MINUTE;
const DAY = 24 * HOUR;
const MONTH = 30 * DAY;

/// `{ unit, count, thisYear }` for a file's time `then` seen at `now`
/// (both anything `new Date` takes): unit "moment", "minute", "hour",
/// "yesterday", "day" or "date", or "" when `then` is no time. A time
/// still to come (the clocks differ) is a moment ago, as in Teams.
export function fileAge(then, now) {
    const at = new Date(then), today = new Date(now);
    const age = Math.floor((today.getTime() - at.getTime()) / 1000);
    const as = (unit, count) => ({ unit, count, thisYear: at.getFullYear() === today.getFullYear() });
    if (!then || isNaN(age)) return as("", 0);
    if (age < MINUTE) return as("moment", 0);
    if (age < HOUR) return as("minute", Math.floor(age / MINUTE));
    if (age < DAY) return as("hour", Math.floor(age / HOUR));
    if (age < 2 * DAY) return as("yesterday", 1);
    if (age < MONTH) return as("day", Math.floor(age / DAY));
    return as("date", 0);
}
