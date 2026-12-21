// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --join-recording-consent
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

    // --join-recording-consent (with --join-test, TASK-0513): in a meeting
    // whose organizer requires agreement to recording, wait for the
    // recording, then: unmute -> the prompt -> No (still muted); camera ->
    // the prompt -> No; unmute -> Yes (unmuted, "You've agreed"). Logs RC
    // <state> on every change and saves <shot>-rc-*.png of the call
    // window (the camera is never turned on).
    Timer {
        running: Qt.application.arguments.indexOf("--join-recording-consent") >= 0 && callBackend.callState === "connected"
        interval: 2000; repeat: true
        property int phase: 0
        property int ticks: 0
        property string last: ""
        onTriggered: {
            const s = needCallWindow().recordingConsentForTest()
            s.muted = callBackend.callMuted
            s.byMeeting = callBackend.callMutedByMeeting
            s.camera = callBackend.callCameraOn
            const j = JSON.stringify(s)
            if (j !== last) { console.warn("RC", phase, j); last = j }
            const grab = n => needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-rc-" + n + ".png")))
            ticks++
            if (phase === 0 && s.notice) { grab("notice"); phase = 1; ticks = 0 }
            else if (phase === 1 && s.required && ticks >= 3) { callBackend.toggleMute(); phase = 2; ticks = 0 }
            else if (phase === 2 && s.dialog && ticks >= 1) { grab("dialog"); phase = 3; ticks = 0 }
            else if (phase === 3 && ticks >= 2) { needCallWindow().recordingConsentAnswerForTest(false); phase = 4; ticks = 0 }
            else if (phase === 4 && ticks >= 3) { grab("declined"); callBackend.toggleCamera(); phase = 5; ticks = 0 }
            else if (phase === 5 && ticks >= 2) { console.warn("RC camera asked", s.dialog, s.pending); needCallWindow().recordingConsentAnswerForTest(false); phase = 6; ticks = 0 }
            else if (phase === 6 && ticks >= 3) { callBackend.toggleMute(); phase = 7; ticks = 0 }
            else if (phase === 7 && ticks >= 2) { console.warn("RC mic asked again", s.dialog); needCallWindow().recordingConsentAnswerForTest(true); phase = 8; ticks = 0 }
            else if (phase === 8 && ticks >= 6) { grab("agreed"); console.warn("RC agreed", j); phase = 9; ticks = 0 }
            // Once Teams stops its recording, start one here: the starter is
            // asked "First we'll need everyone to agree" first; then stop it.
            else if (phase === 9 && !s.notice && callBackend.callRecordingState === "" && ticks >= 3) { needCallWindow().recordControl("RecordingButton"); phase = 10; ticks = 0 }
            else if (phase === 10 && ticks >= 1) { console.warn("RC starter asked", s.starter); grab("starter"); phase = 11; ticks = 0 }
            else if (phase === 11 && ticks >= 2) { needCallWindow().recordingConsentContinueForTest(true); phase = 12; ticks = 0 }
            else if (phase === 12 && ticks >= 2) { needCallWindow().confirmRecordDialogForTest(); phase = 13; ticks = 0 }
            else if (phase === 13 && s.notice && ticks >= 8) { grab("self-notice"); console.warn("RC self", j); phase = 14; ticks = 0 }
            else if (phase === 14 && ticks >= 10) { needCallWindow().recorderCommand("stopRecording", "", false); phase = 15; ticks = 0 }
        }
    }
    ]
}
