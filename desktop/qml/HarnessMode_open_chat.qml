// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --call-out --call-person --open-chat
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

    Timer {
        running: harness.callOut && harness.callPersonOid === "" && backend.signedIn && !callBackend.callState
        interval: 4000
        onTriggered: {
            const chats = chatBackend.chatsJson ? JSON.parse(chatBackend.chatsJson) : []
            // --open-chat=<id or name> picks whom to call (even when another
            // chat opened at start); else the first chat. A 1:1 chat's id not
            // listed (no recent messages) opens all the same; a name not
            // listed yet is waited for.
            const want = (Qt.application.arguments.find(a => a.startsWith("--open-chat=")) || "").slice(12)
            const wanted = want ? (chats.find(c => c.id === want || c.name === want) || (want.startsWith("19:") ? { id: want, name: "" } : null)) : null
            if (want && !wanted) { restart(); return }
            if (chats.length > 0 && (wanted ? chatBackend.currentChatId !== wanted.id : !chatBackend.currentChatId)) {
                const c = wanted || chats[0]
                chatBackend.selectChat(c.id, c.name); restart(); return
            }
            if (harness.outStarted) return
            harness.outStarted = true
            callBackend.startCall()
            needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-calling.png")))
            if (harness.cancelRing) cancelRingTimer.start()
        }
    },

    // --open-chat=<name>: open that chat, capture it after 10 s (and 20 s),
    // then quit.
    Timer {
        readonly property string name: (Qt.application.arguments.find(a => a.startsWith("--open-chat=")) || "").slice(12)
        running: name.length > 0 && backend.signedIn && chatList.chats.some(c => c.name.indexOf(name) === 0)
        interval: 2000; repeat: true
        property int step: 0
        onTriggered: {
            if (step === 0) { const c = chatList.chats.find(c => c.name.indexOf(name) === 0); chatBackend.selectChat(c.id, c.name) }
            else if (step === 5 || step === 10) {
                console.warn("OPENCHAT live roster", callBackend.chatLiveRosterJson)
                window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-chat" + step + ".png")))
            } else if (step === 7) {
                // Switch away: the watched call is left.
                const other = chatList.chats.find(c => c.name.indexOf(name) !== 0)
                console.warn("OPENCHAT switching to", other ? other.name : "none")
                if (other) chatBackend.selectChat(other.id, other.name)
            } else if (step === 11) Qt.quit()
            step++
        }
    }
    ]
}
