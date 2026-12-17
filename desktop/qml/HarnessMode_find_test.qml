// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --find-test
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

    // --find-test[=files] (with --open-chat=<id>, --find=<keywords>): Find in
    // chat: before a search, the results, the first one opened, the Date
    // and From filters, Attachment on, then Files; captures each.
    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--find-test")) && chatList.chats.length > 1
        interval: 2500
        property int step: 0
        repeat: true
        onTriggered: {
            const arg = n => (Qt.application.arguments.find(a => a.startsWith("--" + n + "=")) || "").slice(n.length + 3)
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            const filesFirst = Qt.application.arguments.indexOf("--find-test=files") >= 0
            const log = tag => console.warn("FIND", tag, JSON.stringify({ shown: findPane.shown, chips: findPane.chipKeysForTest(), rows: findPane.rows.length,
                                                                          result: findPane.result ? { total: findPane.result.total, more: findPane.result.more, loading: findPane.result.loading, error: findPane.result.error, terms: findPane.result.terms } : null,
                                                                          first: findPane.hits.length ? findPane.hits[0] : null, mark: conversation.findMark }))
            if (step === 0) {
                const want = arg("open-chat")
                if (want.indexOf("@thread.tacv2") > 0) chatBackend.selectChat(want, "General")
                else { const c = chatList.chats.find(c => c.id === want) || chatList.chats[1]; chatBackend.selectChat(c.id, c.name) }
            }
            else if (step === 1) { conversation.openFind() }
            else if (step === 2) { log("idle"); cap("find-idle") }
            else if (step === 3) { if (filesFirst) findPane.files = true; findPane.runForTest(arg("find") || "OST test") }
            else if (step === 5) { log("results"); cap("find-results") }
            else if (step === 6) { if (findPane.hits.length && !filesFirst) findPane.jumpTo(findPane.hits[0], findPane.terms) }
            else if (step === 8) { log("jump"); cap("find-jump") }
            else if (step === 9) { findPane.datePopForTest() }
            else if (step === 10) { cap("find-date") }
            else if (step === 11) { findPane.pickDateForTest("week") }
            else if (step === 13) { log("week"); cap("find-week") }
            else if (step === 14) { findPane.fromPopForTest() }
            else if (step === 15) { cap("find-from") }
            else if (step === 16) { findPane.closePopsForTest(); if (!filesFirst) findPane.toggleForTest("attachment") }
            else if (step === 18) { log("attachment"); cap("find-attachment") }
            else if (step === 19) { findPane.files = !filesFirst; findPane.run() }
            else if (step === 21) { log("files"); cap("find-files") }
            else if (step === 22) { findPane.runForTest("zzqqxxnotfound") }
            else if (step === 24) { log("none"); cap("find-none") }
            else if (step === 25) {
                // Find in post (--find-post=<post id>, in a channel).
                const root = arg("find-post")
                if (!root) { Qt.quit(); return }
                findTestWindow = conversation.openThreadWindow({ id: root })
                findTestWindow.toggleFind()
            }
            else if (step === 27) { findTestWindow.findPaneForTest().runForTest(arg("find") || "OST") }
            else if (step === 29) {
                const p = findTestWindow.findPaneForTest()
                console.warn("FIND post", JSON.stringify({ rows: p.rows.length, result: p.result ? { total: p.result.total, loading: p.result.loading, error: p.result.error } : null, first: p.hits.length ? p.hits[0] : null }))
                findTestWindow.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-find-post.png")))
            }
            else if (step === 30) { const p = findTestWindow.findPaneForTest(); if (p.hits.length) p.jumpTo(p.hits[0], p.terms) }
            else if (step === 32) { findTestWindow.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-find-post-open.png"))) }
            else if (step === 33) { findTestWindow.close(); Qt.quit() }
            step++
        }
    }
    ]
}
