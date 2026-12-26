// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// A monthly or yearly repeat's day choices (desktop/qml/repeat_choices.mjs,
// TASK-1098), as Teams 26334's time panel offers them. `node --test desktop/tests/`.
// (The form's dates are in the event's zone: one test runs eight hours west of UTC,
// in a Node of its own, as a process reads its zone once.)
import { test } from "node:test";
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import * as C from "../qml/repeat_choices.mjs";

const at = (y, m, d, h = 9) => new Date(y, m - 1, d, h);
// A choice as Teams' panel words it, without the month (a year adds it).
const DAYS = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
const PLACES = ["first", "second", "third", "fourth", "last"];
const said = (c, d) => (c.by === "date" ? `On day ${d.getDate()}` : `On the ${PLACES[c.place]} ${DAYS[d.getDay()]}`);

test("the choices Teams offers, by the Start date's week of its month", () => {
    // [date, Teams' panel (source), and two cases of the short months' days 29-31]
    const table = [
        [at(2026, 12, 18), ["On day 18", "On the third Friday"]], // calrel2 a_edit_form
        [at(2027, 2, 8), ["On day 8", "On the second Monday"]], // cal62b r_wk_panel1
        [at(2026, 12, 24), ["On day 24", "On the fourth Thursday", "On the last Thursday"]], // calrel2 a/b/d_edit_panel: not the last (Dec 31 is)
        [at(2027, 1, 28), ["On day 28", "On the fourth Thursday", "On the last Thursday"]], // calrel2 d_edit_form: fourth and last
        [at(2026, 12, 31), ["On day 31", "On the last Thursday"]], // calrel2 b_edit_form: no "fifth"
        // Days 29-31 (the week rule above; where the server puts "day 31"
        // in a shorter month is the server's, not measured).
        [at(2027, 1, 29), ["On day 29", "On the last Friday"]],
        [at(2027, 1, 31), ["On day 31", "On the last Sunday"]],
        [at(2027, 2, 28), ["On day 28", "On the fourth Sunday", "On the last Sunday"]],
    ];
    for (const [d, want] of table) assert.deepEqual(C.choices(d).map(c => said(c, d)), want, d.toDateString());
});

test("a late-evening start eight hours west of UTC is that day's, not UTC's next one", () => {
    // Thu Jan 28 2027 23:30 at UTC-8 is Fri Jan 29 07:30 UTC. (Read in a Node
    // started with TZ set: setting it in this one isn't read everywhere. A
    // fixed zone, Etc/GMT+8: a real one's rules change with the zone data a
    // machine has, as British Columbia's did.)
    const script = `
        import * as C from ${JSON.stringify(new URL("../qml/repeat_choices.mjs", import.meta.url).href)};
        const d = new Date("2027-01-28T23:30:00-08:00");
        process.stdout.write(JSON.stringify({ zone: d.getTimezoneOffset(), utcDay: d.getUTCDay(), day: d.getDate(),
            choices: C.choices(d), pattern: C.relativePattern("month", 1, 3, d) }));`;
    const r = spawnSync(process.execPath, ["--input-type=module", "-e", script], { env: { ...process.env, TZ: "Etc/GMT+8" }, encoding: "utf8" });
    assert.equal(r.status, 0, r.stderr);
    const got = JSON.parse(r.stdout);
    assert.equal(got.zone, 480, "UTC-8: the zone was read");
    assert.equal(got.utcDay, 5);
    const d = new Date(2027, 0, got.day);
    assert.deepEqual(got.choices.map(c => said(c, d)), ["On day 28", "On the fourth Thursday", "On the last Thursday"]);
    assert.deepEqual(got.pattern, { patternType: 4, relativeMonthly: { interval: 1, dayOfTheWeek: 4, dayOfTheWeekIndex: 3 } });
});

