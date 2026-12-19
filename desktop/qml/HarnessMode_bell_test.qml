// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --bell-test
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

    // --bell-test: the Details pane's bell on ost-share-test.txt switched
    // off, then back on; after each the pane reloads and logs what
    // SharePoint says (it ends on, as it began).
    Timer {
        running: Qt.application.arguments.indexOf("--bell-test") >= 0 && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        onTriggered: {
            const d = needOneDrive().driveData, fa = needOneDrive().fileActions
            const it = (d.items || []).find(i => i.name === "ost-share-test.txt")
            const log = (tag, x) => console.warn("BELL", tag, JSON.stringify(x))
            const st = () => { var s = needOneDrive().detailsForTest(); return { loading: s.loading, notify: s.notify, error: s.notifyError } }
            if (step === 0) { rail.current = "onedrive"; needOneDrive().open("myfiles") }
            else if (step === 2 && !it) return
            else if (step === 2) { needOneDrive().selectForTest([it.name]); fa.actForTest(it, "Details") }
            else if ((step === 3 || step === 7 || step === 11) && st().loading) return
            else if (step === 3) log("before", st())
            else if (step === 4 || step === 8) needOneDrive().detailsBellForTest()
            else if (step === 6 || step === 10) { log(step === 6 ? "set off" : "set on", st()); needOneDrive().detailsReloadForTest() }
            else if (step === 7) log("reloaded off", st())
            else if (step === 11) { log("reloaded on", st()); Qt.quit() }
            step++
        }
    }
    ]
}
