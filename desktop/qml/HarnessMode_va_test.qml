// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --va-test
//
// A test-harness mode (TASK-0866), moved out of HarnessTimers.qml. Only
// test-harness builds have it (desktop/build.rs). HarnessTimers.qml makes
// it when the run has one of the flags above ("always": in every harness
// run), in its own context: harness.<name>, HarnessTimers.qml's ids and
// Main.qml's (window, backend, ...) are in scope here as they were there.
// tools/harness/harness_modes.py check keeps that line in step with the
// blocks' own running conditions.

import QtQuick
// The names this file reads unqualified are HarnessTimers.qml's and
// Main.qml's (its context), which the linter can't see from here:
// qmllint disable unqualified
QtObject {
    property list<QtObject> timers: [

    // --va-test (TASK-0217): Calendar ▸ New ▾ with Virtual appointment and
    // Live Event, the Virtual appointment form (a second guest added), the
    // "Teams Live Events is Retiring" dialog and the "New live event"
    // window. Sends nothing. Pictures -va-*.png; logs VA lines.
    Timer {
        running: Qt.application.arguments.indexOf("--va-test") >= 0 && backend.signedIn
        interval: 2000
        property int step: 0
        repeat: true
        onTriggered: {
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-va-" + n + ".png")))
            if (step === 1) rail.current = "calendar"
            else if (step === 3) needCalendar().openNewMenuForTest()
            else if (step === 4) { shot("menu"); needCalendar().closeNewMenuForTest(); needCalendar().openVirtualAppointment() }
            else if (step === 6) { console.warn("VA form", JSON.stringify(needCalendar().pageFormForTest().form(true))); shot("form") }
            else if (step === 7) needCalendar().pageFormForTest().guests = needCalendar().pageFormForTest().guests.concat([{ name: "", email: "" }])
            else if (step === 8) { shot("form-two-guests"); needCalendar().pageFormForTest().closed() }
            else if (step === 9) needCalendar().liveEventDialogForTest().open()
            else if (step === 10) { shot("live-event-dialog"); needCalendar().liveEventDialogForTest().close(); needCalendar().newLiveEventForTest().show() }
            else if (step === 11) { const w = needCalendar().newLiveEventForTest(); w.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-va-live-event-window.png"))) }
            else if (step === 12) { needCalendar().newLiveEventForTest().close(); console.warn("VA done"); Qt.quit() }
            step++
        }
    }
    ]
}
