// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --column-settings-test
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

    // --column-settings-test (TASK-0189): My files' columns at --size: the
    // responsive widths, each header's menu, Widen column on Modified (+32),
    // a "drag" of Modified By to 200, Narrow column back under its
    // responsive width (no change shown), the setting kept; then the widths
    // are reset. COLSET lines; pictures column-settings-*.png.
    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--column-settings-test")) && backend.signedIn
        interval: 1500; repeat: true
        property int step: 0
        onTriggered: {
            const shots = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=/tmp").slice(8)
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(shots + "/column-settings-" + tag + ".png"))
            const log = (tag, x) => console.warn("COLSET", tag, JSON.stringify(x === undefined ? needOneDrive().columnsForTest() : x))
            const d = needOneDrive().driveData
            if (step === 0) { rail.current = "onedrive"; needOneDrive().open("myfiles") }
            else if (step === 2 && !(d.items || []).length) return
            else if (step === 2) { needOneDrive().columnResetForTest(); log("start") }
            else if (step === 3) { cap("start"); for (const c of ["name", "modified", "modified_by", "size", "sharing", ""]) log("menu " + (c || "activity"), needOneDrive().columnMenuForTest(c)) }
            else if (step === 4) cap("menu-sharing")
            else if (step === 5) { needOneDrive().columnMenuForTest("modified"); }
            else if (step === 6) cap("menu-modified")
            else if (step === 7) { const h = needOneDrive().columnHeadForTest("modified"); h.pickForTest(3, 0); log("widened modified") }
            else if (step === 8) { cap("widened"); needOneDrive().columnDragForTest("modified_by", 200); log("dragged modified_by to 200") }
            else if (step === 9) { cap("dragged"); needOneDrive().columnResizeForTest("size", false); needOneDrive().columnResizeForTest("size", false); log("narrowed size twice") }
            else if (step === 10) { log("kept", settingsBackend.setting("oneDriveColumnWidths")); cap("narrowed") }
            else if (step === 11) { needOneDrive().columnResetForTest(); log("reset") }
            else if (step === 12) Qt.quit()
            step++
        }
    }
    ]
}
