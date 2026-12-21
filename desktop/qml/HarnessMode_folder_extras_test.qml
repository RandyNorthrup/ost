// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --folder-extras-test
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

    // --folder-extras-test: a folder's menu (Request files, Folder color ▸)
    // on Attachments; --folder-extras-live also colours it Light blue then
    // back to Yellow, and makes a file request "OST test 114" (then removes
    // its link).
    Timer {
        running: Qt.application.arguments.indexOf("--folder-extras-test") >= 0 && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        property string share: ""
        onTriggered: {
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            const live = Qt.application.arguments.indexOf("--folder-extras-live") >= 0
            const d = needOneDrive().driveData, fa = needOneDrive().fileActions
            const find = n => (d.items || []).find(i => i.name === n)
            const log = (tag, x) => console.warn("FOLDERX", tag, JSON.stringify(x))
            const it = find("Attachments")
            if (step === 0) { rail.current = "onedrive"; needOneDrive().open("myfiles") }
            else if (step === 2 && !it) return
            else if (step === 2) { log("menu", fa.menuForTest(it)); log("color now", it.folder_color); fa.popupForTest(it) }
            else if (step === 3) cap("menu")
            else if (step === 4) { fa.closeAllForTest(); if (!live) Qt.quit() }
            else if (step === 5) fa.colorForTest(it, "13")
            else if (step === 8) { log("colored", it.folder_color); cap("blue"); needOneDrive().setViewForTest("tiles") }
            else if (step === 9) cap("blue-tiles")
            else if (step === 10) { needOneDrive().setViewForTest("list"); fa.colorForTest(it, "0") }
            else if (step === 13) { log("back to yellow", it.folder_color || "(none)"); fa.fileRequestForTest(it, "OST test 114") }
            else if (step === 16) { const st = fa.fileRequestStateForTest(); log("request", st); share = st.share_id; cap("request") }
            else if (step === 17) { fa.closeAllForTest(); if (share) filesBackend.shareAction("unlink", JSON.stringify(fa.ref(it)), JSON.stringify({ kind: 6, share_id: share })) }
            // Add shortcut ▸ Shortcuts and ▸ My files for ost-share-test.txt
            // (the shortcuts are removed by the runner afterwards).
            else if (step === 18) { log("file menu", fa.menuForTest(find("ost-share-test.txt"))); fa.shortcutForTest(find("ost-share-test.txt"), "shortcuts") }
            else if (step === 20) { log("shortcut", fa.stateForTest().toast); fa.shortcutForTest(find("ost-share-test.txt"), "myfiles") }
            else if (step === 22) { log("shortcut my files", fa.stateForTest().toast); cap("shortcut") }
            else if (step === 23) Qt.quit()
            step++
        }
    }
    ]
}
