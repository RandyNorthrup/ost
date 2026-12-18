// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --cards-test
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

    // --cards-test: every Settings page's cards as CARDS lines (geometry
    // compared with Teams'). Changes nothing.
    Timer {
        running: Qt.application.arguments.some(a => a === "--cards-test" || a.startsWith("--cards-test=")) && backend.signedIn && backend.orgName.length > 0
        interval: 1500; repeat: true
        property int step: 0
        // (Settings is made once the run starts.)
        readonly property var keys: running ? needSettings().pages.map(p => p.key).concat(["about"]) : []
        onTriggered: {
            const i = Math.floor(step / 2)
            if (i >= keys.length) {
                // General again, its Editor card once its options load.
                if (step === 2 * keys.length) needSettings().pageForTest("general")
                else if (step === 2 * keys.length + 6) { console.warn("CARDS general-late", JSON.stringify(needSettings().cardsForTest())); needSettings().scrollToForTest(1700); }
                else if (step === 2 * keys.length + 7) window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-editor.png")))
                else if (step > 2 * keys.length + 8) { Qt.quit(); return }
                step++; return
            }
            if (step % 2 === 0) { rail.current = "settings"; needSettings().pageForTest(keys[i]) }
            else {
                console.warn("CARDS", keys[i], JSON.stringify(needSettings().cardsForTest()))
                // --cards-test=<title>: that card's rows too.
                const rows = (Qt.application.arguments.find(a => a.startsWith("--cards-test=")) || "").slice(13)
                if (rows) console.warn("CARDROWS", keys[i], JSON.stringify(needSettings().cardRowsForTest(rows)))
            }
            step++
        }
    }
    ]
}
