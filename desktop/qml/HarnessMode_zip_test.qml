// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --zip-test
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

    // --zip-test: Download of the Notebooks folder (Notebooks.zip) and of
    // ost-share-test.txt with ost-open-test.docx (OneDrive_1_….zip), both
    // made by OneDrive's media service, into the download folder.
    Timer {
        running: Qt.application.arguments.indexOf("--zip-test") >= 0 && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        onTriggered: {
            const d = needOneDrive().driveData, fa = needOneDrive().fileActions
            const find = n => (d.items || []).find(i => i.name === n)
            const log = (tag, x) => console.warn("ZIP", tag, JSON.stringify(x))
            if (step === 0) { rail.current = "onedrive"; needOneDrive().open("myfiles") }
            else if (step === 2 && !find("Notebooks")) return
            else if (step === 2) { log("folder menu", fa.menuForTest(find("Notebooks"))); fa.actForTest(find("Notebooks"), "Download") }
            else if (step === 3) log("folder progress", fa.stateForTest().toast)
            else if (step === 7) { log("folder done", fa.stateForTest().toast); needOneDrive().selectForTest(["ost-share-test.txt", "ost-open-test.docx"]); fa.actMany(needOneDrive().selection, "Download") }
            else if (step === 8) log("two progress", fa.stateForTest().toast)
            else if (step === 12) { log("two done", fa.stateForTest().toast); Qt.quit() }
            step++
        }
    }
    ]
}
