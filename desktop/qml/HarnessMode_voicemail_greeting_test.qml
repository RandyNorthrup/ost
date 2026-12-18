// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --voicemail-greeting-test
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

    // --voicemail-greeting-test: Settings ▸ Calls ▸ Voicemail ▸ Record a
    // greeting (TASK-0152): the card, then Teams' call to your own
    // voicemail in the call window. --voicemail-keys=<keys>@<s>,… sends
    // dial-pad keys that many seconds after it connects (the voicemail's
    // menu is driven by them); --voicemail-stay=<s> (default 60) leaves
    // then. Logs VOICEMAIL lines; pictures -vm-card, -vm-call, -vm-ended.
    Timer {
        running: Qt.application.arguments.indexOf("--voicemail-greeting-test") >= 0 && backend.signedIn
        interval: 1000; repeat: true
        property int step: 0
        property int connectedAt: -1
        property int endedAt: -1
        readonly property var keys: ((Qt.application.arguments.find(a => a.startsWith("--voicemail-keys=")) || "").slice(17)).split(",").filter(k => k.indexOf("@") > 0).map(k => ({ keys: k.split("@")[0], at: parseInt(k.split("@")[1]) }))
        readonly property int stay: parseInt((Qt.application.arguments.find(a => a.startsWith("--voicemail-stay=")) || "--voicemail-stay=60").slice(17))
        function shot(n) { window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + n + ".png"))) }
        function callShot(n) { needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + n + ".png"))) }
        onTriggered: {
            if (step % 5 === 0) console.warn("VOICEMAIL", step, "state", callBackend.callState, "voicemail", callBackend.callVoicemail, "peer", callBackend.callPeer, "dtmf", callBackend.callCanDtmf)
            if (step === 0) { rail.current = "settings"; needSettings().pageForTest("calls") }
            else if (step === 3) shot("vm-card")
            else if (step === 4) callBackend.recordVoicemailGreeting()
            if (connectedAt < 0 && callBackend.callState === "connected") {
                connectedAt = step
                console.warn("VOICEMAIL connected; bar", JSON.stringify(needCallWindow().ubar.bar), "more", JSON.stringify(needCallWindow().ubar.more.map(s => s.items.map(i => i.name))))
            }
            if (connectedAt >= 0 && endedAt < 0) {
                const t = step - connectedAt
                if (t === 4) callShot("vm-call")
                keys.filter(k => k.at === t).forEach(k => {
                    console.warn("VOICEMAIL keys", k.keys, "at", t)
                    for (var i = 0; i < k.keys.length; i++) callBackend.sendDtmf(k.keys[i])
                })
                if (t === stay && callBackend.callState === "connected") { console.warn("VOICEMAIL leaving"); callBackend.hangUp() }
            }
            if (step > 4 && endedAt < 0 && (callBackend.callState === "ended" || callBackend.callState === "")) {
                endedAt = step
                console.warn("VOICEMAIL ended at", step - connectedAt, "s after connecting; status", backend.statusText)
                callShot("vm-ended")
            }
            if (endedAt >= 0 && step === endedAt + 4) { Qt.quit(); return }
            if (step > stay + 120) { console.warn("VOICEMAIL gave up"); if (callBackend.callState === "connected") callBackend.hangUp(); Qt.quit(); return }
            step++
        }
    }
    ]
}
