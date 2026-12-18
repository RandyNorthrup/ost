// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --cqf-setting-test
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

    // --cqf-setting-test: Settings ▸ Privacy's call quality survey opt-in
    // (in the Surveys card): as found (off by default), turned on, captured,
    // and turned off again. CQFSET lines; pictures -cqfset-{off,on}.png.
    Timer {
        running: Qt.application.arguments.indexOf("--cqf-setting-test") >= 0 && backend.signedIn && backend.orgName.length > 0
        interval: 3000; repeat: true
        property int step: 0
        property string found: ""
        function shot(n) { window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-cqfset-" + n + ".png"))) }
        onTriggered: {
            if (step === 0) { found = settingsBackend.setting("callQualitySurvey"); console.warn("CQFSET found", JSON.stringify(found)); rail.current = "settings"; needSettings().pageForTest("privacy") }
            else if (step === 1) { needSettings().scrollForTest(); needSettings().scrollByForTest(-330) }
            else if (step === 2) shot("off")
            else if (step === 3) { settingsBackend.setSetting("callQualitySurvey", "true"); needSettings().pageForTest("about") }
            else if (step === 4) needSettings().pageForTest("privacy")
            else if (step === 5) { needSettings().scrollForTest(); needSettings().scrollByForTest(-330) }
            else if (step === 6) { shot("on"); console.warn("CQFSET on", settingsBackend.setting("callQualitySurvey")) }
            else if (step === 7) { settingsBackend.setSetting("callQualitySurvey", found === "true" ? "true" : "false"); console.warn("CQFSET put back", settingsBackend.setting("callQualitySurvey")); Qt.quit(); return }
            step++
        }
    }
    ]
}
