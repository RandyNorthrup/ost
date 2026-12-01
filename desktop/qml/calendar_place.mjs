// Which calendar a calendar action's answer belongs to (TASK-0414). The
// backend runs the actions of every calendar (the main window's and the
// Calendar window's, Open in new window) and answers each with
// calendarActionDone(op, …), which names no calendar. A window's calendar
// marks the actions it asks for; the answer to a marked action goes to
// that window, any other to the main window's calendar (which also gets
// what the main window asks for itself: Meet now, Join with an ID, an
// agent's meeting). QML loads an ECMAScript module once per engine, so the
// main window and the Calendar window share this state, as
// onedrive_place.mjs does for OneDrive's two views. Tested by
// desktop/tests/calendar_place.test.mjs.

let next = 0;
/// The windows waiting for an answer, by action: [token, …] in the order
/// they asked.
let waiting = {};

/// A token for a new window calendar.
export function newToken() {
    next += 1;
    return next;
}

/// The calendar `token` has just asked for `op`.
export function asked(op, token) {
    if (!op || !token) return;
    (waiting[op] = waiting[op] || []).push(token);
}

/// The calendar an answer to `op` goes to: the first window still waiting
/// for one (taken off the list), else 0, the main window's.
export function take(op) {
    const list = waiting[op];
    if (!list || !list.length) return 0;
    const t = list.shift();
    if (!list.length) delete waiting[op];
    return t;
}

/// A window closed: it waits for nothing more.
export function forget(token) {
    for (const op of Object.keys(waiting)) {
        waiting[op] = waiting[op].filter(t => t !== token);
        if (!waiting[op].length) delete waiting[op];
    }
}

/// For tests: start over.
export function reset() {
    next = 0;
    waiting = {};
}
