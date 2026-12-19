// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --folder-bar-test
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

    // --folder-bar-test: in My files › Recordings with nothing selected,
    // Teams' folder bar (Share, Copy link, Download, Open in OneDrive), the
    // trail under it and the list at 144.67; then a row selected (the trail
    // stays) and Share for the folder opened and closed.
    Timer {
        running: Qt.application.arguments.indexOf("--folder-bar-test") >= 0 && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        onTriggered: {
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            const log = (tag, x) => console.warn("FOLDERBAR", tag, JSON.stringify(x))
            const d = needOneDrive().driveData
            if (step === 0) { rail.current = "onedrive"; needOneDrive().open("myfiles") }
            else if (step === 1) {
                const r = (d.items || []).find(i => i.name === "Recordings")
                if (!r) return
                log("root", needOneDrive().folderBarForTest()); cap("root")
                needOneDrive().openFolder(r.name, r.drive_id, r.id)
            }
            else if (step === 2 && !needOneDrive().folderBarForTest().length) return
            else if (step === 2) { log("sub", needOneDrive().folderBarForTest()); cap("sub") }
            else if (step === 3) { const it = (d.items || [])[0]; needOneDrive().selectedIds = [it.id] }
            else if (step === 4) { log("selected", { bar: needOneDrive().barForTest(), folder: needOneDrive().folderBarForTest() }); cap("selected") }
            else if (step === 5) { needOneDrive().selectedIds = []; needOneDrive().folderBarRunForTest("Share") }
            else if (step === 6) { log("share", needOneDrive().fileActions.shareOpenForTest()); cap("share") }
            else if (step === 7) { needOneDrive().fileActions.closeAllForTest(); Qt.quit() }
            step++
        }
    }
    ]
}
