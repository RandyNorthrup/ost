// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --video-filters-test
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

    // --video-filters-test: Teams' Filters (its Custom Filters app, hosted
    // by VideoFilterHost) in a Meet now's pre-join (never joined): the
    // camera on, the Sweet style, then the Crystal frame, then None. Logs
    // VFILTER lines.
    Timer {
        running: Qt.application.arguments.indexOf("--video-filters-test") >= 0 && backend.signedIn
        interval: 2000; repeat: true
        property int step: 0
        property string before: ""
        onTriggered: {
            const cap = tag => needPreJoin().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            const log = (...a) => console.warn("VFILTER", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const fx = videoEffects
            const pick = name => (fx.filters.filters || []).find(f => f.name === name)
            switch (step) {
            case 0: before = fx.filter; fx.setFilter(""); fx.setBackground("none"); needPreJoin().openMeetNow("", "OST filters test"); break
            case 1: needPreJoin().cameraOn = true; needPreJoin().effectsOpen = true; fx.load(); break
            case 3: log("filters", (fx.filters.filters || []).length, fx.filters.url, fx.quickFilters.map(f => f.name)); cap("none"); break
            case 4: fx.setFilter(pick("Sweet").id); break
            case 9: videoFilterHost.probe(3); break
            case 12: log("host ready", videoFilterHost.ready); cap("sweet"); break
            case 13: fx.setFilter(pick("Crystal").id); break
            case 17: log("host ready", videoFilterHost.ready); cap("crystal"); break
            case 18: needPreJoin().effectsPaneOpen = true; break
            case 19: cap("pane"); break
            case 20: needPreJoin().effectsPaneOpen = false; fx.setFilter(""); break
            case 21: cap("nofilter"); break
            case 22: needPreJoin().cameraOn = false; needPreJoin().cancel(); fx.setFilter(before); break
            case 23: log("done"); Qt.quit(); return
            }
            step++
        }
    }
    ]
}
