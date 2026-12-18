// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --onedrive-rows-test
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

    // --onedrive-rows-test: Teams' OneDrive rows in My files (Modified
    // wording, Sharing, the New mark, Activity), a hovered row, the
    // selection bar for one file, one folder and two files, its ··· menu and
    // Delete? for two; --onedrive-rows-live also duplicates ost-share-test.txt
    // and ost-open-test.docx together (deleting the copies), and moves both
    // into Attachments and back.
    Timer {
        running: Qt.application.arguments.indexOf("--onedrive-rows-test") >= 0 && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        onTriggered: {
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            const live = Qt.application.arguments.indexOf("--onedrive-rows-live") >= 0
            const d = needOneDrive().driveData, fa = needOneDrive().fileActions
            const find = n => (d.items || []).find(i => i.name === n)
            const log = (tag, x) => console.warn("ROWS", tag, JSON.stringify(x))
            const two = ["ost-share-test.txt", "ost-open-test.docx"]
            if (step === 0) { rail.current = "onedrive"; needOneDrive().open("myfiles") }
            else if (step === 2 && !find(two[0])) return // still loading
            else if (step === 2) { log("rows", needOneDrive().rowsForTest()); needOneDrive().hoverForTest = (d.items || []).findIndex(i => i.name === two[0]) }
            else if (step === 3) cap("rows")
            else if (step === 4) { needOneDrive().hoverForTest = -1; log("one", needOneDrive().selectForTest([two[0]])); log("bar", needOneDrive().barForTest()) }
            else if (step === 5) cap("one")
            else if (step === 6) needOneDrive().barRunForTest("")
            else if (step === 7) cap("one-more")
            else if (step === 8) { needOneDrive().barCloseForTest(); needOneDrive().barRunForTest("Open") }
            else if (step === 9) cap("one-open")
            else if (step === 10) { needOneDrive().barCloseForTest(); needOneDrive().selectForTest(["Attachments"]); log("folder bar", needOneDrive().barForTest()) }
            else if (step === 11) cap("folder")
            else if (step === 12) { log("two", needOneDrive().selectForTest(two)); log("two bar", needOneDrive().barForTest()) }
            else if (step === 13) cap("two")
            else if (step === 14) needOneDrive().barRunForTest("")
            else if (step === 15) cap("two-more")
            else if (step === 16) { needOneDrive().barCloseForTest(); needOneDrive().barRunForTest("Delete") }
            else if (step === 17) { log("delete", fa.stateForTest()); cap("two-delete") }
            else if (step === 18) { fa.closeAllForTest(); if (!live) Qt.quit() }
            else if (step === 19) { needOneDrive().selectForTest(two); fa.actMany(needOneDrive().selection, "Duplicate") }
            else if (step === 20) { log("duplicating", fa.stateForTest()); cap("duplicating") }
            else if (step === 25) { log("duplicated", fa.stateForTest()); log("copies", ["ost-share-test Copy.txt", "ost-open-test Copy.docx"].map(n => !!find(n))); cap("duplicated") }
            else if (step === 26) { needOneDrive().selectForTest(["ost-share-test Copy.txt", "ost-open-test Copy.docx"]); fa.actMany(needOneDrive().selection, "Delete") }
            else if (step === 27) { log("delete copies", fa.stateForTest()); cap("delete-copies") }
            else if (step === 28) fa.closeAllForTest() // the dialog's own Delete is the user's; delete directly:
            else if (step === 29) { ["ost-share-test Copy.txt", "ost-open-test Copy.docx"].forEach(n => needOneDrive().deleteForTest(n)) }
            else if (step === 32) { log("copies gone", ["ost-share-test Copy.txt", "ost-open-test Copy.docx"].map(n => !find(n))); needOneDrive().selectForTest(two); fa.actMany(needOneDrive().selection, "Move to") }
            else if (step === 34) log("into", fa.pickerIntoForTest("Attachments"))
            else if (step === 36) fa.pickerDoneForTest()
            else if (step === 37) { log("moving", fa.stateForTest()); cap("moving") }
            else if (step === 42) { log("moved", fa.stateForTest()); log("gone", two.map(n => !find(n))); const a = find("Attachments"); if (a) needOneDrive().openFolder(a.name, a.drive_id, a.id) }
            else if (step === 43) { log("in Attachments", needOneDrive().rowsForTest()); log("pick", needOneDrive().selectForTest(two)); fa.actMany(needOneDrive().selection, "Move to") }
            else if (step === 45) fa.pickerDoneForTest()
            else if (step === 50) { log("moved back", fa.stateForTest()); needOneDrive().open("myfiles") }
            else if (step === 53) { log("back", two.map(n => !!find(n))); log("rows after", needOneDrive().rowsForTest()); Qt.quit() }
            step++
        }
    }
    ]
}
