// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --sharefile-test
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

    // --sharefile-test[=<file name>]: Teams' "Share this file" for a search
    // result (default ost-share-test.txt): the dialog, suggestions for
    // "OST T", OST Test 2 picked (the access bar), Link settings; with
    // --sharefile-send it shares it to OST Test 2 with a chat link ("OST
    // test 109"). Captures "-sharefile-<step>.png".
    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--sharefile-test")) && chatList.chats.length > 1
        interval: 2500
        property int step: 0
        repeat: true
        onTriggered: {
            const want = (Qt.application.arguments.find(a => a.startsWith("--sharefile-test=")) || "").slice(17) || "ost-share-test.txt"
            const send = Qt.application.arguments.indexOf("--sharefile-send") >= 0
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-sharefile-" + tag + ".png")))
            const sf = needSearch().shareFileForTest()
            const log = tag => console.warn("SHAREFILE", tag, JSON.stringify(sf.stateForTest()))
            if (step === 0) window.openSearch(want.replace(/\.[^.]*$/, ""))
            else if (step === 2) needSearch().setTab("files")
            else if (step === 4) {
                const h = (needSearch().page && needSearch().page.files ? needSearch().page.files.hits : []).find(h => h.file_name === want)
                console.warn("SHAREFILE hit", !!h)
                if (h) sf.openFor({ site: h.file_site, list: h.file_list, item: h.id }, h.file_name, h.file_type, h.file_url || h.url)
            }
            else if (step === 6) { log("open"); cap("open") }
            else if (step === 7) sf.typeForTest("OST T")
            else if (step === 9) { log("suggest"); cap("suggest") }
            else if (step === 10) sf.pickForTest("OST Test 2")
            else if (step === 12) { log("picked"); cap("picked") }
            else if (step === 13 && !send) { sf.noteForTest("Formatted note"); sf.formatForTest("bold") }
            else if (step === 14 && !send) { log("format"); cap("format") }
            else if (step === 15 && !send) Qt.quit()
            else if (step === 13) { sf.linkForTest(4, true); sf.noteForTest("OST test 110: shared from OST, formatted"); sf.formatForTest("bold"); console.warn("SHAREFILE note", sf.noteHtmlForTest()) }
            else if (step === 14) { log("ready"); cap("ready"); sf.share() }
            else if (step === 18) { log("shared"); cap("shared") }
            else if (step === 19) Qt.quit()
            step++
        }
    }
    ]
}
