// Which calendar a calendar action's answer belongs to
// (desktop/qml/calendar_place.mjs, TASK-0414): the main window's calendar
// and the Calendar window's (Open in new window) share one backend.
// `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import * as P from "../qml/calendar_place.mjs";

test("an answer goes to the window that asked, anything else to the main window", () => {
    P.reset();
    const win = P.newToken();
    assert.equal(win, 1);
    // The main window's calendar marks nothing: its answers are 0's.
    assert.equal(P.take("prefs"), 0);
    P.asked("prefs", win);
    P.asked("calendars", win);
    assert.equal(P.take("prefs"), win);
    // Taken once: the next prefs answer is the main window's again.
    assert.equal(P.take("prefs"), 0);
    assert.equal(P.take("calendars"), win);
    assert.equal(P.take("detail"), 0);
});

test("two answers to one action go to the windows in the order they asked", () => {
    P.reset();
    const a = P.newToken(), b = P.newToken();
    P.asked("meetNow", a);
    P.asked("meetNow", b);
    assert.equal(P.take("meetNow"), a);
    assert.equal(P.take("meetNow"), b);
    assert.equal(P.take("meetNow"), 0);
});

test("a closed window waits for nothing", () => {
    P.reset();
    const a = P.newToken(), b = P.newToken();
    P.asked("schedule", a);
    P.asked("schedule", b);
    P.asked("detail", a);
    P.forget(a);
    assert.equal(P.take("schedule"), b);
    assert.equal(P.take("detail"), 0);
});

test("nothing is marked without an action and a window", () => {
    P.reset();
    P.asked("", 1);
    P.asked("prefs", 0);
    assert.equal(P.take(""), 0);
    assert.equal(P.take("prefs"), 0);
});
