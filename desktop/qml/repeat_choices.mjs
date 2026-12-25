// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// A monthly or yearly repeat's day choices in the meeting form, as Teams
// 26334's time panel offers them (TASK-1098): "On day 24" (a year: "On
// December 24"), "On the fourth Thursday" and, in a month's fourth or fifth
// week, "On the last Thursday" (a year: "… of December"). Measured in Teams'
// panel (calrel1, calrel2, cal62b, cov1015; 2026-12-24):
//   day 18 (third Friday)       day 18 / third Friday
//   day 8 (second Monday)       day 8 / second Monday
//   day 24 (fourth Thursday,    day 24 / fourth Thursday / last Thursday
//     not the month's last)
//   day 28 (fourth and last)    day 28 / fourth Thursday / last Thursday
//   day 31 (fifth Thursday)     day 31 / last Thursday (no "fifth")
// A relative choice stays relative when the Start date moves and takes the
// new date's place, Last only in a fifth week (calrel2: "fourth" selected,
// Start moved to Dec 18 → third Friday, Dec 31 → last Thursday, Jan 28 →
// fourth Thursday; Teams sent Third, Last, Fourth). Not measured: a selected
// "last" moved to a fourth-week date; it follows the same rule.
// Places as Teams' middle tier numbers them (its bundle: First 0 … Fourth 3,
// Last 4; weekdays Sunday 0 … Saturday 6, as Date.getDay()). Every day is
// the date's own local one: the form's dates are in the event's zone.
// Node's tests: desktop/tests/repeat_choices.test.mjs.

export const LAST = 4;

function daysIn(y, m) {
    return new Date(y, m + 1, 0).getDate();
}

/// The date's week of its month (1-5) and whether it is the month's last
/// such weekday.
export function placeOf(d) {
    const day = d.getDate();
    return { week: Math.ceil(day / 7), last: day + 7 > daysIn(d.getFullYear(), d.getMonth()) };
}

/// The choices for a monthly or yearly repeat from `d`, in Teams' order:
/// {by: "date"}, then {by: "relative", place} (0-3), then the last one.
export function choices(d) {
    const w = placeOf(d).week, out = [{ by: "date" }];
    if (w <= 4) out.push({ by: "relative", place: w - 1 });
    if (w >= 4) out.push({ by: "relative", place: LAST });
    return out;
}

/// The relative choice's place once the Start date is `d`: the date's own,
/// Last in a fifth week.
export function placeFor(d) {
    const w = placeOf(d).week;
    return w <= 4 ? w - 1 : LAST;
}

/// The choice after the Start date moved to `d`: by date stays by date; a
/// relative one takes `d`'s place.
export function follow(choice, d) {
    if (!choice || choice.by !== "relative") return { by: "date" };
    return { by: "relative", place: placeFor(d) };
}

/// The first day a relative choice falls on from `d`: `d` itself, but for
/// "last" on a fourth-week day that isn't the month's last, which is that
/// month's last such weekday (a week later). By date: `d`.
export function firstDay(choice, d) {
    if (!choice || choice.by !== "relative" || choice.place !== LAST || placeOf(d).last) return d;
    const n = new Date(d);
    n.setDate(n.getDate() + 7);
    return n;
}

/// The choice a series read from elsewhere has (Graph's pattern: type,
/// daysOfWeek, index), or null for one the form can't show as it is: a
/// relative rule over several weekdays ("the first weekday"), or one whose
/// weekday or place isn't the start's (the series' own rule then stays as
/// read, TASK-1065).
export function readChoice(pattern, d) {
    const t = String((pattern && pattern.type) || "").toLowerCase();
    if (t === "absolutemonthly" || t === "absoluteyearly") return { by: "date" };
    if (t !== "relativemonthly" && t !== "relativeyearly") return null;
    const names = ["sunday", "monday", "tuesday", "wednesday", "thursday", "friday", "saturday"];
    const days = (pattern.daysOfWeek || []).map(x => names.indexOf(String(x).toLowerCase()));
    const place = ["first", "second", "third", "fourth", "last"].indexOf(String(pattern.index || "first").toLowerCase());
    if (days.length !== 1 || days[0] !== d.getDay() || place < 0) return null;
    // ("Last" on the month's last such day; otherwise the start's own place.)
    if (place === LAST ? !placeOf(d).last : place !== placeOf(d).week - 1) return null;
    return { by: "relative", place: place };
}

