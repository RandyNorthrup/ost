// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --theme
//
// A test-harness mode (TASK-0675). Only test-harness builds have it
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
    property list<QtObject> timers: [

    // --theme=<mode>: a run's forced theme (Main.qml's Theme.forced) must be
    // one of Theme.qml's modes. Any other value drew Light without a word
    // (2026-12-22: a run given --theme=hc for High contrast showed Light),
    // so it is refused: "HARNESS: unknown --theme=<value> ..." and the run
    // quits with 2 before any mode reads anything.
    Timer {
        readonly property string given: (Qt.application.arguments.find(a => a.startsWith("--theme=")) || "").slice(8)
        readonly property var known: ["light", "dark", "highContrast", "classic", "system"]
        running: Qt.application.arguments.some(a => a.startsWith("--theme="))
        interval: 0
        onTriggered: {
            if (known.indexOf(given) >= 0) return
            console.error("HARNESS: unknown --theme=" + given + " (one of " + known.join(", ") + ")")
            Qt.exit(2)
        }
    }
    ]
}
