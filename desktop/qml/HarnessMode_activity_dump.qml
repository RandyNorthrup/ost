// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --activity-dump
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

    // --activity-dump [--shots=<dir>]: the Activity feed's items as shown
    // (title, place, preview, time), ACTIVITY lines; a picture of the view.
    Timer {
        running: Qt.application.arguments.indexOf("--activity-dump") >= 0 && backend.signedIn && !!chatBackend.activityJson
        interval: 4000; repeat: true
        property int step: 0
        onTriggered: {
            const dir = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=.").slice(8) + "/"
            switch (step) {
            case 0: rail.current = "activity"; break
            case 1:
                JSON.parse(chatBackend.activityJson).forEach((a, i) => console.warn("ACTIVITY", i, JSON.stringify({ kind: a.kind, title: a.title,
                    place: root.th.activityPlace(a.context) + (a.channel ? " > " + a.channel : ""), preview: (a.preview || "").slice(0, 60), time: a.time, unread: a.unread, icon: !!a.icon })))
                window.contentItem.grabToImage(r => r.saveToFile(dir + "activity.png"))
                break
            case 2: Qt.quit(); break
            }
            step++
        }
    }
    ]
}
