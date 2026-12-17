// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --picker-views-test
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

    // --picker-views-test: the Copy to picker's view switch: List, Compact
    // List, then Tiles in My files and in Recordings (videos).
    Timer {
        running: Qt.application.arguments.indexOf("--picker-views-test") >= 0 && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        onTriggered: {
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            const d = needOneDrive().driveData, fa = needOneDrive().fileActions
            const st = () => fa.pickerStateForTest()
            if (step === 0) { rail.current = "onedrive"; needOneDrive().open("myfiles") }
            else if (step === 1) { const it = (d.items || []).find(i => i.name === "ost-share-test.txt"); if (!it) return; fa.actForTest(it, "Copy to") }
            else if (step === 2 && st().loading) return
            else if (step === 2) cap("list")
            else if (step === 3) fa.pickerViewForTest("compact")
            else if (step === 4) cap("compact")
            else if (step === 5) fa.pickerViewForTest("tiles")
            else if (step === 6) cap("tiles")
            else if (step === 7) console.warn("PVIEW into", fa.pickerIntoForTest("Recordings"))
            else if (step === 8 && st().loading) return
            else if (step === 9) cap("tiles-videos")
            else if (step === 10) { fa.pickerViewForTest("list"); cap("list-videos") }
            else if (step === 11) fa.pickerNavForTest(true, true)
            else if (step === 12) cap("rail")
            else if (step === 13) fa.pickerNavForTest(false, false)
            else if (step === 14) cap("browse-folded")
            else if (step === 15) { fa.pickerNavForTest(false, true); fa.closeAllForTest(); Qt.quit() }
            step++
        }
    }
    ]
}