test("a relative choice follows a moved Start date; by date stays by date", () => {
    const fourth = { by: "relative", place: 3 };
    // calrel2: "fourth" selected, the Start moved (Teams showed and sent these).
    const table = [
        [fourth, at(2026, 12, 18), "On the third Friday"], // sent Third/Friday
        [fourth, at(2026, 12, 31), "On the last Thursday"], // sent Last/Thursday
        [fourth, at(2027, 1, 28), "On the fourth Thursday"], // sent Fourth/Thursday
        [{ by: "date" }, at(2026, 12, 26), "On day 26"],
        // Not measured: "last" selected, moved to a fourth-week day; the same rule.
        [{ by: "relative", place: C.LAST }, at(2027, 1, 28), "On the fourth Thursday"],
    ];
    for (const [c, d, want] of table) assert.equal(said(C.follow(c, d), d), want, d.toDateString());
});

test("last on a fourth-week day that isn't the month's last starts a week later", () => {
    const last = { by: "relative", place: C.LAST };
    assert.deepEqual(C.firstDay(last, at(2026, 12, 24)), at(2026, 12, 31));
    assert.deepEqual(C.firstDay(last, at(2027, 1, 28)), at(2027, 1, 28));
    assert.deepEqual(C.firstDay({ by: "relative", place: 3 }, at(2026, 12, 24)), at(2026, 12, 24));
    assert.deepEqual(C.firstDay({ by: "date" }, at(2026, 12, 24)), at(2026, 12, 24));
});

test("a series read from elsewhere: its choice, or none where the form can't show it", () => {
    const d = at(2026, 12, 24);
    assert.deepEqual(C.readChoice({ type: "absoluteMonthly", dayOfMonth: 24 }, d), { by: "date" });
    assert.deepEqual(C.readChoice({ type: "relativeMonthly", daysOfWeek: ["thursday"], index: "fourth" }, d), { by: "relative", place: 3 });
    assert.deepEqual(C.readChoice({ type: "relativeYearly", daysOfWeek: ["Thursday"], index: "last", month: 12 }, at(2026, 12, 31)), { by: "relative", place: 4 });
    // Shown as read, never turned into something else: several weekdays,
    // another weekday or place than the start's.
    assert.equal(C.readChoice({ type: "relativeMonthly", daysOfWeek: ["monday", "tuesday", "wednesday", "thursday", "friday"], index: "second" }, d), null);
    assert.equal(C.readChoice({ type: "relativeMonthly", daysOfWeek: ["thursday"], index: "second" }, d), null);
    assert.equal(C.readChoice({ type: "relativeMonthly", daysOfWeek: ["thursday"], index: "last" }, d), null);
    assert.equal(C.readChoice({ type: "weekly", daysOfWeek: ["thursday"] }, d), null);
    // By date on a day its rule doesn't name: day 31 read from April 30,
    // February 29 from February 28, December 24 from a December 31 or a
    // November 24. Its own rule stays; the form's date is another one.
    assert.equal(C.readChoice({ type: "absoluteMonthly", dayOfMonth: 31 }, at(2027, 4, 30)), null);
    assert.equal(C.readChoice({ type: "absoluteYearly", dayOfMonth: 29, month: 2 }, at(2027, 2, 28)), null);
    assert.equal(C.readChoice({ type: "absoluteYearly", dayOfMonth: 24, month: 12 }, at(2026, 11, 24)), null);
    assert.deepEqual(C.readChoice({ type: "absoluteYearly", dayOfMonth: 24, month: 12 }, d), { by: "date" });
});

test("the suggestions ask for a rule the form can't show as it was read", () => {
    const r = C.rule("month", 2, [5], at(2027, 4, 30), null);
    r.graph = { pattern: { type: "absoluteMonthly", interval: 1, dayOfMonth: 31 } };
    assert.deepEqual(C.suggestionPattern(r), { type: "absoluteMonthly", interval: 2, firstDayofWeek: "Sunday", dayOfMonth: 31 });
    const w = C.rule("month", 1, [1], at(2027, 2, 1), null);
    w.graph = { pattern: { type: "relativeMonthly", interval: 1, daysOfWeek: ["Monday", "Tuesday"], index: "first" } };
    assert.deepEqual(C.suggestionPattern(w), { type: "relativeMonthly", interval: 1, firstDayofWeek: "Sunday", daysOfWeek: [1, 2], index: 0 });
    const y = C.rule("year", 1, [0], at(2027, 2, 28), null);
    y.graph = { pattern: { type: "absoluteYearly", interval: 1, dayOfMonth: 29, month: 2 } };
    assert.deepEqual(C.suggestionPattern(y), { type: "absoluteYearly", interval: 1, firstDayofWeek: "Sunday", dayOfMonth: 29, month: 2 });
});

