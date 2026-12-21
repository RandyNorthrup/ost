// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --privacy-test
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

    // --privacy-test: Settings ▸ Privacy and its Manage priority access /
    // Manage blocked people pages; adds OST Test 2 to priority access, then
    // removes them again. Logs PRIVACY lines.
    Timer {
        running: Qt.application.arguments.indexOf("--privacy-test") >= 0 && backend.signedIn && backend.orgName.length > 0
        interval: 3000; repeat: true
        property int step: 0
        readonly property string test2: "8:orgid:9edcc62f-2f4b-4f55-bbf9-02c7cbaadbb5"
        function shot(n) { window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + n + ".png"))) }
        onTriggered: {
            if (step === 0) { rail.current = "settings"; needSettings().pageForTest("privacy") }
            else if (step === 1) shot("privacy")
            else if (step === 2) needSettings().pageForTest("privacy", "priority")
            else if (step === 3) { shot("priority-empty"); chatBackend.channelAction("people-list-add", "", "", JSON.stringify({ list: "priority", mri: test2 })) }
            else if (step === 4) { console.warn("PRIVACY after add", chatBackend.channelActionResult) }
            else if (step === 5) { shot("priority-one"); chatBackend.channelAction("people-list-remove", "", "", JSON.stringify({ list: "priority", mri: test2 })) }
            else if (step === 6) { console.warn("PRIVACY after remove", chatBackend.channelActionResult); needSettings().pageForTest("privacy", "blocked") }
            else if (step === 7) shot("blocked")
            else if (step === 8) needSettings().pageForTest("privacy")
            else if (step === 9) shot("privacy-top")
            else if (step === 10) needSettings().scrollForTest()
            else if (step === 11) shot("privacy-lower")
            // Optional connected experiences off: the fun picker without GIPHY.
            // (The chat first: a run refused for want of one changes no setting.)
            else if (step === 12) { const c = harness.testGroupChat(); if (!c) { harness.stopNoTestChat(); return } settingsBackend.changeSetting("prop", "controllerConnectedServicesEnabled", JSON.stringify("false")); rail.current = "chat"; chatBackend.selectChat(c.id, c.name) }
            else if (step === 14) conversation.openEmojiForTest()
            else if (step === 15) { console.warn("PRIVACY gifsOn", conversation.funPickerForTest().gifsOn); shot("fun-no-gifs") }
            else if (step === 16) { conversation.funPickerForTest().close(); settingsBackend.changeSetting("prop", "controllerConnectedServicesEnabled", JSON.stringify("true")) }
            else if (step === 17) console.warn("PRIVACY gifsOn after", conversation.funPickerForTest().gifsOn)
            else if (step > 17) { Qt.quit(); return }
            step++
        }
    }
    ]
}
