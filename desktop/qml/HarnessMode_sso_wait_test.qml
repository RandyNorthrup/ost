// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --sso-wait-test
//
// A test-harness mode (TASK-0866), moved out of HarnessTimers.qml. Only
// test-harness builds have it (desktop/build.rs). HarnessTimers.qml makes
// it when the run has one of the flags above ("always": in every harness
// run), in its own context: harness.<name>, HarnessTimers.qml's ids and
// Main.qml's (window, backend, ...) are in scope here as they were there.
// tools/harness/harness_modes.py check keeps that line in step with the
// blocks' own running conditions.

import QtQuick
import "sign_in_sso.mjs" as SignInSso
// The names this file reads unqualified are HarnessTimers.qml's and
// Main.qml's (its context), which the linter can't see from here:
// qmllint disable unqualified
QtObject {
    property list<QtObject> timers: [

    // --sso-wait-test (TASK-0773; no sign-in, no network): the sign-in
    // page's wait for the identity broker (sign_in_sso.mjs), run as
    // SignIn.qml runs it with a real WebSso object whose look is still
    // pending (a new one, never asked to look; the window's own has
    // looked by now): the wait must take the pending path, the page must
    // be shown within its 3 s, and no member it uses may be missing.
    // Logs SSOWAIT PASS or SSOWAIT FAIL, then quits. CI runs it.
    Timer {
        running: Qt.application.arguments.indexOf("--sso-wait-test") >= 0
        interval: 250; repeat: true
        property int ticks: 0
        property int shows: 0
        property string how: ""
        property Timer wait: Timer { interval: 3000 }
        onTriggered: {
            ticks++
            if (ticks === 1) {
                const sso = webAppsProfile.ssoMaker.createObject(harness)
                console.warn("SSOWAIT members lookedUp:", typeof sso.lookedUp, "lookedUpChanged:", typeof (sso.lookedUpChanged && sso.lookedUpChanged.connect))
                try {
                    how = SignInSso.whenLookedUp(sso, () => shows++, wait)
                } catch (e) {
                    console.warn("SSOWAIT FAIL the wait threw:", e)
                    Qt.quit()
                }
            } else if (shows > 0) {
                console.warn(how === "waiting" ? "SSOWAIT PASS" : "SSOWAIT FAIL the look wasn't pending", how, "shown after", ticks * 250, "ms")
                Qt.quit()
            } else if (ticks > 20) {
                console.warn("SSOWAIT FAIL the page wasn't shown within 5 s", how)
                Qt.quit()
            }
        }
    }
    ]
}
