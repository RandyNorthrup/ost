// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --denoise-test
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

    // --denoise-test=<camera path>: Denoising on a (virtual) camera, in a
    // Meet now's pre-join (never joined): two pictures of the preview with
    // Denoising on, two with it off (/tmp/t357-denoise-{on,off}{1,2}.png),
    // then the camera and the setting put back as they were. DENOISE lines
    // with the grain and frame-to-frame change measured on the sent frame.
    Timer {
        readonly property string cam: (Qt.application.arguments.find(a => a.startsWith("--denoise-test=")) || "").slice(15)
        running: cam.length > 0 && backend.signedIn
        interval: 1500; repeat: true
        property int step: 0
        property var before: null
        property var samples: []
        // The sent picture itself (the "self" frame, full size): its red at
        // 20 x 20 points, and over two such samples the grain (spread) and
        // the change from one frame to the next.
        function grid() {
            const out = []
            for (let y = 0; y < 20; y++)
                for (let x = 0; x < 20; x++) out.push(parseInt(backend.previewColorAt(0.1 + 0.04 * x, 0.1 + 0.04 * y).slice(1, 3), 16))
            return out
        }
        function stats(a, b) {
            const mean = a.reduce((s, v) => s + v, 0) / a.length
            const sd = Math.sqrt(a.reduce((s, v) => s + (v - mean) * (v - mean), 0) / a.length)
            const change = a.reduce((s, v, i) => s + Math.abs(v - b[i]), 0) / a.length
            return { grain: Math.round(sd * 100) / 100, change: Math.round(change * 100) / 100 }
        }
        onTriggered: {
            const cap = tag => needPreJoin().contentItem.grabToImage(r => r.saveToFile("/tmp/t357-denoise-" + tag + ".png"))
            const log = (...a) => console.warn("DENOISE", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            switch (step++) {
            case 0: before = { d: videoEffects.denoising, cam: settingsBackend.setting("cameraDevice") }; log("before", before); callBackend.setCameraDevice(cam); needPreJoin().openMeetNow("", "OST denoise test"); break
            case 1: needPreJoin().cameraOn = true; videoEffects.setDenoising(true); break
            case 6: cap("on1"); samples = grid(); break
            case 7: cap("on2"); log("on", settingsBackend.setting("videoDenoising"), stats(samples, grid())); break
            case 8: videoEffects.setDenoising(false); break
            case 12: cap("off1"); samples = grid(); break
            case 13: cap("off2"); log("off", settingsBackend.setting("videoDenoising"), stats(samples, grid())); break
            case 14: needPreJoin().cameraOn = false; needPreJoin().cancel(); break
            case 15: settingsBackend.setSetting("videoDenoising", before.d ? "true" : "false"); callBackend.setCameraDevice(before.cam || ""); log("restored", settingsBackend.setting("videoDenoising"), settingsBackend.setting("cameraDevice")); break
            case 16: Qt.quit(); break
            }
        }
    }
    ]
}
