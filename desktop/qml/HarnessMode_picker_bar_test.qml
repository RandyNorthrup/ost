// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --picker-bar-test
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

    // --picker-bar-test: the cloud file picker's My files with its command
    // bar, the Upload and view menus, Compact List and Tiles, and Create a
    // folder (opened, a colour picked, closed: nothing is made). Logs
    // PICKERBAR lines; pictures picker-bar-*.png.
    Timer {
        running: Qt.application.arguments.indexOf("--picker-bar-test") >= 0 && backend.signedIn && harness.testGroupChat() !== null
        interval: 2500; repeat: true
        property int step: 0
        onTriggered: {
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-picker-bar-" + tag + ".png")))
            const log = (...a) => console.warn("PICKERBAR", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const p = conversation.cloudPickerForTest()
            switch (step) {
            case 0: { const c = harness.testGroupChat(); if (!c) { harness.stopNoTestChat(); return } chatBackend.selectChat(c.id, c.name); break }
            case 2: p.entry = "myfiles"; p.open(); break
            case 4: log("list", p.stateForTest()); cap("list"); break
            case 5: p.openForTest("view:compact"); break
            case 6: cap("compact"); break
            case 7: p.openForTest("view:tiles"); break
            case 8: cap("tiles"); break
            case 9: p.openForTest("view:list"); p.openForTest("people"); break
            case 11: log("people", p.stateForTest()); cap("people"); break
            case 12: p.openForTest("myfiles"); break
            case 14: p.openForTest("newfolder"); break
            case 15: cap("newfolder"); break
            case 16: p.newFolderColor = 5; break
            case 17: cap("newfolder-blue"); break
            case 18: p.closeDialogsForTest(); p.close(); break
            case 19: Qt.quit(); return
            }
            step++
        }
    }
    ]
}
