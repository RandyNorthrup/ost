// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --preview-test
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

    // --preview-test: Preview of ost-share-test.txt (text) from its menu,
    // then Previous to ost-open-test.docx (Office, as PDF pages).
    Timer {
        running: Qt.application.arguments.indexOf("--preview-test") >= 0 && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        onTriggered: {
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            const d = needOneDrive().driveData, fa = needOneDrive().fileActions
            const it = (d.items || []).find(i => i.name === "ost-share-test.txt")
            const log = (tag, x) => console.warn("PREVIEW", tag, JSON.stringify(x))
            if (step === 0) { rail.current = "onedrive"; needOneDrive().open("myfiles") }
            else if (step === 2 && !it) return
            else if (step === 2) { log("menu", fa.menuForTest(it)); fa.actForTest(it, "Preview") }
            else if (step === 4) { log("text", needOneDrive().previewForTest()); cap("text") }
            else if (step === 5) needOneDrive().previewStepForTest(-1)
            else if (step === 6 && needOneDrive().previewForTest().loading) return
            else if (step === 6) { log("docx", needOneDrive().previewForTest()); cap("docx") }
            else if (step === 7) { needOneDrive().previewCloseForTest(); Qt.quit() }
            step++
        }
    }
    ]
}
