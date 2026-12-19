// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --loop-access-test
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

    // --loop-access-test=<Loop file link> with --shots=<dir>: See who has
    // access's popover for that Loop page or component (LOOPACCESS lines,
    // loop-access.png); --theme= for the dark or high-contrast picture.
    Loader {
        active: Qt.application.arguments.some(a => a.startsWith("--loop-access-test=")) && backend.signedIn
        // (In the window: the popover opens over it.)
        parent: window.contentItem
        sourceComponent: Item {
            LoopAccessPopover { id: testAccess }
            // Where a page's header button would be (top right).
            Item { id: testAccessAnchor; parent: window.contentItem; x: window.contentItem.width - 60; y: 120; width: 32; height: 32 }
            Timer {
                running: true; interval: 3000; repeat: true
                property int step: 0
                onTriggered: {
                    const arg = k => (Qt.application.arguments.find(a => a.startsWith(k + "=")) || "").slice(k.length + 1)
                    const dir = (arg("--shots") || "/tmp/act") + "/"
                    const st = step++
                    if (st === 1) testAccess.openFor(testAccessAnchor, decodeURIComponent(arg("--loop-access-test")))
                    else if (st === 4) { console.warn("LOOPACCESS", JSON.stringify(testAccess.access)); window.contentItem.grabToImage(r => r.saveToFile(dir + "loop-access.png")) }
                    else if (st === 6) Qt.quit()
                }
            }
        }
    }
    ]
}
