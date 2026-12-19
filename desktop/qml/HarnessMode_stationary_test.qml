// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --stationary-test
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

    // --stationary-test: Settings ▸ Privacy ▸ Stationary device location as
    // the check-out banner's Open settings opens it (STATIONARY lines,
    // pictures /tmp/act/stationary-*.png): the page, its list, a search
    // (--stationary-query=<text>), choosing a building
    // (--stationary-pick=<id>) and Delete, then this device's setting put
    // back. --stationary-suggest=<id>: the banner's building;
    // --stationary-saved=<id>: a set building to start from (one the list
    // lacks shows Teams' "could not be found" note);
    // --stationary-fixture=<file>: Places records to list instead of the
    // tenant's (desktop/src/backend.rs).
    Timer {
        running: Qt.application.arguments.indexOf("--stationary-test") >= 0 && backend.signedIn
        interval: 2500; repeat: true
        property int step: 0
        property string saved: ""
        function arg(n) { const a = Qt.application.arguments.find(x => x.startsWith("--stationary-" + n + "=")); return a ? a.slice(n.length + 14) : "" }
        onTriggered: {
            const st = step++
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile("/tmp/act/stationary-" + n + ".png"))
            const log = n => console.warn("STATIONARY", n, needSettings().stationaryForTest(""))
            if (st === 0) {
                saved = settingsBackend.setting("deviceHomeBuildingId")
                console.warn("STATIONARY saved before", JSON.stringify(saved))
                if (arg("saved")) settingsBackend.setSetting("deviceHomeBuildingId", arg("saved"))
                window.launchSettings("privacy_device_home_building_settings", arg("suggest") ? { suggestedBuildingId: arg("suggest") } : {})
            }
            else if (st === 3) { log("page"); shot("page") }
            else if (st === 4) needSettings().stationaryForTest("open")
            else if (st === 5) { log("list"); shot("list") }
            else if (st === 6 && arg("query")) needSettings().stationaryForTest("type:" + arg("query"))
            else if (st === 7 && arg("query")) { log("search"); shot("search") }
            else if (st === 8) { needSettings().stationaryForTest("close"); if (arg("pick")) console.warn("STATIONARY picked", needSettings().stationaryForTest("pick:" + arg("pick"))) }
            else if (st === 9) { log("chosen"); shot("chosen") }
            else if (st === 10) needSettings().stationaryForTest("open")
            else if (st === 11) { log("chosen-list"); shot("chosen-list"); needSettings().stationaryForTest("close") }
            else if (st === 12) needSettings().stationaryForTest("delete")
            else if (st === 13) { log("deleted"); shot("deleted") }
            else if (st === 14) {
                settingsBackend.setSetting("deviceHomeBuildingId", saved)
                console.warn("STATIONARY restored", JSON.stringify(settingsBackend.setting("deviceHomeBuildingId")))
                Qt.quit()
            }
        }
    }
    ]
}
