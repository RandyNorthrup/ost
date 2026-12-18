// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --video-call-test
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

    // --video-call-test: in the chat with OST Test 2, capture the header, place a
    // Video call (answered on the other side), capture the call window with
    // the camera state, hang up after ~30 s and log the remembered choice.
    Timer {
        running: Qt.application.arguments.indexOf("--video-call-test") >= 0 && backend.signedIn && chatList.chats.some(c => c.name === "OST Test 2")
        interval: 2500; repeat: true
        property int step: 0
        onTriggered: {
            const cap = (w, tag) => w.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            if (step === 0) { const c = chatList.chats.find(c => c.name === "OST Test 2"); chatBackend.selectChat(c.id, c.name) }
            else if (step === 2) { console.warn("VIDEOCALL choice before", callBackend.headerCallVideo); cap(window, "header") }
            else if (step === 3) callBackend.startVideoCall()
            else if (step === 4) console.warn("VIDEOCALL choice now", callBackend.headerCallVideo, "state", callBackend.callState)
            else if (step === 16) { console.warn("VIDEOCALL state", callBackend.callState, "camera", callBackend.callCameraOn, "canVideo", callBackend.callCanVideo); cap(needCallWindow(), "call") }
            else if (step === 18) cap(window, "header-after")
            else if (step === 20) callBackend.hangUp()
            else if (step === 23) { console.warn("VIDEOCALL after", callBackend.callState, "choice", callBackend.headerCallVideo); Qt.quit() }
            step++
        }
    }
    ]
}
