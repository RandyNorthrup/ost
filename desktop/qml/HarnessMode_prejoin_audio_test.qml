// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --prejoin-audio-test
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

    // --prejoin-audio-test (TASK-0356 B-16): the Meet now pre-join with its
    // device pickers, the camera picker and Test mic and speaker's steps
    // (speaker, microphone, summary), captured as prejoin-audio-<tag>.png;
    // lines PREJOINAUDIO. Nothing is joined: it cancels at the end.
    Timer {
        running: Qt.application.arguments.indexOf("--prejoin-audio-test") >= 0 && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        onTriggered: {
            const log = (...a) => console.warn("PREJOINAUDIO", ...a)
            const shot = (w, tag) => w.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-prejoin-audio-" + tag + ".png")))
            const t = needPreJoin().audioTestForTest()
            if (step === 0) needPreJoin().openMeetNow("", "OST TEST 356 audio")
            else if (step === 1) { log("rows", needPreJoin().mic, "|", needPreJoin().speaker); shot(needPreJoin(), "prejoin") }
            // (A capture is taken a frame later: each closes the step after.)
            else if (step === 2) needPreJoin().deviceFlyoutForTest("mic")
            else if (step === 3) shot(needPreJoin(), "mic-flyout")
            else if (step === 4) needPreJoin().deviceFlyoutForTest("speaker")
            else if (step === 5) shot(needPreJoin(), "speaker-flyout")
            else if (step === 6) needPreJoin().deviceFlyoutForTest("camera")
            else if (step === 7) shot(needPreJoin(), "camera-flyout")
            else if (step === 8) { needPreJoin().deviceFlyoutForTest(""); t.start() }
            else if (step === 10) { log("speaker step", t.page, callBackend.audioTestJson, t.speakerLeft, t.actionButton ? t.actionButton.text : "-", t.proceedButton.text); shot(needPreJoin(), "speaker") }
            else if (step === 11) t.proceedButton.run()
            else if (step === 14) { log("mic step", t.page, callBackend.audioTestJson, t.micLeft, t.actionButton ? t.actionButton.text : "-", t.proceedButton.text); shot(needPreJoin(), "mic") }
            else if (step === 16) t.proceedButton.run()
            else if (step === 17) { log("summary", t.page, t.allGood, callBackend.audioTestJson); shot(needPreJoin(), "summary") }
            else if (step === 18) { t.proceedButton.run(); log("closed", t.visible, callBackend.audioTestJson) }
            else if (step === 19) { needPreJoin().cancel(); Qt.quit() }
            step++
        }
    }
    ]
}
