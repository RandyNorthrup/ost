// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --file-actions-test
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

    // --file-actions-test: Teams' file menu on ost-share-test.txt in My
    // files (its Open submenu, Rename, Delete?, Move to into Attachments)
    // without changing anything; --file-actions-live also duplicates it
    // (and deletes the copy), renames it and back, copies it to
    // Attachments (and deletes the copy), moves it there and back;
    // --file-actions-link makes its Copy link (and deletes that link).
    Timer {
        running: Qt.application.arguments.indexOf("--file-actions-test") >= 0 && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        property var it: null
        onTriggered: {
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            const live = Qt.application.arguments.indexOf("--file-actions-live") >= 0
            const linkTest = Qt.application.arguments.indexOf("--file-actions-link") >= 0
            const fa = needOneDrive().fileActions
            const d = needOneDrive().driveData
            const find = n => (d.items || []).find(i => i.name === n)
            const log = (tag, x) => console.warn("FILEACT", tag, JSON.stringify(x === undefined ? fa.stateForTest() : x))
            if (step === 0) { rail.current = "onedrive"; needOneDrive().open("myfiles") }
            else if (step === 2 && !(d.items || []).length) return
            else if (step === 2) {
                it = find("ost-share-test.txt")
                log("items", (d.items || []).map(i => i.name))
                if (!it) { Qt.quit(); return }
                log("menu", fa.menuForTest(it)); log("folder menu", fa.menuForTest(find("Attachments") || {}))
                fa.popupForTest(it)
            }
            else if (step === 3) cap("menu")
            else if (step === 4) fa.submenuForTest()
            else if (step === 5) cap("submenu")
            else if (step === 6) { fa.closeAllForTest(); fa.actForTest(it, "Rename") }
            else if (step === 7) { log("rename"); cap("rename") }
            else if (step === 8) { fa.closeAllForTest(); fa.actForTest(it, "Delete") }
            else if (step === 9) { log("delete"); cap("delete") }
            else if (step === 10) { fa.closeAllForTest(); fa.actForTest(it, "Move to") }
            else if (step === 11) { log("move"); cap("move") }
            else if (step === 12) log("into", fa.pickerIntoForTest("Attachments"))
            else if (step === 13) { log("move into"); cap("move-into") }
            else if (step === 14) { fa.closeAllForTest(); if (linkTest) fa.actForTest(it, "Copy link") }
            else if (step === 16 && linkTest) { log("link", fa.linkForTest()); cap("link") }
            else if (step === 17 && linkTest) fa.copyForTest()
            else if (step === 18 && linkTest) cap("link-copied")
            else if (step === 19 && linkTest) {
                const l = fa.linkForTest(); fa.closeAllForTest()
                if (l.share_id) filesBackend.shareAction("unlink", JSON.stringify(l.ref), JSON.stringify({ kind: l.kind, share_id: l.share_id }))
            }
            else if (step === 20 && !live) Qt.quit()
            else if (step === 21) fa.actForTest(it, "Duplicate")
            else if (step === 22) { log("duplicating"); cap("duplicating") }
            else if (step === 26) { log("duplicated"); log("copy there", !!find("ost-share-test Copy.txt")); cap("duplicated") }
            else if (step === 27) needOneDrive().deleteForTest("ost-share-test Copy.txt")
            else if (step === 29) { fa.actForTest(it, "Rename"); fa.renameForTest("ost-share-test-ost") }
            else if (step === 31) { log("renamed"); log("renamed there", !!find("ost-share-test-ost.txt")); cap("renamed") }
            else if (step === 32) { const r = find("ost-share-test-ost.txt"); if (r) { fa.actForTest(r, "Rename"); fa.renameForTest("ost-share-test") } }
            else if (step === 34) { it = find("ost-share-test.txt"); log("renamed back", !!it); if (it) fa.actForTest(it, "Copy to") }
            else if (step === 36) log("copy into", fa.pickerIntoForTest("Attachments"))
            else if (step === 38) cap("copy-picker")
            else if (step === 39) fa.pickerDoneForTest()
            else if (step === 44) { log("copied"); const a = find("Attachments"); if (a) needOneDrive().openFolder(a.name, a.drive_id, a.id) }
            else if (step === 45) { log("in Attachments", (d.items || []).map(i => i.name)); needOneDrive().deleteForTest("ost-share-test.txt") }
            else if (step === 47) { log("copy deleted", !find("ost-share-test.txt")); needOneDrive().open("myfiles") }
            else if (step === 48) { it = find("ost-share-test.txt"); if (it) fa.actForTest(it, "Move to") }
            else if (step === 50) log("move into", fa.pickerIntoForTest("Attachments"))
            else if (step === 52) fa.pickerDoneForTest()
            else if (step === 57) { log("moved"); log("gone from My files", !find("ost-share-test.txt")); const a = find("Attachments"); if (a) needOneDrive().openFolder(a.name, a.drive_id, a.id) }
            else if (step === 58) { it = find("ost-share-test.txt"); log("in Attachments", !!it); if (it) fa.actForTest(it, "Move to") }
            else if (step === 60) { log("picker at My files"); cap("move-back") }
            else if (step === 61) fa.pickerDoneForTest()
            else if (step === 66) { log("moved back"); needOneDrive().open("myfiles") }
            else if (step === 67) { log("back in My files", !!find("ost-share-test.txt")); Qt.quit() }
            step++
        }
    }
    ]
}
