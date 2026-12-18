// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --channel-meet-test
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

    // --channel-meet-test with --open-chat=<channel id> --shots=<dir>:
    // press the channel's Meet now (prejoin.png), join with Don't use
    // audio, stay 20 s (meet.png), hang up and quit once the call has
    // ended (each state logged).
    Timer {
        running: Qt.application.arguments.indexOf("--channel-meet-test") >= 0 && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        onTriggered: {
            const id = (Qt.application.arguments.find(a => a.startsWith("--open-chat=")) || "").slice(12)
            const dir = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=.").slice(8) + "/"
            if (chatBackend.currentChatId !== id) {
                const ch = (chatBackend.teamsJson ? JSON.parse(chatBackend.teamsJson) : []).reduce((a, t) => a.concat(t.channels), []).find(c => c.id === id)
                if (ch) chatBackend.selectChat(ch.id, ch.name)
                return
            }
            if (step === 0) { if (!conversation.teamName) return; conversation.channelMeetNow() }
            else if (step === 1) { console.warn("CHMEET prejoin", needPreJoin().visible, needPreJoin().meetNow, needPreJoin().subject); needPreJoin().contentItem.grabToImage(r => r.saveToFile(dir + "prejoin.png")) }
            else if (step === 2) { needPreJoin().audio = "none"; needPreJoin().close(); needPreJoin().join(false, false, false) }
            else if (step >= 3 && step <= 9) console.warn("CHMEET state", callBackend.callState, callBackend.callThreadId, callBackend.callPeer)
            else if (step === 10) { console.warn("CHMEET in call", callBackend.callState, "link", callBackend.callInviteUrl); window.contentItem.grabToImage(r => r.saveToFile(dir + "meet.png")) }
            // --join-stay=<s>: stay that long before leaving.
            else if (step < 11 + Math.round(harness.joinStay * 2 / 3)) { if (step % 10 === 0) console.warn("CHMEET staying", callBackend.callState) }
            else if (step === 11 + Math.round(harness.joinStay * 2 / 3)) callBackend.hangUp()
            else if (callBackend.callState !== "" && callBackend.callState !== "ended") { console.warn("CHMEET leaving", callBackend.callState); return }
            else { console.warn("CHMEET left", callBackend.callState); Qt.quit() }
            step++
        }
    }
    ]
}
