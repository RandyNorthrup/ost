// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --preview-bar-test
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

    // --preview-bar-test (TASK-0190): Preview of ost-share-test.txt at
    // --size: the bar (which left items show, the title, the right group),
    // ··· and Share ▾, Show comments (the pane, a comment typed when
    // --preview-comment=<text> and then deleted), Embed. PREVIEWBAR lines;
    // pictures preview-bar-*.png.
    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--preview-bar-test")) && backend.signedIn
        interval: 1500; repeat: true
        property int step: 0
        property int wait: 0
        onTriggered: {
            const shots = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=/tmp").slice(8)
            const tag = (Qt.application.arguments.find(a => a.startsWith("--size=")) || "--size=").slice(7)
            const cap = t => window.contentItem.grabToImage(r => r.saveToFile(shots + "/preview-bar-" + tag + "-" + t + ".png"))
            const comment = (Qt.application.arguments.find(a => a.startsWith("--preview-comment=")) || "").slice(18)
            const d = needOneDrive().driveData, fa = needOneDrive().fileActions
            const it = (d.items || []).find(i => i.name === "ost-share-test.txt")
            const pv = needOneDrive().previewHookForTest()
            const log = (t, x) => console.warn("PREVIEWBAR", t, JSON.stringify(x))
            if (step === 0) { rail.current = "onedrive"; needOneDrive().open("myfiles") }
            else if (step === 2 && !it) return
            else if (step === 2) fa.actForTest(it, "Preview")
            else if (step === 4) { log("bar", needOneDrive().previewBarForTest()); cap("bar") }
            else if (step === 5) pv.moreForTest()
            else if (step === 6) cap("more")
            else if (step === 7) { pv.closeMenusForTest(); pv.shareForTest(); step = 50 }
            else if (step === 51) cap("share")
            else if (step === 52) { pv.closeMenusForTest(); log("comments", pv.commentsForTest(true)); step = 7 }
            else if (step === 8) { if (pv.commentsForTest().loading && ++wait < 20) return; wait = 0; log("comments loaded", pv.commentsForTest()); cap("comments") }
            else if (step === 9) { if (comment) pv.commentSendForTest(comment); else step = 12 }
            else if (step === 10) { if (pv.commentsForTest().texts.indexOf(comment) < 0 && ++wait < 20) return; wait = 0; log("commented", pv.commentsForTest()); cap("commented") }
            else if (step === 11) { const id = pv.commentIdForTest(comment); log("deleting comment", id); if (id) filesBackend.driveAction("cleanup:delete_comment", JSON.stringify(it), JSON.stringify({ id: id })) }
            else if (step === 12) { if (comment) pv.commentsForTest(true) }
            else if (step === 13) { pv.commentsForTest(false); log("embed", pv.embedForTest()) }
            else if (step === 14) cap("embed")
            else if (step === 15) pv.closeMenusForTest()
            else if (step === 16) { needOneDrive().previewCloseForTest(); Qt.quit() }
            step++
        }
    }
    ]
}
