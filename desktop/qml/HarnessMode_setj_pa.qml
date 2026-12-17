// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --setj-pa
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

    // --setj-pa --shots=<dir> (TASK-0244 AC2): turns Intelligent call
    // delegation on when it is off; Custom instructions with a call
    // transfer target and a shared contact as Teams' pills (in the box
    // only, not saved), "@" typed and a contact picked; then Follow-ups
    // with custom hours (saved, read back, a second Monday slot), and puts
    // the hours and the feature back. SETJPA lines; pictures sj-*.png.
    Timer {
        running: Qt.application.arguments.indexOf("--setj-pa") >= 0 && backend.signedIn && !!chatBackend.teamsJson && settingsBackend.settingsJson.length > 0
        interval: 2000; repeat: true
        property int step: 0
        property bool wasOn: false
        property var hoursBefore: null
        onTriggered: {
            const dir = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=.").slice(8) + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + "sj-" + n + ".png"))
            const mt = () => JSON.parse(settingsBackend.settingsJson).mt || {}
            const pa = () => mt().attendant || {}
            const b = () => mt().bookings || {}
            const log = (tag, extra) => console.warn("SETJPA", tag, JSON.stringify(Object.assign({ on: pa().isEnabled, custom: b().hasCustomServiceWindows, windows: ((b().bookingServiceWindows || [])[0] || {}).bookableHours }, extra || {})))
            const sv = needSettings()
            const ci = () => sv.paChipsForTest()
            const week = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"]
            switch (step) {
            case 0: rail.current = "settings"; sv.pageForTest("calls"); wasOn = pa().isEnabled === true; log("start"); break
            case 1: if (!wasOn) settingsBackend.changeSetting("mt", "attendant", JSON.stringify({ isEnabled: true })); break
            case 3: settingsBackend.loadSettings(); break
            case 5: log("on (read back)"); sv.launchSection("personal_attendant_custom_instructions_title"); break
            case 6: sv.paForTest("showInstructions:Transfer to @OST Test 2 or @OST Test 3 when a caller asks about invoices."); break
            case 7: log("pills", ci()); shot("pills"); sv.paForTest("typeMention"); break
            case 8: log("mention menu", ci()); shot("mention-menu"); sv.paForTest("pickContact"); break
            case 9: log("contact picked", ci()); shot("pills-typed"); sv.launchSection("personal_attendant_booking_manage_hours"); break
            case 11: settingsBackend.changeSetting("mt", "bookings", JSON.stringify({ op: "load" })); break
            case 13: hoursBefore = JSON.parse(JSON.stringify(b())); log("follow-ups"); settingsBackend.changeSetting("mt", "bookings", JSON.stringify({ hasCustomServiceWindows: true, bookingServiceWindows: [{ bookableHours: week.map((d, i) => ({ day: d, timeSlots: i === 0 ? [{ start: 540, end: 1020 }, { start: 1080, end: 1140 }] : i < 5 ? [{ start: 540, end: 1020 }] : [] })) }] })); break
            case 15: settingsBackend.changeSetting("mt", "bookings", JSON.stringify({ op: "load" })); break
            case 17: log("custom hours (read back)"); sv.scrollToForTest(560); break
            case 18: shot("custom-hours"); sv.scrollToForTest(980); break
            case 19: shot("custom-hours-2"); settingsBackend.changeSetting("mt", "bookings", JSON.stringify({ hasCustomServiceWindows: false, bookingServiceWindows: [] })); break
            case 21: settingsBackend.changeSetting("mt", "bookings", JSON.stringify({ op: "load" })); break
            case 23: log("work hours again (read back)"); if (!wasOn) settingsBackend.changeSetting("mt", "attendant", JSON.stringify({ isEnabled: false })); break
            case 25: settingsBackend.loadSettings(); break
            case 27: log("end (read back)"); Qt.quit(); break
            }
            step++
        }
    }
    ]
}
