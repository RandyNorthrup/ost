// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --pin-org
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

    // --pin-org --shots=<dir> (TASK-0245 AC2): with another account on
    // this device, opens the hub's Account settings ▸ org ▸ Pin this org,
    // pins it: its own app bar tile above the hub's; opens the tile's
    // flyout and its Tenant settings, then the hub (now without it), and
    // unpins it again. PINORG lines; pictures po-*.png.
    Timer {
        running: Qt.application.arguments.indexOf("--pin-org") >= 0 && backend.signedIn && window.otherAccounts.length > 0
        interval: 2000; repeat: true
        property int step: 0
        onTriggered: {
            const dir = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=.").slice(8) + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + "po-" + n + ".png"))
            const log = tag => console.warn("PINORG", tag, JSON.stringify(mtmaHub.pinStateForTest()))
            switch (step) {
            // (each picture a step before the next change: grabs are async)
            case 1: mtmaHub.unpinAllForTest(); log("start"); mtmaHub.show(); break
            case 2: mtmaHub.orgMenuForTest(); break
            case 3: shot("menu"); break
            case 4: mtmaHub.closeMenusForTest(); mtmaHub.hide(); console.warn("PINORG pinned", mtmaHub.pinFirstForTest()); break
            case 5: log("pinned"); shot("tile"); break
            case 6: mtmaHub.orgFlyoutForTest(0); break
            case 7: log("org flyout"); shot("org-flyout"); break
            case 8: mtmaHub.tenantMenuForTest(); break
            case 9: shot("tenant-menu"); break
            case 10: mtmaHub.hide(); mtmaHub.show(); break
            case 11: log("hub without it"); shot("hub"); break
            // A second pinned org (Teams' most): the hub has nothing left
            // when there were two others.
            case 12: mtmaHub.hide(); console.warn("PINORG pinned", mtmaHub.pinFirstForTest()); mtmaHub.show(); break
            case 13: log("two pinned"); shot("hub-two-pinned"); break
            case 14: mtmaHub.hide(); if (Qt.application.arguments.indexOf("--keep-pin") < 0) mtmaHub.unpinAllForTest(); break
            case 15: log("unpinned"); shot("after"); break
            case 16: Qt.quit(); break
            }
            step++
        }
    }
    ]
}
