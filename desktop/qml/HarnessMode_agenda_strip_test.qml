// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --agenda-strip-test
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

    // --agenda-strip-test=<row width>[,<row width>…] (TASK-0247): no call;
    // the agenda timer's topics as a Facilitator agenda of
    // --agenda-strip-minutes=<m>,<m>… (default 2,2,1,23) 78 s in, at each
    // row width (Teams' rows measured on winpc: 871.4, 615.7, 1272.1):
    // AGENDASTRIP lines with each topic's label as drawn and its place,
    // pictures -agenda-strip-<width>.png.
    Loader {
        active: Qt.application.arguments.some(a => a.startsWith("--agenda-strip-test="))
        parent: window.contentItem
        sourceComponent: Window {
            id: stripWin
            readonly property var rowWidths: Qt.application.arguments.find(a => a.startsWith("--agenda-strip-test=")).slice(20).split(",").map(Number)
            readonly property var minutes: ((Qt.application.arguments.find(a => a.startsWith("--agenda-strip-minutes=")) || "--agenda-strip-minutes=2,2,1,23").slice(23)).split(",").map(Number)
            readonly property var titles: ["Budget review", "Permit timeline", "Volunteer plan", "Open discussion", "Topic 5", "Topic 6"]
            property int at: 0
            visible: true
            width: rowWidths[at] + 40; height: 60
            color: root.th.surface
            AgendaTimerRow {
                id: stripRow
                x: 20; y: 12; width: stripWin.rowWidths[stripWin.at]
                viewOnly: false
                lastEdit: Date.now()
                agenda: ({ state: "InProgress", remainingDuration: stripWin.minutes.reduce((a, m) => a + m, 0) * 60000 - 78000,
                           sections: stripWin.minutes.map((m, i) => ({ title: stripWin.titles[i] || ("Topic " + (i + 1)), originalDuration: m * 60000 })) })
            }
            Timer {
                interval: 1500; repeat: true; running: true
                property int step: 0
                onTriggered: {
                    if (step % 2 === 0) {
                        const places = stripRow.sections.map((s, i) => stripRow.xOf(i).toFixed(1) + "+" + stripRow.widthOf(i).toFixed(1))
                        console.warn("AGENDASTRIP", stripWin.rowWidths[stripWin.at], JSON.stringify(places), stripRow.labelsForTest())
                        const w = stripWin.rowWidths[stripWin.at]
                        stripWin.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-agenda-strip-" + w + ".png")))
                    } else if (stripWin.at + 1 < stripWin.rowWidths.length) stripWin.at++
                    else Qt.quit()
                    step++
                }
            }
        }
    }
    ]
}
