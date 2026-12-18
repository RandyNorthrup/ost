// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --personal-meet-test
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

    // --personal-meet-test <shot.png> (TASK-0298): a personal account's
    // Meet app, a meeting link made there (Create and copy link), the
    // calendar and its New meeting form, each captured (no clicks).
    Timer {
        property int step: 0
        running: Qt.application.arguments.indexOf("--personal-meet-test") >= 0 && backend.signedIn
        interval: 3000; repeat: true
        onTriggered: {
            const shot = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            const log = (...a) => console.warn("PMEET", ...a)
            step++
            if (step === 3) { rail.current = "meet"; log("links", needMeet().links.length) }
            else if (step === 5) { log("links", JSON.stringify(needMeet().links.map(l => l.title))); shot("meet") }
            else if (step === 6) calendarBackend.calendarAction("meetLink", JSON.stringify({ subject: "OST TEST 299 link " + new Date().toISOString().slice(11, 16), start: false }))
            else if (step === 10) { log("links after", JSON.stringify(needMeet().links.map(l => [l.title, l.join_url.slice(0, 32)]))); shot("meet-created") }
            else if (step === 11) rail.current = "calendar"
            else if (step === 13) { log("calendar", needCalendar().events.length); shot("calendar") }
            else if (step === 14) needCalendar().newMeeting()
            else if (step === 16) shot("new-meeting")
            else if (step === 17) { needCalendar().formOpen = false; Qt.quit() }
        }
    }
    ]
}
