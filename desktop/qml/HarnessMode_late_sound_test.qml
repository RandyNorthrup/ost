// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --late-sound-test
//
// A test-harness mode (TASK-0866). Only test-harness builds have it
// (desktop/build.rs). HarnessTimers.qml makes it when the run has the flag
// above, in its own context: harness.<name>, HarnessTimers.qml's ids and
// Main.qml's (window, backend, ...) are in scope here.
// tools/harness/harness_modes.py check keeps that line in step with the
// blocks' own running conditions.

import QtQuick
// The names this file reads unqualified are HarnessTimers.qml's and
// Main.qml's (its context), which the linter can't see from here:
// qmllint disable unqualified
QtObject {
    property list<QtObject> timers: [

    // --late-sound-test (TASK-1333 #1): Test mic and speaker (a Meet now's
    // pre-join, never joined) and the voice profile's recording (started
    // and cancelled, never sent), each started twice: with the sound server
    // as it is, and 15 s after the line "stop the sound server now", for
    // whoever runs it to stop it. With OST_GUI_STALL_WATCH=1 OST logs how
    // long the window stood still ("gui stall"). Lines LATESOUND with the
    // time in ms.
    Timer {
        running: Qt.application.arguments.indexOf("--late-sound-test") >= 0 && backend.signedIn
        interval: 1000; repeat: true
        property int step: 0
        property int round: 1
        onTriggered: {
            const log = (...a) => console.warn("LATESOUND", Date.now(), "round", round, ...a)
            const test = needPreJoin().audioTestForTest(), voice = needSettings().voiceDialogForTest()
            switch (step) {
            case 0: rail.current = "settings"; needSettings().pageForTest("recognition"); needPreJoin().openMeetNow("", "OST sound test"); break
            case 4: log("speaker test starts", callBackend.audioTestJson); test.start(); log("speaker test: back"); break
            case 11: log("speaker", callBackend.audioTestJson); test.proceedButton.run(); log("microphone test: back"); break
            case 18: log("microphone", callBackend.audioTestJson); test.proceedButton.run(); break
            case 20: if (test.opened) test.close(); break
            case 22: voice.show(); break
            case 24: log("voice recording starts", voice.phase); voice.start(); log("voice recording: back", voice.phase); break
            case 31: log("voice recording", voice.phase, voice.errorCode || "no error"); voice.close(); break
            case 34:
                if (round === 2) { needPreJoin().cancel(); break }
                log("stop the sound server now"); round = 2
                break
            case 49:
                if (!again) { again = true; step = 4; return }
                break
            case 50: log("done"); break
            case 52: Qt.quit(); return
            }
            step++
        }
        property bool again: false
    }
    ]
}
