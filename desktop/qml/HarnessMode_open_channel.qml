// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --open-channel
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

    // --open-channel=<id>: open that channel, capture the window after 10 s
    // and 20 s (its live roster logged), then quit.
    Timer {
        readonly property string id: (Qt.application.arguments.find(a => a.startsWith("--open-channel=")) || "").slice(15)
        running: id.length > 0 && backend.signedIn && !!chatBackend.teamsJson
        interval: 2000; repeat: true
        property int step: 0
        onTriggered: {
            if (step === 0) {
                const ch = JSON.parse(chatBackend.teamsJson).reduce((a, t) => a.concat(t.channels || []), []).find(c => c.id === id)
                if (!ch) { console.warn("OPENCHANNEL not found"); return }
                chatBackend.selectChat(ch.id, ch.name)
            } else if (step === 5 || step === 10) {
                console.warn("OPENCHANNEL live roster", callBackend.chatLiveRosterJson)
                window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-channel" + step + ".png")))
            } else if (step === 11 && Qt.application.arguments.indexOf("--open-channel-details") >= 0) console.warn("OPENCHANNEL details", conversation.seeDetailsForTest())
            else if (step === 14 && Qt.application.arguments.indexOf("--open-channel-details") >= 0) window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-postview.png")))
            else if (step === 15 && Qt.application.arguments.indexOf("--open-channel-details") >= 0) { conversation.postViewRoot = ""; Qt.callLater(() => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-back.png")))) }
            else if (step === 17 && Qt.application.arguments.indexOf("--open-channel-details") >= 0) Qt.quit()
            else if (step === 11 && Qt.application.arguments.indexOf("--open-channel-join") < 0 && Qt.application.arguments.indexOf("--open-channel-details") < 0) Qt.quit()
            // --open-channel-join: Join the live meeting from its post (the
            // pre-join screen), join without audio, check who's in, leave.
            else if (step === 11) console.warn("OPENCHANNEL join", conversation.joinLiveMeetingForTest())
            else if (step === 13) { console.warn("OPENCHANNEL prejoin", needPreJoin().visible, needPreJoin().subject, needPreJoin().joinUrl.slice(0, 80)); needPreJoin().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-prejoin.png"))) }
            else if (step === 14) { needPreJoin().audio = "none"; needPreJoin().close(); needPreJoin().join(false, false, false) }
            else if (step === 20) { console.warn("OPENCHANNEL in call", callBackend.callState, callBackend.callRosterJson.slice(0, 300)); needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-call.png"))) }
            else if (step === 22) callBackend.hangUp()
            else if (step === 25) Qt.quit()
            step++
        }
    }
    ]
}
