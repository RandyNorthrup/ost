// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --calendar-test
//
// A test-harness mode (TASK-0866), moved out of HarnessTimers.qml. Only
// test-harness builds have it (desktop/build.rs). HarnessTimers.qml makes
// it when the run has one of the flags above ("always": in every harness
// run), in its own context: harness.<name>, HarnessTimers.qml's ids and
// Main.qml's (window, backend, ...) are in scope here as they were there.
// tools/harness/harness_modes.py check keeps that line in step with the
// blocks' own running conditions.

import QtQuick
import "cal_test_events.mjs" as CalTestEvents
// The names this file reads unqualified are HarnessTimers.qml's and
// Main.qml's (its context), which the linter can't see from here:
// qmllint disable unqualified
QtObject {
    property list<QtObject> timers: [

    // --calendar-test: schedule a Teams meeting tomorrow 3 PM in the test
    // account's calendar, then report whether it came back with a link.
    // It invites no one (its attendee list is empty; TASK-0841). Its
    // subject is this run's own ("OST calendar test: created from OST
    // <UTC time>"), and it logs the made event's id, so a later step
    // (--cal-cancel-id=) acts on this run's meeting only (TASK-0835).
    Timer {
        running: Qt.application.arguments.indexOf("--calendar-test") >= 0 && backend.signedIn
        interval: 4000
        property int step: 0
        property string subject: ""
        property int waits: 0
        repeat: true
        onTriggered: {
            if (step === 0) {
                rail.current = "calendar"
                const s = new Date(); s.setDate(s.getDate() + 1); s.setHours(15, 0, 0, 0)
                const e = new Date(s.getTime() + 30 * 60000)
                // (The whole week: tomorrow can be a weekend day, which the work week view leaves out.)
                needCalendar().view = CalTestEvents.LOOKUP_VIEW
                needCalendar().start = needCalendar().startFor(s)
                subject = CalTestEvents.runSubject("OST calendar test: created from OST", new Date())
                backend.createEvent(subject, s.toISOString().replace(/\.\d+Z$/, "Z"), e.toISOString().replace(/\.\d+Z$/, "Z"), "", true)
            } else if (step === 2) {
                const ev = CalTestEvents.bySubject(JSON.parse(calendarBackend.calendarJson || "[]"), subject).event
                // (Tomorrow can be next week, whose events load after the switch above: wait for
                // the meeting up to 40 s more before saying it wasn't made. Live 2026-12-19, a
                // Saturday: it was made, and step 2 came too early.)
                if (!ev && waits < 10) { waits++; return }
                console.warn("CALENDAR created", !!ev, "teams link", !!(ev && ev.join_url), "status", backend.statusText, "id", ev ? ev.id : "", "subject", subject)
                window.contentItem.grabToImage(r => { r.saveToFile(window.shotPath.replace(".png", "-cal.png")); Qt.quit() })
            }
            step++
        }
    }
    ]
}
