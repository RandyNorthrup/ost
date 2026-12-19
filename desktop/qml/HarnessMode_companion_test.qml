// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --companion-test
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

    // --companion-test (TASK-0408): with this account in a meeting on
    // another device (Teams), wait (up to 3 min) for the banner, press its
    // Join call and check the "Meeting join" window asks "How would you
    // like to join on this device?" (logged, captured as -companion.png);
    // then --companion-choice=add (Add this device: joined with no audio
    // and the camera off), transfer (Transfer to this device: its pre-join,
    // captured, joined with the mic off, then our other devices are removed
    // once connected) or none (the window closed). Joined, it stays
    // --companion-stay=<s> (30) and leaves through the meeting window's
    // Leave, logging the call state until it's gone. Lines COMPANION.
    Timer {
        running: Qt.application.arguments.indexOf("--companion-test") >= 0 && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        property int waited: 0
        property int joinedAt: -1
        readonly property string choice: (Qt.application.arguments.find(a => a.startsWith("--companion-choice=")) || "--companion-choice=none").slice(19)
        readonly property int stay: parseInt((Qt.application.arguments.find(a => a.startsWith("--companion-stay=")) || "--companion-stay=30").slice(17)) || 30
        onTriggered: {
            const log = (...a) => console.warn("COMPANION", ...a)
            if (step >= 100) { Qt.quit(); return }
            const shot = (w, tag) => w.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-companion" + (tag ? "-" + tag : "") + ".png")))
            const rect = it => { var p = it.mapToItem(null, 0, 0); return [Math.round(p.x * 100) / 100, Math.round(p.y * 100) / 100, Math.round(it.width * 100) / 100, Math.round(it.height * 100) / 100].join(",") }
            if (step === 0 && !callBackend.otherDeviceCallJson && waited < 60) { waited++; return }
            if (step === 0) {
                log("banner", otherDeviceBar.shown, JSON.stringify(otherDeviceBar.text), "after", waited * 3, "s")
                if (!otherDeviceBar.shown) { log("no call on another device"); Qt.quit(); return }
                otherDeviceBar.join()
            } else if (step === 1) {
                const cv = needPreJoin().companionForTest()
                log("window", needPreJoin().visible, JSON.stringify(needPreJoin().title), "companion", needPreJoin().companion, "shown", cv.visible, "preheat skipped", !needPreJoin().phoneChecked)
                log("geometry window", needPreJoin().contentItem.width, needPreJoin().contentItem.height, "add", rect(cv.addButtonForTest()), "transfer", rect(cv.transferButtonForTest()), "focus add", cv.addButtonForTest().activeFocus)
                log("texts", JSON.stringify(cv.addButtonForTest().title), JSON.stringify(cv.addButtonForTest().subtitle), JSON.stringify(cv.transferButtonForTest().title), JSON.stringify(cv.transferButtonForTest().subtitle))
                shot(needPreJoin(), "")
            } else if (step === 2) {
                const cv = needPreJoin().companionForTest()
                if (choice === "add") cv.addButtonForTest().clicked()
                else if (choice === "transfer") cv.transferButtonForTest().clicked()
                else { needPreJoin().cancel(); log("closed without joining"); step = 100; return }
                log("chose", choice)
            } else if (step === 3 && choice === "transfer") {
                log("transfer pre-join", needPreJoin().visible, "companion", needPreJoin().companion, "transfer", needPreJoin().transfer, "audio", needPreJoin().audio, JSON.stringify(needPreJoin().title))
                shot(needPreJoin(), "transfer-prejoin")
            } else if (step === 4 && choice === "transfer") {
                // (Computer audio with the mic off: no sound from this test.)
                needPreJoin().micOn = false
                needPreJoin().joinNow()
                log("join now", "transferOnJoin", window.transferOnJoin)
            } else if (step >= 3 && joinedAt < 0 && step < 40) {
                log("state", callBackend.callState, "prejoin", needPreJoin().visible)
                if (callBackend.callState === "connected") {
                    joinedAt = step
                    log("joined", "hasAudio", callBackend.callHasAudio, "muted", callBackend.callMuted, "camera", callBackend.callCameraOn, "transferOnJoin", window.transferOnJoin)
                }
            } else if (joinedAt >= 0 && step === joinedAt + 2) {
                log("in call", "hasAudio", callBackend.callHasAudio, "muted", callBackend.callMuted, "camera", callBackend.callCameraOn, "banner", otherDeviceBar.shown)
                shot(needCallWindow(), "call")
            } else if (joinedAt >= 0 && step === joinedAt + 2 + Math.ceil(stay / 3)) {
                log("leaving")
                needCallWindow().leave()
            } else if (joinedAt >= 0 && step > joinedAt + 2 + Math.ceil(stay / 3)) {
                log("after leave", JSON.stringify(callBackend.callState), "window", needCallWindow().visible)
                if (callBackend.callState === "" || callBackend.callState === "ended") { log("left"); step = 100; return }
            } else if (step >= 40 && joinedAt < 0) {
                log("never connected", callBackend.callState)
                if (callBackend.callState !== "") needCallWindow().leave()
                step = 100; return
            }
            step++
        }
    }
    ]
}
