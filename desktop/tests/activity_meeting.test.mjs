// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import { test } from "node:test";
import assert from "node:assert/strict";
import { previousTimeOf, allDayDays, sameDays } from "../qml/activity_meeting.mjs";

const link = ctx => "https://teams.microsoft.com/l/meeting/details?eventId=AAMk%3D&orderBy=1797790534603&context=" + encodeURIComponent(JSON.stringify(ctx));

test("an update's link names the old time", () => {
    // cal38: "OST Test 6 updated", moved from 19:00-19:30 to 19:30-20:00 UTC.
    const ctx = { providerType: 0, calendarType: "User", conversationId: "19:meeting_x@thread.v2",
                  notification: { type: 1, data: { oldTime: { startTime: "2026-12-21T19:00:00Z", endTime: "2026-12-21T19:30:00Z" } } } };
    assert.deepEqual(previousTimeOf(link(ctx)), { start: Date.parse("2026-12-21T19:00:00Z"), end: Date.parse("2026-12-21T19:30:00Z") });
});

test("a link without one names none", () => {
    assert.equal(previousTimeOf(link({ providerType: 0, calendarType: "User" })), null);
    assert.equal(previousTimeOf(link({ notification: { type: 2, data: {} } })), null);
    assert.equal(previousTimeOf("https://teams.microsoft.com/l/meeting/details?eventId=AAMk"), null);
    assert.equal(previousTimeOf(""), null);
    assert.equal(previousTimeOf(undefined), null);
});

test("a context that isn't JSON or times that don't parse name none", () => {
    assert.equal(previousTimeOf("https://teams.microsoft.com/l/meeting/details?context=%7Bnot"), null);
    assert.equal(previousTimeOf("https://teams.microsoft.com/l/meeting/details?context=%E0%A4%A"), null);
    assert.equal(previousTimeOf(link({ notification: { data: { oldTime: { startTime: "soon", endTime: "2026-12-21T19:30:00Z" } } } })), null);
    assert.equal(previousTimeOf(link({ notification: { data: { oldTime: { startTime: "2026-12-21T20:00:00Z", endTime: "2026-12-21T19:30:00Z" } } } })), null);
    assert.equal(previousTimeOf(link({ notification: { data: { oldTime: "2026-12-21" } } })), null);
});

test("only notification.data.oldTime counts, nothing else in the context", () => {
    const old = { startTime: "2026-12-21T19:00:00Z", endTime: "2026-12-21T19:30:00Z" };
    const decoy = { startTime: "2026-12-22T08:00:00Z", endTime: "2026-12-22T09:00:00Z" };
    // Times elsewhere in the context (its top level, an oldTime beside
    // notification, the notification's own level, a newTime) are ignored.
    const noisy = { startTime: decoy.startTime, endTime: decoy.endTime, oldTime: decoy, conversationId: "19:meeting_x@thread.v2",
                    notification: { type: 1, oldTime: decoy, startTime: decoy.startTime, data: { newTime: decoy, oldTime: old } } };
    assert.deepEqual(previousTimeOf(link(noisy)), { start: Date.parse(old.startTime), end: Date.parse(old.endTime) });
    // Without notification.data.oldTime, none of them is taken.
    for (const ctx of [{ startTime: decoy.startTime, endTime: decoy.endTime }, { oldTime: decoy }, { notification: { oldTime: decoy } },
                       { notification: { data: { newTime: decoy } } }, { data: { oldTime: decoy } }]) {
        assert.equal(previousTimeOf(link(ctx)), null, JSON.stringify(ctx));
    }
    // Another query value holding the same JSON isn't read either.
    assert.equal(previousTimeOf("https://teams.microsoft.com/l/meeting/details?eventId=" + encodeURIComponent(JSON.stringify({ notification: { data: { oldTime: old } } }))), null);
});

test("an all-day range's days: its start's date to the day before its end", () => {
    // Floating dates at UTC midnight: those dates, whatever the zone.
    const one = allDayDays(Date.parse("2026-12-21T00:00:00Z"), Date.parse("2026-12-22T00:00:00Z"));
    assert.equal(one.first.getTime(), new Date(2026, 11, 21).getTime());
    assert.equal(one.last.getTime(), new Date(2026, 11, 21).getTime());
    const two = allDayDays(Date.parse("2026-12-21T00:00:00Z"), Date.parse("2026-12-23T00:00:00Z"));
    assert.equal(two.last.getTime(), new Date(2026, 11, 22).getTime());
    // Local midnights (the page's own, end inclusive already the day
    // after): their local dates.
    const local = allDayDays(new Date(2026, 11, 21, 0, 0).getTime(), new Date(2026, 11, 22, 0, 0).getTime());
    assert.equal(local.first.getTime(), new Date(2026, 11, 21).getTime());
    // An end at or before the start: one day.
    const odd = allDayDays(Date.parse("2026-12-21T00:00:00Z"), Date.parse("2026-12-21T00:00:00Z"));
    assert.equal(odd.last.getTime(), odd.first.getTime());
});

test("two all-day ranges are the same days, or not", () => {
    const a = allDayDays(Date.parse("2026-12-21T00:00:00Z"), Date.parse("2026-12-22T00:00:00Z"));
    const b = { first: new Date(2026, 11, 21), last: new Date(2026, 11, 21) };
    assert.ok(sameDays(a, b));
    assert.ok(!sameDays(a, { first: new Date(2026, 11, 21), last: new Date(2026, 11, 22) }));
});
