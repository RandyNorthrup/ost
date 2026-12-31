// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --websso-redirect-test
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

    // --websso-redirect-test (TASK-0773; no sign-in): the identity broker's
    // credential header goes to https://login.microsoftonline.com and
    // nowhere else, redirects included (WebSsoRedirectTest.qml, with the
    // local servers of src/websso_redirect_test.rs). CI runs it.
    Timer {
        running: Qt.application.arguments.indexOf("--websso-redirect-test") >= 0
        interval: 500
        onTriggered: {
            const c = Qt.createComponent("WebSsoRedirectTest.qml")
            if (c.status !== Component.Ready) {
                console.warn("WEBSSOREDIRECT FAIL", c.errorString())
                Qt.quit()
                return
            }
            c.createObject(window.contentItem, { sso: webAppsProfile.ssoMaker.createObject(harness), th: webAppsProfile.theme })
        }
    }
    ]
}
