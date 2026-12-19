// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --spatial-audio-test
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

    // --spatial-audio-test: Settings ▸ Devices' Spatial audio row (TASK-0157):
    // its state and place (SPATIAL lines, -spatial-devices.png); with
    // --spatial-audio-on / --spatial-audio-off it is turned on or off
    // first. With --join-test in a meeting the call window logs the tiles'
    // places every 5 s (SPATIAL tiles).
    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--spatial-audio-test")) && backend.signedIn
        interval: 2000; repeat: true
        property int step: 0
        /// 2 s steps since the meeting connected.
        property int callStep: 0
        function shot(n) { window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + n + ".png"))) }
        onTriggered: {
            const inCall = callBackend.callState === "connected"
            if (inCall) {
                // --spatial-audio-admit: let in everyone waiting (our test
                // guests), as "This isn't a bot" ticked.
                const lobby = JSON.parse(callBackend.callLobbyJson || "[]")
                if (Qt.application.arguments.indexOf("--spatial-audio-admit") >= 0 && lobby.length) {
                    console.warn("SPATIAL admitting", JSON.stringify(lobby.map(p => p.name)))
                    lobby.forEach(p => callBackend.admitFromLobby(p.id, p.name, true))
                }
                // --spatial-audio-hide-me: Teams' Hide for me (the others
                // side by side); --spatial-audio-layout=speaker: Speaker view.
                if (Qt.application.arguments.indexOf("--spatial-audio-hide-me") >= 0) needCallWindow().hideMe = true
                const lay = (Qt.application.arguments.find(a => a.startsWith("--spatial-audio-layout=")) || "").slice(23)
                if (lay) needCallWindow().layout = lay
                // --spatial-audio-toggle=on@<step>,off@<step>: turn Spatial
                // audio on or off mid-meeting at those 2 s steps (as its
                // switch in Settings ▸ Devices does).
                const toggles = (Qt.application.arguments.find(a => a.startsWith("--spatial-audio-toggle=")) || "").slice(23)
                toggles.split(",").filter(x => x.indexOf("@") > 0).forEach(x => {
                    if (parseInt(x.split("@")[1]) === callStep) {
                        console.warn("SPATIAL toggle", x.split("@")[0], "at call step", callStep)
                        settingsBackend.setSetting("spatialAudio", x.split("@")[0] === "on" ? "true" : "false")
                    }
                })
                console.warn("SPATIAL tiles", callStep, JSON.stringify(needCallWindow().spatialForTest()), "speaking", callBackend.callSpeakingJson)
                if (step % 10 === 0) needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-spatial-call.png")))
                step++; callStep++; return
            }
            // Joining a meeting, Settings stays closed (Devices shows the
            // camera's preview).
            const joining = Qt.application.arguments.indexOf("--join-test") >= 0
            if (step === 0) { if (!joining) { rail.current = "settings"; needSettings().pageForTest("devices") } }
            else if (step === 1) {
                if (Qt.application.arguments.indexOf("--spatial-audio-on") >= 0) needSettings().toggleSpatialForTest(true)
                if (Qt.application.arguments.indexOf("--spatial-audio-off") >= 0) needSettings().toggleSpatialForTest(false)
            }
            else if (step === 2) { needSettings().scrollToCardForTest("audio"); console.warn("SPATIAL row", JSON.stringify(needSettings().spatialRowForTest()), "setting", JSON.stringify(settingsBackend.setting("spatialAudio"))) }
            else if (step === 3) { if (!joining) needSettings().scrollToForTest(330) }
            else if (step === 4) { if (!joining) shot("spatial-devices") }
            else if (step === 5 && Qt.application.arguments.indexOf("--join-test") < 0) { Qt.quit(); return }
            step++
        }
    }
    ]
}
