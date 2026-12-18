// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --recognition-states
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

    // --recognition-states: Settings ▸ Recognition in each of Teams'
    // states (set locally, nothing sent), as CARDS and CARDROWS lines.
    Timer {
        running: Qt.application.arguments.indexOf("--recognition-states") >= 0 && backend.signedIn
        interval: 1500; repeat: true
        property int step: 0
        readonly property var states: [
            { loaded: true },
            { loaded: true, passiveVoice: true },
            { loaded: true, voice: true },
            { loaded: true, voice: true, passiveVoice: true, face: true }]
        onTriggered: {
            const st = step++
            if (st === 0) { rail.current = "settings"; needSettings().pageForTest("recognition") }
            else if (st < 4) {}
            else if (st - 3 <= states.length * 2) {
                const k = st - 3
                const i = Math.floor((k - 1) / 2)
                if (k % 2 === 1) callBackend.recognitionJson = JSON.stringify(states[i])
                else {
                    console.warn("CARDS recognition-" + i, JSON.stringify(needSettings().cardsForTest()))
                    console.warn("CARDROWS voice-" + i, JSON.stringify(needSettings().cardRowsForTest("Voice Recognition")))
                    console.warn("CARDROWS face-" + i, JSON.stringify(needSettings().cardRowsForTest("Face Recognition")))
                    window.contentItem.grabToImage(r => r.saveToFile("/tmp/act/recst-" + i + ".png"))
                }
            } else Qt.quit()
        }
    }
    ]
}
