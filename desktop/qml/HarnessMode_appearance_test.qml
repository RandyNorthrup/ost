// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --appearance-test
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
    id: root
    /// The window's theme, typed: read it as root.th.<token> (TASK-0666).
    readonly property Theme th: theme
    property list<QtObject> timers: [

    // --appearance-test: Settings ▸ Appearance (Theme with "Always use dark
    // theme for calls and meetings", App bar), then app names in the rail,
    // auto collapse after picking an app, and a dark pre-join (Meet now,
    // never joined) in the Light theme. Settings are put back. Logs
    // APPEARANCE lines.
    Timer {
        running: Qt.application.arguments.indexOf("--appearance-test") >= 0 && backend.signedIn
        interval: 2000; repeat: true
        property int step: 0
        property var before: null
        onTriggered: {
            const log = (...a) => console.warn("APPEARANCE", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const cap = (tag, w) => (w || window).contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            switch (step) {
            case 0: before = [window.appBarNames, window.appBarAutoCollapse, window.darkCallSetting]; rail.current = "settings"; needSettings().pageForTest("appearance"); break
            case 2: cap("settings"); break
            case 3: window.appBarNames = true; rail.current = "chat"; break
            case 4: cap("names"); window.appBarAutoCollapse = true; break
            case 5: rail.pick("calendar"); break
            case 6: log("collapsed after pick", rail.collapsed); cap("collapsed"); rail.collapsed = false; rail.current = "chat"; window.appBarAutoCollapse = false; window.appBarNames = false; break
            case 7: window.darkCallSetting = true; log("light", !root.th.dark, "callsDark", window.callsDark); needPreJoin().openMeetNow("", "OST appearance test"); break
            case 10: cap("prejoin-dark", needPreJoin()); break
            case 11: needPreJoin().cancel(); window.appBarNames = before[0]; window.appBarAutoCollapse = before[1]; window.darkCallSetting = before[2]; before.push(settingsBackend.themeMode); settingsBackend.setSetting("theme", "classic"); break
            case 13: log("classic", root.th.classic, String(root.th.titleBar)); cap("classic"); break
            case 14: settingsBackend.setSetting("theme", before[3]); log("restored", before); break
            case 15: Qt.quit(); return
            }
            step++
        }
    }
    ]
}
