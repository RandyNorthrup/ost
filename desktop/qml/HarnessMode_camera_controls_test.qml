// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --camera-controls-test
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

    // --camera-controls-test: Settings ▸ Devices ▸ Video settings'
    // "Automatically adjust camera controls" (TASK-0158) on the chosen
    // camera (choose a test camera: the page shows its preview): the row,
    // the switch off (the camera's automatic controls off, its V4L2 values
    // logged), "Open camera settings" (OST's camera settings with the
    // camera's controls), one control changed and restored, the switch on
    // again. --camera-controls-test=<device> does the same on that camera
    // without opening the page (no pictures: a real camera's image is
    // never shown or captured). CAMCTL lines; -cam-*.png.
    Timer {
        readonly property string arg: Qt.application.arguments.find(a => a.startsWith("--camera-controls-test")) || ""
        readonly property string device: arg.indexOf("=") > 0 ? arg.slice(arg.indexOf("=") + 1) : ""
        running: arg !== "" && backend.signedIn
        interval: 2000; repeat: true
        property int step: 0
        property var before: null
        function shot(n) { if (!device) window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + n + ".png"))) }
        function path() { return device || needSettings().cameraForTest().camera }
        function log(what) {
            const list = JSON.parse(callBackend.cameraControlsJson(path()) || "[]")
            console.warn("CAMCTL", what, "auto", JSON.stringify(callBackend.cameraAutoControls(path())), "setting", JSON.stringify(settingsBackend.setting("autoCameraControls")),
                "controls", JSON.stringify(list.map(c => c.name + "=" + c.value + (c.autoId ? (c.auto ? "(auto)" : "(manual)") : "") + (c.inactive ? "[inactive]" : ""))))
            return list
        }
        onTriggered: {
            if (step === 0) { if (!device) { rail.current = "settings"; needSettings().pageForTest("devices") } }
            else if (step === 2) { if (!device) needSettings().scrollToCardForTest("video"); log("start") }
            else if (step === 3) { if (!device) console.warn("CAMCTL row", JSON.stringify(needSettings().cameraForTest())); shot("cam-start") }
            else if (step === 4) { if (device) callBackend.setCameraAutoControls(device, false); else needSettings().toggleAutoCameraForTest(false) }
            else if (step === 5) { before = log("switch off"); if (!device) console.warn("CAMCTL row", JSON.stringify(needSettings().cameraForTest())); shot("cam-off") }
            else if (step === 6) { if (!device) needSettings().openCameraSettingsForTest() }
            else if (step === 7) shot("cam-settings")
            else if (step === 8) {
                const b = (before || []).find(c => c.kind === "int" && !c.inactive && !c.auto)
                if (b) { console.warn("CAMCTL set", b.name, "to", b.min + Math.round((b.max - b.min) * 0.75), "ok", callBackend.setCameraControl(path(), b.id, b.min + Math.round((b.max - b.min) * 0.75))) }
            }
            else if (step === 9) { log("changed"); shot("cam-settings-changed") }
            else if (step === 10) {
                const b = (before || []).find(c => c.kind === "int" && !c.inactive && !c.auto)
                if (b) console.warn("CAMCTL restore", b.name, b.value, callBackend.setCameraControl(path(), b.id, b.value))
                if (!device) needSettings().cameraSettingsForTest().close()
            }
            else if (step === 11) { if (device) callBackend.setCameraAutoControls(device, true); else needSettings().toggleAutoCameraForTest(true) }
            else if (step === 12) { log("switch on"); if (!device) console.warn("CAMCTL row", JSON.stringify(needSettings().cameraForTest())); shot("cam-on") }
            else if (step >= 13) { Qt.quit(); return }
            step++
        }
    }
    ]
}
