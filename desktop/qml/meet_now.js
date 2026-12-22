// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
.pragma library

// Calendar > Meet now's two buttons (TASK-0976), as plain functions;
// desktop/tests/meet_now.test.mjs runs them under Node.
//
// Teams' flyout (26334, module 340559) keeps the meeting that "Get a link
// to share" made (useGetInstantMeetingLink: its eventData), and "Start
// meeting" then starts that same meeting (useStartInstantMeetingFromLink:
// the event as existingEvent, named by its subject). Only without a link
// does Start make a meeting (useStartInstantMeeting). Before, OST's Start
// always made a new one, so whoever had the shared link waited in an empty
// meeting.
//
// `panel` is the panel's state: {link, linkSubject, busy}. Each function
// returns the calendar action to send ({op, args}), or {} for none.

/// "Start meeting" with `typed` in the name field.
function start(panel, typed) {
    if (panel.busy) return {};
    if (panel.link)
        return { op: "meetNowStart", args: { joinUrl: panel.link, subject: panel.linkSubject || name(typed) } };
    return { op: "meetNow", args: { subject: name(typed), start: true } };
}

/// "Get a link to share" (or, once there is a link, "Copy link": {copy}).
function getLink(panel, typed) {
    if (panel.link) return { copy: panel.link };
    if (panel.busy) return {};
    return { op: "meetNow", args: { subject: name(typed), start: false } };
}

/// The meeting's name as sent: what was typed, else "Meeting".
function name(typed) {
    const t = String(typed || "").trim();
    return t || "Meeting";
}
