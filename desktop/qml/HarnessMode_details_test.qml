// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --details-test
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

    // --details-test: the Details pane for ost-share-test.txt in My files
    // (from its menu), its activity and More details, the narrow list;
    // --details-live also switches its bell off and back on.
    Timer {
        running: Qt.application.arguments.indexOf("--details-test") >= 0 && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        onTriggered: {
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            const live = Qt.application.arguments.indexOf("--details-live") >= 0
            const d = needOneDrive().driveData, fa = needOneDrive().fileActions
            const it = (d.items || []).find(i => i.name === "ost-share-test.txt")
            const log = (tag, x) => console.warn("DETAILS", tag, JSON.stringify(x))
            if (step === 0) { rail.current = "onedrive"; needOneDrive().open("myfiles") }
            else if (step === 2 && !it) return
            else if (step === 2) { log("menu", fa.menuForTest(it)); needOneDrive().selectForTest([it.name]); fa.actForTest(it, "Details") }
            else if (step === 4 && needOneDrive().detailsForTest().loading) return
            else if (step === 4) { log("pane", needOneDrive().detailsForTest()); cap("pane") }
            else if (step === 5) needOneDrive().detailsScrollForTest(100000)
            else if (step === 6) { cap("pane-bottom"); needOneDrive().detailsScrollForTest(0) }
            else if (step === 7 && !live) Qt.quit()
            // A test comment, shown as its card, then deleted (with the one
            // posted while researching, "OST test 111").
            else if (step === 7) needOneDrive().detailsCommentForTest("OST test 112")
            else if (step === 10) needOneDrive().detailsReloadForTest()
            else if (step === 13) { log("with comments", needOneDrive().detailsForTest().groups.slice(0, 3)); cap("comment") }
            else if (step === 14) log("delete 112", needOneDrive().detailsDeleteCommentForTest("OST test 112"))
            else if (step === 15) log("delete 111", needOneDrive().detailsDeleteCommentForTest("OST test 111"))
            else if (step === 17) needOneDrive().detailsReloadForTest()
            else if (step === 20) { log("after delete", needOneDrive().detailsForTest().groups.slice(0, 3)); Qt.quit() }
            step++
        }
    }
    ]
}
