// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --comments-test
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

    // --comments-test: on ost-share-test.txt's Details pane, a test comment
    // is posted, edited ("• Edited") and replied to (the reply under it),
    // the edit box shown, then the comment deleted (with the one made in
    // Teams while researching, "OST comment test 1 edited").
    Timer {
        running: Qt.application.arguments.indexOf("--comments-test") >= 0 && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        onTriggered: {
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            const d = needOneDrive().driveData, fa = needOneDrive().fileActions
            const it = (d.items || []).find(i => i.name === "ost-share-test.txt")
            const log = (tag, x) => console.warn("COMMENTS", tag, JSON.stringify(x))
            const cs = () => needOneDrive().detailsCommentsForTest()
            const has = t => cs().some(c => c.indexOf(t) >= 0)
            if (step === 0) { rail.current = "onedrive"; needOneDrive().open("myfiles") }
            else if (step === 2 && !it) return
            else if (step === 2) { needOneDrive().selectForTest([it.name]); fa.actForTest(it, "Details") }
            else if (step === 3 && needOneDrive().detailsForTest().loading) return
            else if (step === 3) { log("before", cs()); needOneDrive().detailsCommentForTest("OST comment test 2") }
            else if (step === 4 && !has("OST comment test 2")) return
            else if (step === 4) log("edit", needOneDrive().detailsEditCommentForTest("OST comment test 2", "OST comment test 2 edited"))
            else if (step === 5 && !has("OST comment test 2 edited")) return
            else if (step === 5) log("reply", needOneDrive().detailsReplyForTest("OST comment test 2 edited", "OST reply test 2"))
            else if (step === 6 && !has("OST reply test 2")) return
            else if (step === 6) { log("after", cs()); needOneDrive().detailsScrollForTest(330) }
            else if (step === 7) cap("comments")
            else if (step === 8) log("start edit", needOneDrive().detailsStartEditForTest("OST comment test 2 edited"))
            else if (step === 9) cap("editing")
            else if (step === 10) { log("delete 2", needOneDrive().detailsDeleteCommentForTest("OST comment test 2 edited")); }
            else if (step === 11) log("delete 1", needOneDrive().detailsDeleteCommentForTest("OST comment test 1 edited"))
            else if (step === 12 && (has("OST comment test 2") || has("OST comment test 1"))) return
            else if (step === 12) { log("cleaned", cs()); Qt.quit() }
            step++
        }
    }
    ]
}
