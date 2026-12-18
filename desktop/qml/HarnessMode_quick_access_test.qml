// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --quick-access-test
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

    // --quick-access-test: Teams' Quick access in the OneDrive pane and the
    // Copy to picker (pinned, then recent libraries), opening one; with
    // --quick-access-live, OST Test Team is pinned and unpinned again.
    Timer {
        running: Qt.application.arguments.indexOf("--quick-access-test") >= 0 && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        onTriggered: {
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            const log = (tag, x) => console.warn("QUICK", tag, JSON.stringify(x))
            const live = Qt.application.arguments.indexOf("--quick-access-live") >= 0
            const fa = needOneDrive().fileActions, d = needOneDrive().driveData
            if (step === 0) { rail.current = "onedrive"; needOneDrive().open("myfiles") }
            else if (step === 1 && !fa.quickForTest().length) return
            else if (step === 1) { log("pane", fa.quickForTest()); cap("pane") }
            else if (step === 2) log("open", needOneDrive().openQuickForTest("OST Test Team"))
            else if (step === 3 && !(d.items || []).length) return
            else if (step === 3) { log("in library", { trail: needOneDrive().trail.map(t => t.name), items: (d.items || []).length }); cap("library") }
            else if (step === 4) needOneDrive().open("myfiles")
            else if (step === 5) { const it = (d.items || []).find(i => i.name === "ost-share-test.txt"); if (!it) return; fa.actForTest(it, "Copy to") }
            else if (step === 6) cap("picker")
            else if (step === 7 && !live) { fa.closeAllForTest(); Qt.quit() }
            else if (step === 7) log("pin", fa.pinForTest("OST Test Team", true))
            else if (step === 9 && fa.quickForTest().indexOf("OST Test Team (pinned)") < 0) return
            else if (step === 9) { log("pinned", fa.quickForTest()); cap("pinned") }
            else if (step === 10) log("unpin", fa.pinForTest("OST Test Team", false))
            else if (step === 12 && fa.quickForTest().indexOf("OST Test Team (pinned)") >= 0) return
            else if (step === 12) { log("unpinned", fa.quickForTest()); cap("unpinned"); fa.closeAllForTest() }
            else if (step === 13) Qt.quit()
            step++
        }
    }
    ]
}
