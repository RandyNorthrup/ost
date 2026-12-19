// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --recognition-test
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

    // --recognition-test=<photo.jpg>,<voice.wav>: Settings ▸ Recognition,
    // then Teams' face capture fed that photo and the voice capture fed that
    // 16 kHz WAV, through to the completion step; pictures of each step and
    // CARDS lines. Enrolls those profiles (remove them afterwards).
    Timer {
        id: recognitionTest
        readonly property var files: (Qt.application.arguments.find(a => a.startsWith("--recognition-test=")) || "").slice(19).split(",")
        running: files[0] !== "" && backend.signedIn
        interval: 2500; repeat: true
        property int step: 0
        property int wait: 0
        function shot(n) { window.contentItem.grabToImage(r => r.saveToFile("/tmp/act/rec-" + n + ".png")) }
        onTriggered: {
            const face = needSettings().faceDialogForTest(), voice = needSettings().voiceDialogForTest()
            const st = step++
            if (st === 0) { rail.current = "settings"; needSettings().pageForTest("recognition") }
            else if (st === 2) { console.warn("CARDS recognition", JSON.stringify(needSettings().cardsForTest()), callBackend.recognitionJson); shot("page") }
            else if (st === 3) { face.testPhoto = files[0]; needSettings().startRecognition("face") }
            else if (st === 4) shot("face")
            else if (st === 5) { face.started = true; face.countdownForTest() }
            else if (st === 6) shot("face-count")
            else if (st >= 7 && st < 40 && !face.finished) { if (st % 4 === 0) console.warn("RECOG face", face.pose, face.error, face.learning) }
            else if (st >= 7 && st < 60 && face.finished && wait === 0) { wait = st; shot("face-done") }
            else if (wait && st === wait + 1) { face.close(); voice.testWav = files[1]; needSettings().startRecognition("voice") }
            else if (wait && st === wait + 2) shot("voice")
            else if (wait && st === wait + 3) voice.start()
            else if (wait && st === wait + 4) voice.end()
            else if (wait && st > wait + 4 && st < wait + 30 && !voice.finished) { if (st % 3 === 0) console.warn("RECOG voice", voice.phase, voice.errorCode) }
            else if (wait && voice.finished && st < wait + 40) { shot("voice-done"); voice.close(); callBackend.loadRecognition(); step = 200 }
            else if (st === 202) { console.warn("CARDS recognition-after", JSON.stringify(needSettings().cardsForTest()), callBackend.recognitionJson); shot("page-after") }
            else if (st >= 204 || st === 60) Qt.quit()
        }
    }
    ]
}
