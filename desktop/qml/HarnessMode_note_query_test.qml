// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --note-query-test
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

    // --note-query-test (TASK-0437): in Set status message, types each of
    // --mention-queries=<q>|<q>... key by key (real key presses) and logs
    // after each key whether the @ list is open and its rows (NOTEQ
    // lines), to set beside Teams on winpc. Saves nothing. A "~" after a
    // key dismisses the list right after that key (as Escape does), while
    // its search is still on its way.
    Timer {
        running: Qt.application.arguments.indexOf("--note-query-test") >= 0 && backend.signedIn
        interval: 2500; repeat: true
        property int step: 0
        property int qi: 0
        property int ci: 0
        readonly property var queries: ((Qt.application.arguments.find(a => a.startsWith("--mention-queries=")) || "").slice(18)).split("|").filter(q => q)
        onTriggered: {
            if (step === 0) { titleBar.profilePageForTest("note"); step++; return }
            if (ci > 0) {
                console.warn("NOTEQ", JSON.stringify(queries[qi].slice(0, ci)), JSON.stringify(titleBar.notePickerForTest()))
                if (ci >= queries[qi].length) { qi++; ci = 0 }
            }
            if (qi >= queries.length) { titleBar.closeProfileForTest(); console.warn("NOTEQ done"); Qt.quit(); return }
            // (Each query starts in a fresh note: the page's start empties it.)
            if (ci === 0) titleBar.profilePageForTest("note")
            draftTyper.typeText(queries[qi][ci])
            ci++
            if (queries[qi][ci] === "~") { titleBar.noteDismissForTest(); ci++ }
        }
    }
    ]
}
