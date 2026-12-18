// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --thread-window-test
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

    // --thread-window-test=<post id> with --open-chat=<channel id>
    // --shots=<dir>: open that post's conversation in a new window
    // (thread.png), its More channel options (thread-menu.png); move the
    // main window to another chat, then reply from the window, react to the
    // reply and edit it (each logged; thread-*.png), and quit.
    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--thread-window-test=")) && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        property var w: null
        property string replyId: ""
        onTriggered: {
            const id = (Qt.application.arguments.find(a => a.startsWith("--open-chat=")) || "").slice(12)
            const rootId = (Qt.application.arguments.find(a => a.startsWith("--thread-window-test=")) || "").slice(21)
            const dir = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=.").slice(8) + "/"
            const shot = n => { if (w) w.contentItem.grabToImage(r => r.saveToFile(dir + n + ".png")) }
            if (step === 0) {
                if (chatBackend.currentChatId !== id) {
                    const ch = (chatBackend.teamsJson ? JSON.parse(chatBackend.teamsJson) : []).reduce((a, t) => a.concat(t.channels), []).find(c => c.id === id)
                    if (ch) chatBackend.selectChat(ch.id, ch.name)
                    return
                }
                if (!conversation.teamName) return
                w = conversation.openThreadWindow({ id: rootId, root_id: rootId })
            }
            const t = w ? w.thread : []
            if (step === 3) { console.warn("THREADWIN", w.title, w.width, w.height, t.length, JSON.stringify(t.map(m => m.text))); shot("thread") }
            else if (step === 4) w.moreMenuForTest()
            else if (step === 5) shot("thread-menu")
            else if (step === 6) { w.contentItem.forceActiveFocus(); harness.selectTestGroupChat() }
            else if (step === 8) { console.warn("THREADWIN main now", chatBackend.currentChatId); w.composeForTest().insertText("OST TEST 71 reply from OST's thread window") }
            else if (step === 9) w.send()
            else if (step === 14) {
                const r = t.filter(m => m.mine && (m.text || "").indexOf("OST TEST 71") >= 0).pop()
                console.warn("THREADWIN replied", t.length, r ? r.id + " " + (r.send_state || "") : "none")
                replyId = r ? r.id : ""
                shot("thread-sent")
            }
            else if (step === 15 && replyId) w.hostForTest().react(replyId, "yes", true)
            else if (step === 19) { const r = t.find(m => m.id === replyId); console.warn("THREADWIN reacted", r ? JSON.stringify((r.reactions || []).map(x => x.key + ":" + x.count)) : "none"); shot("thread-reacted") }
            else if (step === 20 && replyId) chatBackend.editMessageRich(replyId, "<p>OST TEST 71 reply from OST's thread window (edited)</p>", "", "[]")
            else if (step === 24) { const r = t.find(m => m.id === replyId); console.warn("THREADWIN edited", r ? r.text + " edited=" + r.edited : "none", "main", chatBackend.currentChatId); shot("thread-edited") }
            else if (step === 25 && replyId) { const r = t.find(m => m.id === replyId); w.hostForTest().openMessageMenu(r, w.contentItem, false, 100, 100, "reply") }
            else if (step === 26) shot("thread-reply-menu")
            else if (step === 27) { w.hostForTest().messageMenuNow().close(); w.close() }
            else if (step === 28) Qt.quit()
            step++
        }
    }
    ]
}