/// The form's pattern for a relative choice, as Teams' middle tier takes a
/// new event's (its bundle's builder: patternType 4 relativeMonthly
/// {interval, dayOfTheWeek, dayOfTheWeekIndex}, 6 relativeYearly {month,
/// dayOfTheWeek, dayOfTheWeekIndex}; a year has no interval).
export function relativePattern(unit, interval, place, d) {
    if (unit === "month")
        return { patternType: 4, relativeMonthly: { interval: interval, dayOfTheWeek: d.getDay(), dayOfTheWeekIndex: place } };
    return { patternType: 6, relativeYearly: { month: d.getMonth() + 1, dayOfTheWeek: d.getDay(), dayOfTheWeekIndex: place } };
}

/// A repeat's one rule (TASK-1098): from its unit, interval, weekdays, its
/// own day `d` and its day choice, the pattern the form saves (patternType
/// 1 daily, 2 weekly, 3 monthly, 4 relativeMonthly, 5 yearly, 6
/// relativeYearly, with `choice`: a month's or year's, `{by: "date"}` when
/// undefined, null for a rule the form can't show). The words, the key, the
/// save and the suggestions all read it (ruleDay, suggestionPattern), so
/// none of them works out the day for itself.
export function rule(unit, interval, days, d, choice) {
    const n = Math.max(1, interval), r = { unit: unit, interval: n, days: days.slice().sort() };
    if (unit === "day") return Object.assign(r, { patternType: 1, daily: { interval: n } });
    if (unit === "week") return Object.assign(r, { patternType: 2, weekly: { interval: n, daysOfTheWeek: r.days } });
    r.choice = choice === undefined ? { by: "date" } : choice;
    if (r.choice && r.choice.by === "relative") return Object.assign(r, relativePattern(unit, n, r.choice.place, d));
    if (unit === "month") return Object.assign(r, { patternType: 3, monthly: { interval: n, dayOfMonth: d.getDate() } });
    return Object.assign(r, { patternType: 5, yearly: { interval: n, month: d.getMonth() + 1, dayOfMonth: d.getDate() } });
}

/// The day a month's or year's rule names, as its words say it: `{date}` or
/// `{weekday, place}` (Sunday 0; First 0 … Last 4), with `month` (1-12) for
/// a year's; null for a day's or week's.
export function ruleDay(r) {
    if (r.relativeMonthly) return { weekday: r.relativeMonthly.dayOfTheWeek, place: r.relativeMonthly.dayOfTheWeekIndex };
    if (r.relativeYearly) return { weekday: r.relativeYearly.dayOfTheWeek, place: r.relativeYearly.dayOfTheWeekIndex, month: r.relativeYearly.month };
    if (r.monthly) return { date: r.monthly.dayOfMonth };
    if (r.yearly) return { date: r.yearly.dayOfMonth, month: r.yearly.month };
    return null;
}

/// The rule as the time panel's suggestions ask Outlook's scheduling
/// service for a series (findmeetingtimes' `patternedRecurrence.pattern`,
/// captured 2026-11-24 for a weekly one: `{type: "weekly", interval,
/// firstDayofWeek: "Sunday", daysOfWeek: [4]}`, weekdays as numbers). A
/// relative one names its weekday and place the same way, `daysOfWeek:
/// [4], index: 3` (Graph's relativeMonthly and relativeYearly with their
/// weekIndex as a number, as the weekdays are); not captured.
export function suggestionPattern(r) {
    const p = { type: ["", "daily", "weekly", "absoluteMonthly", "relativeMonthly", "absoluteYearly", "relativeYearly"][r.patternType],
                interval: r.interval, firstDayofWeek: "Sunday" };
    const k = ruleDay(r);
    if (r.weekly) p.daysOfWeek = r.weekly.daysOfTheWeek.slice();
    if (k && k.place !== undefined) { p.daysOfWeek = [k.weekday]; p.index = k.place; }
    if (k && k.date !== undefined) p.dayOfMonth = k.date;
    if (k && k.month !== undefined) p.month = k.month;
    return p;
}