test("the pattern a relative choice sends, as Teams' middle tier names it", () => {
    const d = at(2026, 12, 24);
    assert.deepEqual(C.relativePattern("month", 2, 3, d), { patternType: 4, relativeMonthly: { interval: 2, dayOfTheWeek: 4, dayOfTheWeekIndex: 3 } });
    assert.deepEqual(C.relativePattern("year", 1, 4, d), { patternType: 6, relativeYearly: { interval: 1, month: 12, dayOfTheWeek: 4, dayOfTheWeekIndex: 4 } });
});

test("one rule: the saved pattern, its day and the suggestions' pattern name the same day", () => {
    const thu24 = at(2026, 12, 24), thu31 = at(2026, 12, 31);
    const table = [
        // unit, day, choice, saved pattern, its day, the suggestions' pattern
        ["day", thu24, undefined, { patternType: 1, daily: { interval: 1 } }, null, { type: "daily" }],
        ["week", thu24, undefined, { patternType: 2, weekly: { interval: 1, daysOfTheWeek: [4] } }, null, { type: "weekly", daysOfWeek: [4] }],
        ["month", thu24, undefined, { patternType: 3, monthly: { interval: 1, dayOfMonth: 24 } }, { date: 24 }, { type: "absoluteMonthly", dayOfMonth: 24 }],
        ["month", thu24, { by: "relative", place: 3 }, { patternType: 4, relativeMonthly: { interval: 1, dayOfTheWeek: 4, dayOfTheWeekIndex: 3 } },
            { weekday: 4, place: 3 }, { type: "relativeMonthly", daysOfWeek: [4], index: 3 }],
        ["month", thu31, { by: "relative", place: 4 }, { patternType: 4, relativeMonthly: { interval: 1, dayOfTheWeek: 4, dayOfTheWeekIndex: 4 } },
            { weekday: 4, place: 4 }, { type: "relativeMonthly", daysOfWeek: [4], index: 4 }],
        ["year", thu24, { by: "date" }, { patternType: 5, yearly: { interval: 1, month: 12, dayOfMonth: 24 } }, { date: 24, month: 12 },
            { type: "absoluteYearly", dayOfMonth: 24, month: 12 }],
        ["year", thu24, { by: "relative", place: 3 }, { patternType: 6, relativeYearly: { interval: 1, month: 12, dayOfTheWeek: 4, dayOfTheWeekIndex: 3 } },
            { weekday: 4, place: 3, month: 12 }, { type: "relativeYearly", daysOfWeek: [4], index: 3, month: 12 }],
        // A rule the form can't show: its own day by date stands in.
        ["month", thu24, null, { patternType: 3, monthly: { interval: 1, dayOfMonth: 24 } }, { date: 24 }, { type: "absoluteMonthly", dayOfMonth: 24 }],
    ];
    for (const [unit, d, choice, saved, day, asked] of table) {
        const r = C.rule(unit, 1, [d.getDay()], d, choice), what = `${unit} ${JSON.stringify(choice)}`;
        const got = { patternType: r.patternType };
        for (const k of ["daily", "weekly", "monthly", "yearly", "relativeMonthly", "relativeYearly"]) if (r[k]) got[k] = r[k];
        assert.deepEqual(got, saved, what);
        assert.deepEqual(C.ruleDay(r), day, what);
        assert.deepEqual(C.suggestionPattern(r), Object.assign({ type: asked.type, interval: 1, firstDayofWeek: "Sunday" }, asked), what);
    }
});
