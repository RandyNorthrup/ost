// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --content-camera-test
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

    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--content-camera-test")) && ccamTest.status === Loader.Ready
        interval: 1000; repeat: true
        property int step: 0
        property int found: 0
        onTriggered: {
            const a = Qt.application.arguments.find(x => x.startsWith("--content-camera-test"))
            const type = a.indexOf("=") > 0 ? a.slice(a.indexOf("=") + 1) : "whiteboard"
            const fail = Qt.application.arguments.indexOf("--content-camera-fail") >= 0
            const dlg = ccamTest.item
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-ccam-" + n + ".png")))
            const log = t => console.warn("CCAM", t, JSON.stringify({ info: dlg.infoView, detecting: dlg.detecting, preview: dlg.previewRunning, share: dlg.shareEnabled,
                                                                       toast: dlg.toast ? dlg.toastText : "", quadOn: dlg.quadOn, cleanupOn: dlg.cleanupOn, size: [dlg.width, dlg.height] }), callBackend.contentCameraState())
            const f = found
            if (step === 0) { dlg.openFor(type) }
            else if (step === 2) { log("opened"); shot(dlg.infoView ? "info" : "opened") }
            else if (step === 3) { if (dlg.infoView) dlg.gotIt() }
            else if (step === 5) { log("preview"); shot("looking") }
            else if (fail) {
                if (step === 13) { log("before timeout"); shot("still-looking") }
                else if (step === 17) { log("timed out"); shot("no-edges") }
                else if (step === 25) { log("toast gone"); shot("no-edges-after") }
                else if (step === 26) { dlg.close(); log("closed") }
                else if (step === 28) { log("done"); Qt.quit() }
            }
            else if (step > 5 && !f && (!dlg.detecting || step === 20) && dlg.previewRunning) {
                found = step; log("detected"); shot("detected"); backend.saveVideoFrame("content-camera", window.shotPath.replace(".png", "-ccam-preview.png"))
            }
            else if (f && step === f + 1) dlg.toggleCleanup()
            else if (f && step === f + 3) { log("overlay off"); shot("overlay-off") }
            else if (f && step === f + 4) dlg.toggleCleanup()
            else if (f && step === f + 8) { log("overlay on"); shot("overlay-on"); backend.saveVideoFrame("content-camera", window.shotPath.replace(".png", "-ccam-overlay-frame.png")) }
            else if (f && step === f + 9) dlg.rotate()
            else if (f && step === f + 11) { log("rotated"); shot("rotated") }
            else if (f && step === f + 12) { dlg.rotate(); dlg.rotate(); dlg.rotate() }
            else if (f && step === f + 14) { log("rotated back"); dlg.scanAgain() }
            else if (f && step === f + 15) { log("scan again"); shot("scan-again") }
            else if (f && step === f + 23) { log("after scan again"); dlg.toggleEdges() }
            else if (f && step === f + 25) { log("edges off"); shot("edges-off") }
            else if (f && step === f + 26) { dlg.close(); log("closed") }
            else if (f && step === f + 28) { log("done"); Qt.quit() }
            else if (step === 60) { log("gave up"); Qt.quit() }
            step++
        }
    }
    ]
}
