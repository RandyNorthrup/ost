// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --share-test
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

    // --share-test[=<file name>]: OneDrive's share dialog for a search
    // result (default ost-attachment-test.txt): the form, suggestions for
    // "OST Te", Link settings, Manage Access (People, Links) and an Access
    // summary; captures each ("-share-<view>.png"). Nothing is changed.
    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--share-test")) && chatList.chats.length > 1
        interval: 2500
        property int step: 0
        repeat: true
        onTriggered: {
            const want = (Qt.application.arguments.find(a => a.startsWith("--share-test=")) || "").slice(13) || "ost-attachment-test.txt"
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-share-" + tag + ".png")))
            const log = tag => console.warn("SHARE", tag, JSON.stringify(oneDriveShare.stateForTest()).slice(0, 1500))
            if (step === 0) window.openSearch(want.replace(/\.[^.]*$/, ""))
            else if (step === 2) needSearch().setTab("files")
            else if (step === 4) {
                const h = (needSearch().page && needSearch().page.files ? needSearch().page.files.hits : []).find(h => h.file_name === want)
                console.warn("SHARE hit", JSON.stringify(h ? { site: h.file_site, list: h.file_list, id: h.id } : null))
                if (h) oneDriveShare.openFor({ site: h.file_site, list: h.file_list, item: h.id }, h.file_name, h.file_type)
            }
            else if (step === 6) { log("main"); cap("main") }
            else if (step === 7) oneDriveShare.typeForTest("OST Te")
            else if (step === 9) { log("suggest"); cap("suggest") }
            else if (step === 10) { oneDriveShare.typeForTest(""); oneDriveShare.openSettings() }
            else if (step === 11) { log("settings"); cap("settings") }
            else if (step === 12) oneDriveShare.showForTest("manage", "people")
            else if (step === 13) cap("people")
            else if (step === 14) oneDriveShare.showForTest("manage", "links")
            else if (step === 15) cap("links")
            else if (step === 16) oneDriveShare.showForTest("access")
            else if (step === 17) cap("access")
            // --share-send: Send it to OST Test 2 ("OST test 107"), then
            // Stop sharing; captures each step.
            else if (step === 18 && Qt.application.arguments.indexOf("--share-send") >= 0) { oneDriveShare.showForTest("main"); oneDriveShare.typeForTest("OST Test 2") }
            else if (step === 20 && Qt.application.arguments.indexOf("--share-send") >= 0) { oneDriveShare.pickForTest("OST Test 2"); oneDriveShare.messageForTest("OST test 107: shared from OST") }
            else if (step === 21 && Qt.application.arguments.indexOf("--share-send") >= 0) { cap("picked"); oneDriveShare.send() }
            else if (step === 24 && Qt.application.arguments.indexOf("--share-send") >= 0) { log("sent"); cap("invited"); oneDriveShare.showForTest("manage", "people") }
            else if (step === 25 && Qt.application.arguments.indexOf("--share-send") >= 0) { log("shared"); cap("shared") }
            else if (step === 26 && Qt.application.arguments.indexOf("--share-send") >= 0) filesBackend.shareAction("stop", JSON.stringify(oneDriveShare.item), "{}")
            else if (step === 29 && Qt.application.arguments.indexOf("--share-send") >= 0) { log("stopped"); cap("stopped") }
            else if (step === 18 || step === 30) { oneDriveShare.close(); Qt.quit() }
            step++
        }
    }
    ]
}
