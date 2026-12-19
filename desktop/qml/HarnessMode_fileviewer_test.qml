// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --fileviewer-test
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

    // --fileviewer-test: in OST Test Team > OST layout test, open OST TEST
    // 121's file in Teams' viewer, its ··· menu, then Esc; then
    // ost-open-test.docx (My files) as PDF pages. Logs FILEVIEWER lines.
    Timer {
        running: Qt.application.arguments.indexOf("--fileviewer-test") >= 0 && backend.signedIn && !!chatBackend.teamsJson
        interval: 2500; repeat: true
        property int step: 0
        property int waited: 0
        property var file: null
        onTriggered: {
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            const log = (...a) => console.warn("FILEVIEWER", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            if (step === 0) {
                const team = JSON.parse(chatBackend.teamsJson).find(t => t.name === "OST Test Team")
                const ch = team ? team.channels.find(c => c.name === "OST layout test") : null
                if (!ch) return
                chatBackend.selectChat(ch.id, ch.name)
            } else if (step === 3) {
                const m = conversation.messages.filter(m => (m.files || []).some(f => f.name === "ost-share-test.txt")).pop()
                if (!m) { if (waited++ < 10) return; log("no file message"); Qt.quit(); return }
                file = m.files.find(f => f.name === "ost-share-test.txt")
                conversation.openFileRequested(file)
            } else if (step === 4) { if (fileViewer.loading && waited++ < 20) return; waited = 0; log("text", fileViewer.stateForTest()); cap("text") }
            else if (step === 5) conversation.openFileCardMenu(file, fileViewer.moreButtonForTest(), 4)
            else if (step === 6) { log("menu", conversation.fileCardMenuForTest()); cap("menu") }
            else if (step === 7) conversation.closeFileCardMenuForTest()
            else if (step === 8) fileViewer.close()
            else if (step === 9) { log("closed", fileViewer.stateForTest().open); cap("closed")
                fileViewer.show({ name: "ost-open-test.docx", file_type: "docx", object_url: "https://scnetsolutions-my.sharepoint.com/personal/ost-test1_scnetsolutions_com/Documents/ost-open-test.docx", location: "", site_url: "" }) }
            else if (step === 10) { if (fileViewer.loading && waited++ < 30) return; log("docx", fileViewer.stateForTest()) }
            else if (step === 12) { cap("docx"); }
            else if (step === 13) { fileViewer.close(); Qt.quit() }
            step++
        }
    }
    ]
}
