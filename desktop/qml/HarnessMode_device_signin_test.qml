// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --device-signin-test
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

    // --device-signin-test with a picture path (issue #402): the sign-in in
    // the user's own browser on the sign-in screen (a signed-out profile):
    // DeviceSignInCard's states as backend.deviceSignInJson sets them
    // (fetching a code, waiting with one, each way it can stop, then gone,
    // Microsoft's page uncovered), each pictured -device-<state>.png.
    // DEVICESIGNIN lines. Azure AD isn't asked for a code.
    Timer {
        id: deviceSignInTest
        running: Qt.application.arguments.indexOf("--device-signin-test") >= 0 && !backend.hasCredentials && backend.signInPage.length > 0
        interval: 1500; repeat: true
        property int step: 0
        readonly property var states: [
            ["starting", { state: "starting" }],
            ["waiting", { state: "waiting", code: "BXL8FME22", url: "https://login.microsoft.com/device" }],
            ["declined", { state: "failed", failure: "declined" }],
            ["expired", { state: "failed", failure: "expired" }],
            ["blocked", { state: "failed", failure: "blocked" }],
            ["failed", { state: "failed", failure: "failed", detail: "Failed to request device code: connection refused" }]
        ]
        function log(a, b) { console.warn("DEVICESIGNIN", step, a, b === undefined ? "" : b) }
        function shot(n) { window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-device-" + n + ".png"))) }
        onTriggered: {
            step++
            const n = states.length * 2
            if (step <= n) {
                const s = states[Math.floor((step - 1) / 2)]
                if ((step - 1) % 2 === 0) { backend.deviceSignInJson = JSON.stringify(s[1]); log("set", s[0] + " (read back " + backend.deviceSignInJson.length + " chars)") }
                else { shot(s[0]); log("pictured", s[0]) }
            }
            else if (step === n + 1) { backend.deviceSignInJson = ""; log("cleared") }
            else if (step === n + 2) { shot("gone"); log("pictured", "gone") }
            else { log("done"); stop(); Qt.quit() }
        }
    }
    ]
}
