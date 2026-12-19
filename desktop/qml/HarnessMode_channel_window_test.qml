// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --channel-window-test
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

    // --channel-window-test with --open-chat=<channel id> --shots=<dir>:
    // open the channel in a new window (cwin.png), move the main window to
    // another chat, post from the window (cwin-posted.png, logged), quit.
    Timer {
        running: Qt.application.arguments.indexOf("--channel-window-test") >= 0 && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        property var w: null
        onTriggered: {
            const id = (Qt.application.arguments.find(a => a.startsWith("--open-chat=")) || "").slice(12)
            const dir = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=.").slice(8) + "/"
            const shot = n => { if (w) w.contentItem.grabToImage(r => r.saveToFile(dir + n + ".png")) }
            if (step === 0) { w = window.openChannelWindow(id); if (!w) return }
            else if (step === 3) { console.warn("CWIN", w.title, w.messages.length); shot("cwin") }
            else if (step === 4) harness.selectTestGroupChat()
            else if (step === 5) { w.postsForTest().startPost(); w.composeForTest().insertText("OST TEST 73 post from OST's channel window") }
            else if (step === 6) w.composeForTest().submit()
            else if (step === 11) { const p = w.messages.filter(m => (m.text || "").indexOf("OST TEST 73") >= 0); console.warn("CWIN posted", p.length, p.length ? p[0].id + " " + (p[0].send_state || "") : "", "main", chatBackend.currentChatId); shot("cwin-posted") }
            else if (step === 12) w.close()
            else if (step === 13) Qt.quit()
            step++
        }
    },

    // --channel-window-test with --open-chat=<channel id> --shots=<dir>
    // (TASK-0374): the channel's pop-out window's header (cw-hdr.png), its
    // meeting menu (cw-meet.png), people popover (cw-people.png) and View
    // meetings (cw-meetings.png); logged as CWIN; then quit.
    Timer {
        running: Qt.application.arguments.indexOf("--channel-window-test") >= 0 && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        property var w: null
        onTriggered: {
            const id = (Qt.application.arguments.find(a => a.startsWith("--open-chat=")) || "").slice(12)
            const dir = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=.").slice(8) + "/"
            if (!w) { w = window.openChannelWindow(id); return }
            const log = (tag, what) => console.warn("CWIN", tag, JSON.stringify(w.headerForTest(what || "")))
            if (step === 1) { log("header"); w.grabForTest(dir + "cw-hdr.png") }
            else if (step === 2) log("meet", "meet")
            else if (step === 3) w.grabForTest(dir + "cw-meet.png")
            else if (step === 4) { log("close", "close"); log("people", "people") }
            else if (step === 5) { log("people loaded"); w.grabForTest(dir + "cw-people.png") }
            else if (step === 6) { log("close", "close"); log("view", "view") }
            else if (step === 8) { log("meetings"); w.grabForTest(dir + "cw-meetings.png") }
            else if (step === 9) { w.close(); Qt.quit() }
            step++
        }
    }
    ]
}
