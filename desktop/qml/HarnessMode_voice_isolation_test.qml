// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --voice-isolation-test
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

    // --voice-isolation-test (TASK-0181, TASK-0183): in a call (with
    // --join-test or a 1:1 call harness), VITEST lines every 5 s: the
    // noise suppression choice, the isolator's counters, the dominant
    // speaker. --vi-off-at=<s> switches to Background noise only that many
    // seconds after the call goes live (--vi-on-at=<s> back to Voice
    // isolation). --vi-announce presses Announce active speaker
    // (Ctrl+Alt+Shift+S, a real key event) in the call window at each line
    // (ANNOUNCE lines). --vi-admit lets in whoever waits in the lobby.
    Timer {
        running: Qt.application.arguments.indexOf("--voice-isolation-test") >= 0 && backend.signedIn
        interval: 5000; repeat: true
        property int live: 0
        property var keys: null
        property int pinnedAt: 0
        function num(n) { return parseInt((Qt.application.arguments.find(a => a.startsWith("--vi-" + n + "-at=")) || "=0").split("=")[1]) || 0 }
        onTriggered: {
            if (!needCallWindow().live) { if (live > 0) console.warn("VITEST call", callBackend.callState); return }
            live++
            const w = needCallWindow(), secs = live * 5
            const lobby = JSON.parse(callBackend.callLobbyJson || "[]")
            if (Qt.application.arguments.indexOf("--vi-admit") >= 0 && lobby.length) {
                console.warn("VITEST admitting", JSON.stringify(lobby.map(p => p.name)))
                lobby.forEach(p => callBackend.admitFromLobby(p.id, p.name, true))
            }
            if (num("off") && secs === num("off")) { settingsBackend.setSetting("noiseSuppressionMode", "Auto"); backend.applyVoiceIsolation(); console.warn("VITEST switched Background noise only") }
            if (num("on") && secs === num("on")) { settingsBackend.setSetting("noiseSuppressionMode", "Pns"); backend.applyVoiceIsolation(); console.warn("VITEST switched Voice isolation") }
            // --vi-camera: the camera on once in the call (a Signer's
            // sign language detection needs it).
            if (Qt.application.arguments.indexOf("--vi-camera") >= 0 && live === 1 && callBackend.callCanVideo && !callBackend.callCameraOn) callBackend.toggleCamera()
            console.warn("VITEST", secs, JSON.stringify({ vi: callBackend.voiceIsolationJson, stats: backend.voiceIsolationStats(), speaker: w.speakerId, others: w.others.map(p => [p.name, p.id]),
                signing: w.signingIds, camera: callBackend.callCameraOn,
                badges: w.others.concat([w.selfEntry]).filter(p => w.isSigning(p.self ? w.selfId : p.id)).map(p => [p.name, w.tetheredOf(p).map(q => q.name), w.signingTooltip(w.tetheredOf(p))]),
                stage: w.stageForTest() }))
            // --vi-pin-all=<n>: once <n> others are in the call, Pin for me
            // on each of them (the pin area); 30 s later they are unpinned.
            const pinAll = parseInt((Qt.application.arguments.find(a => a.startsWith("--vi-pin-all=")) || "=0").split("=")[1]) || 0
            if (pinAll > 0) {
                if (!pinnedAt && w.others.length >= pinAll) { w.others.forEach(p => w.pinPerson(p.id)); pinnedAt = secs }
                else if (pinnedAt && secs === pinnedAt + 30) w.others.forEach(p => w.unpinPerson(p.id))
            }
            // --vi-audio-ui: the Audio settings pane (10 s), then the Mic
            // flyout (20 s), with their noise suppression choice.
            if (Qt.application.arguments.indexOf("--vi-audio-ui") >= 0) {
                // The pane's Spatial audio row (TASK-0232): logged at 10,
                // 15 and 20 s; with --vi-spatial-pane switched from the
                // pane at 15 s and back at 20 s.
                const pane = w.audioPaneForTest()
                if (secs === 10) { w.side = "audio"; console.warn("VITEST pane spatial row", JSON.stringify(pane.spatialRowForTest())) }
                else if (secs === 15) {
                    if (Qt.application.arguments.indexOf("--vi-spatial-pane") >= 0) { pane.setSpatial(!pane.spatialOn); console.warn("VITEST pane spatial toggled") }
                    console.warn("VITEST pane spatial row", JSON.stringify(pane.spatialRowForTest()))
                    needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-vi-pane-15.png")))
                }
                else if (secs === 20) {
                    if (Qt.application.arguments.indexOf("--vi-spatial-pane") >= 0) { pane.setSpatial(!pane.spatialOn); console.warn("VITEST pane spatial toggled") }
                    console.warn("VITEST pane spatial row", JSON.stringify(pane.spatialRowForTest()))
                    w.side = ""; w.openAudioOptionsForTest()
                }
                // The flyout's Spatial audio row (TASK-0231); with
                // --vi-spatial-toggle it is switched at 25 s and back at 40 s.
                if (secs >= 20 && secs <= 45) console.warn("VITEST spatial row", JSON.stringify(w.audioFlyoutSpatialForTest()))
                if (Qt.application.arguments.indexOf("--vi-spatial-toggle") >= 0 && (secs === 25 || secs === 40)) { w.openAudioOptionsForTest(); w.toggleFlyoutSpatialForTest(); console.warn("VITEST spatial toggled", JSON.stringify(w.audioFlyoutSpatialForTest())) }
            }
            if (Qt.application.arguments.indexOf("--vi-shots") >= 0) needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-vi-" + secs + ".png")))
            if (Qt.application.arguments.indexOf("--vi-announce") >= 0) {
                if (!keys) keys = Qt.createQmlObject('import QtTest; TestCase { when: false; name: "viannounce" }', w.contentItem)
                w.requestActivate()
                keys.keyClick(Qt.Key_S, Qt.ControlModifier | Qt.AltModifier | Qt.ShiftModifier)
            }
        }
    }
    ]
}
