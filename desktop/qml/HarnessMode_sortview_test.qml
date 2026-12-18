// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --sortview-test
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

    // --sortview-test: My files sorted by Modified (the header's arrow),
    // Compact List, Tiles, then Details with nothing selected (the folder's
    // activity).
    Timer {
        running: Qt.application.arguments.indexOf("--sortview-test") >= 0 && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        onTriggered: {
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            const d = needOneDrive().driveData
            const log = (tag, x) => console.warn("SORTVIEW", tag, JSON.stringify(x))
            if (step === 0) { rail.current = "onedrive"; needOneDrive().open("myfiles") }
            else if (step === 2 && !(d.items || []).length) return
            else if (step === 2) { log("modified asc", needOneDrive().sortForTest("modified", true)); log("size desc", needOneDrive().sortForTest("size", false)); log("modified", needOneDrive().sortForTest("modified", true)) }
            else if (step === 3) cap("sorted")
            else if (step === 4) { needOneDrive().sortForTest("", true); needOneDrive().setViewForTest("compact") }
            else if (step === 5) cap("compact")
            else if (step === 6) needOneDrive().setViewForTest("tiles")
            else if (step === 8) cap("tiles")
            else if (step === 9) { needOneDrive().setViewForTest("list"); needOneDrive().folderDetailsForTest() }
            else if (step === 11 && needOneDrive().detailsForTest().loading) return
            else if (step === 11) { log("folder details", needOneDrive().detailsForTest()); cap("folder-details") }
            else if (step === 12) Qt.quit()
            step++
        }
    }
    ]
}
