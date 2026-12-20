// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --notif-rows-test
//
// A test-harness mode (TASK-0670). Only test-harness builds have it
// (desktop/build.rs). HarnessTimers.qml makes it when the run has one of the
// flags above, in its own context: harness.<name>, HarnessTimers.qml's ids
// and Main.qml's (window, backend, ...) are in scope here as they were there.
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

    // --notif-rows-test [--notif-rows-sizes=<W>x<H>,...] [--shots=<dir>]:
    // Settings ▸ Notifications and activity at each size (default 800x600 (OST's least), 1000x800
    // and 1616x868, Teams' two reads): "NOTIFROWS <size> <json>" (every
    // shown dropdown's box and its label's in its card, SettingsView
    // notifRowsForTest), then the page scrolled 600 at a time, each view a
    // picture (notif-<size>-<n>.png) and an overlap scan (OVERLAP
    // notif-<size>-<n>-<theme>); "NOTIFROWS-DONE" and quit. Changes nothing.
    Timer {
        readonly property var args: Qt.application.arguments
        running: args.indexOf("--notif-rows-test") >= 0 && backend.signedIn
        interval: 1500; repeat: true
        readonly property var sizes: ((args.find(a => a.startsWith("--notif-rows-sizes=")) || "--notif-rows-sizes=800x600,1000x800,1616x868").slice(19)).split(",").filter(Boolean)
        readonly property string dir: (args.find(a => a.startsWith("--shots=")) || "--shots=.").slice(8) + "/"
        property string phase: "start"
        property int size: 0
        property int view: 0
        onTriggered: {
            const st = needSettings()
            if (phase === "start") { rail.current = "settings"; phase = "page" }
            else if (phase === "page") { st.pageForTest("notifications"); phase = "size" }
            else if (phase === "size") {
                if (size >= sizes.length) { console.warn("NOTIFROWS-DONE", sizes.length); stop(); Qt.quit(); return }
                harness.overlapCommand("size", sizes[size]); st.pageForTest("notifications"); view = 0; phase = "look"
            } else {
                if (view === 0) console.warn("NOTIFROWS", sizes[size], st.notifRowsForTest())
                const name = "notif-" + sizes[size] + "-" + view
                window.contentItem.grabToImage(r => r.saveToFile(dir + name + ".png"))
                harness.overlapScan(name + "-" + root.th.mode, {})
                const s = st.scrollStateForTest()
                if (s.y >= s.max - 0.5) { size++; phase = "size" } else { st.scrollByForTest(600); view++ }
            }
        }
    }
    ]
}
