// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --device-signin-live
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

    // --device-signin-live with a picture path (issue #402): on the sign-in
    // screen (a signed-out profile), the sign-in in the user's own browser
    // for real, as the WebAuthn dialog's option starts it: Azure AD's code
    // (DEVICESIGNIN-LIVE lines with the card's state, never a token), the
    // card pictured -device-live-<step>.png; finished by whoever signs in
    // at Microsoft's page, the app loads; quits after 10 minutes.
    Timer {
        id: deviceSignInLive
        running: Qt.application.arguments.indexOf("--device-signin-live") >= 0 && !backend.hasCredentials && backend.signInPage.length > 0
        interval: 3000; repeat: true
        property int t: 0
        property string last: ""
        function shot(n) { window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-device-live-" + n + ".png"))) }
        onTriggered: {
            t++
            if (t === 1) { console.warn("DEVICESIGNIN-LIVE begin"); backend.beginDeviceSignIn() }
            const j = backend.deviceSignInJson
            if (j !== last) {
                last = j
                const v = j ? JSON.parse(j) : {}
                console.warn("DEVICESIGNIN-LIVE state", v.state || "none", v.code ? "code " + v.code : "", v.failure || "")
                shot(v.state || "none")
            }
            if (t > 200) { console.warn("DEVICESIGNIN-LIVE timeout"); Qt.quit() }
        }
    },

    // After it: signed in (the app loaded), DEVICESIGNIN-LIVE signed-in.
    Timer {
        running: Qt.application.arguments.indexOf("--device-signin-live") >= 0 && backend.signedIn
        interval: 8000
        onTriggered: { console.warn("DEVICESIGNIN-LIVE signed-in", backend.userName.length > 0); window.contentItem.grabToImage(r => { r.saveToFile(window.shotPath.replace(".png", "-device-live-app.png")); Qt.quit() }) }
    }
    ]
}
