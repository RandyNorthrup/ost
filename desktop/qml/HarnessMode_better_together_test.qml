// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --better-together-test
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

    // --better-together-test: Teams' Better Together (TASK-0162). Shows
    // Settings ▸ Devices ▸ Manage devices and logs BT lines (the paired
    // phones) every 2 s. A phone's pairing prompt is captured
    // (/tmp/act/bt-pair.png) and answered by --bt-pair=accept|cancel (left
    // open without one). With a phone listed, the page is captured
    // (bt-paired.png); --bt-disconnect then presses its Disconnect and
    // captures the page again (bt-unpaired.png). Ends after --bt-minutes
    // (default 5).
    Timer {
        running: Qt.application.arguments.indexOf("--better-together-test") >= 0 && backend.signedIn
        interval: 2000; repeat: true
        property int step: 0
        property bool pairShot: false
        property bool pairedShot: false
        property bool disconnected: false
        readonly property string arg: (Qt.application.arguments.find(x => x.startsWith("--bt-pair=")) || "").split("=")[1] || ""
        readonly property int minutes: parseInt((Qt.application.arguments.find(x => x.startsWith("--bt-minutes=")) || "=5").split("=")[1])
        onTriggered: {
            const st = step++
            if (st === 0) { rail.current = "settings"; needSettings().pageForTest("devices", "connected"); return }
            const devices = JSON.parse(callBackend.betterTogetherDevices())
            console.warn("BT", JSON.stringify(devices), "prompt", btPairDialog.opened, btPairDialog.deviceName)
            if (btPairDialog.opened && !pairShot) {
                pairShot = true
                console.warn("BT-PROMPT", btPairDialog.title, "|", btPairDialog.body, "|", btPairDialog.width, btPairDialog.height)
                window.contentItem.grabToImage(r => r.saveToFile("/tmp/act/bt-pair.png"))
                return
            }
            if (btPairDialog.opened && pairShot && arg === "accept") { btPairDialog.answered = true; callBackend.betterTogetherAnswer(true); btPairDialog.close(); return }
            if (btPairDialog.opened && pairShot && arg === "cancel") { btPairDialog.close(); return }
            if (devices.length > 0 && !pairedShot) { pairedShot = true; window.contentItem.grabToImage(r => r.saveToFile("/tmp/act/bt-paired.png")); return }
            if (devices.length > 0 && pairedShot && !disconnected && Qt.application.arguments.indexOf("--bt-disconnect") >= 0 && st > 5) {
                disconnected = true
                console.warn("BT-DISCONNECT", devices[0].endPointId)
                callBackend.betterTogetherUnpair(devices[0].endPointId)
                return
            }
            if (disconnected && devices.length === 0) { window.contentItem.grabToImage(r => r.saveToFile("/tmp/act/bt-unpaired.png")); console.warn("BT-UNPAIRED"); disconnected = false }
            if (st * interval > minutes * 60000) Qt.quit()
        }
    }
    ]
}
