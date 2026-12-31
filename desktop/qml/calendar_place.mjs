// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Which calendar a calendar action's answer belongs to (TASK-0414). The
// backend runs the actions of every calendar (the main window's and the
// Calendar window's, Open in new window) and answers each with
// calendarActionDone(op, …), in whatever order they finish. A Calendar
// window names itself in its actions' args ("_from": its key); the backend
// takes that out before running the action and gives it back as
// calendarActionFrom while the answer is delivered. Answers without one
// are the main window's calendar's (which also gets what the main window
// asks for itself: Meet now, Join with an ID, an agent's meeting). A
// meeting's page names itself too ("_page", its number, sent along in
// "_from"): the view shows one page after another, and an answer is only
// taken by the page that asked (TASK-1358). Tested by
// desktop/tests/calendar_place.test.mjs.

let next = 0;

/// A token for a new Calendar window, or a meeting's page as it opens (QML
/// loads an ECMAScript module once per engine, so the count is shared by
/// every window).
export function newToken() {
    next += 1;
    return next;
}

/// A Calendar window's key in the backend (its events in
/// calendar_windows_json, its actions' "_from").
export function windowKey(token) {
    return "calwin:" + token;
}

/// An action's args (JSON text) marked as asked for by the calendar `key`
/// ("": the main window's) and, with a "_page", by that page of it.
export function tag(argsJson, key) {
    let a;
    try { a = JSON.parse(argsJson || "{}"); } catch (e) { a = {}; }
    if (!a || typeof a !== "object" || Array.isArray(a)) a = {};
    const from = (key || "") + (a._page ? "#" + a._page : "");
    delete a._page;
    if (from) a._from = from;
    return JSON.stringify(a);
}

/// Where an answer goes, from the backend's calendarActionFrom and the
/// Calendar window's key ("" when none is open): "window", "main", or
/// "none" (a window that has closed since).
export function route(from, openKey) {
    const key = String(from || "").split("#")[0];
    if (!key) return "main";
    return key === openKey ? "window" : "none";
}

/// The page that asked, from calendarActionFrom (0: none did).
export function pageOf(from) {
    return Number(String(from || "").split("#")[1] || 0);
}

/// Whether an answer for a Calendar window closed since still has to be
/// said in the main window's calendar: a new meeting's options that
/// weren't set, or can't be (TASK-1091), which no one would learn of
/// otherwise.
export function outlivesWindow(op, resultJson) {
    if (op !== "newMeetingOptions" && op !== "retryMeetingOptions") return false;
    let r;
    try { r = JSON.parse(resultJson || "{}"); } catch (e) { return false; }
    if (!r) return false;
    return !!(r.gone || r.changed || (Array.isArray(r.failed) && r.failed.length > 0));
}
