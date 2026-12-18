// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --version-history-test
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

    // --version-history-test: Version history of ost-share-test.txt in My
    // files (the menu entry, the dialog); --version-history-live also
    // restores its oldest version (a new version) and deletes that oldest
    // one (to the recycle bin), as Teams' Restore and Delete Version do.
    Timer {
        running: Qt.application.arguments.indexOf("--version-history-test") >= 0 && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        property string oldest: ""
        onTriggered: {
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            const live = Qt.application.arguments.indexOf("--version-history-live") >= 0
            const d = needOneDrive().driveData, fa = needOneDrive().fileActions
            const it = (d.items || []).find(i => i.name === "ost-share-test.txt")
            const log = (tag, x) => console.warn("VERSIONS", tag, JSON.stringify(x))
            if (step === 0) { rail.current = "onedrive"; needOneDrive().open("myfiles") }
            else if (step === 2 && !it) return
            else if (step === 2) { log("menu", fa.menuForTest(it)); needOneDrive().selectForTest([it.name]); log("bar", needOneDrive().barForTest()); fa.actForTest(it, "Version history") }
            else if (step === 4) { const v = fa.versionsForTest(); log("list", v); oldest = v.list.length ? v.list[v.list.length - 1].split(" | ")[0] : ""; cap("versions") }
            else if (step === 5 && !live) Qt.quit()
            else if (step === 5) log("restore " + oldest, fa.versionRunForTest(oldest, "Restore"))
            else if (step === 8) { log("after restore", fa.versionsForTest()); cap("restored") }
            else if (step === 9) log("delete " + oldest, fa.versionRunForTest(oldest, "Delete Version"))
            else if (step === 14) { log("after delete", fa.versionsForTest()); cap("deleted"); Qt.quit() }
            step++
        }
    }
    ]
}
