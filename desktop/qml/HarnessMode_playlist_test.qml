// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --playlist-test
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

    // --playlist-test (TASK-0123): Add to playlist on "OST TEST 123
    // clip.mp4": the menu, the picker's My lists (and Recent lists,
    // Favorites), New playlist's form; --playlist-add=<playlist> picks it and
    // adds the clip (Done). PLAYLIST lines; pictures playlist-*.png.
    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--playlist-test")) && backend.signedIn
        interval: 1500; repeat: true
        property int step: 0
        property int wait: 0
        onTriggered: {
            const shots = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=/tmp").slice(8)
            const cap = t => window.contentItem.grabToImage(r => r.saveToFile(shots + "/playlist-" + t + ".png"))
            const add = (Qt.application.arguments.find(a => a.startsWith("--playlist-add=")) || "").slice(15)
            const d = needOneDrive().driveData, fa = needOneDrive().fileActions
            const it = (d.items || []).find(i => i.name === "OST TEST 123 clip.mp4")
            const pk = fa.playlistsForTest()
            const log = (t, x) => console.warn("PLAYLIST", t, JSON.stringify(x === undefined ? pk.stateForTest() : x))
            if (step === 0) { rail.current = "onedrive"; needOneDrive().open("myfiles") }
            else if (step === 2 && !it) { if (++wait < 20) return; log("missing", (d.items || []).map(i => i.name)); Qt.quit(); return }
            else if (step === 2) { wait = 0; log("menu", fa.menuForTest(it)); fa.popupForTest(it) }
            else if (step === 3) { cap("menu"); fa.closeAllForTest(); fa.actForTest(it, "Add to playlist") }
            else if (step === 4) { if (pk.stateForTest().loading && ++wait < 30) return; wait = 0; log("my lists"); cap("my-lists") }
            else if (step === 5) pk.load("recent")
            else if (step === 6) { if (pk.stateForTest().loading && ++wait < 30) return; wait = 0; log("recent"); cap("recent") }
            else if (step === 7) pk.load("favorites")
            else if (step === 8) { log("favorites"); cap("favorites"); pk.load("mine") }
            else if (step === 9) { if (pk.stateForTest().loading && ++wait < 30) return; wait = 0; pk.newForTest("Playlist") }
            else if (step === 10) { log("new"); cap("new") }
            else if (step === 11) { pk.close(); if (!add) { Qt.quit(); return } fa.actForTest(it, "Add to playlist") }
            else if (step === 12) { if (pk.stateForTest().loading && ++wait < 30) return; wait = 0; log("pick " + add, pk.pickForTest(add)); cap("picked") }
            else if (step === 13) pk.done()
            else if (step === 14) { log("adding", fa.stateForTest()); cap("adding") }
            else if (step === 15) { if (fa.stateForTest().toast.indexOf("Adding") === 0 && ++wait < 30) return; log("added", fa.stateForTest()); cap("added") }
            else if (step === 16) Qt.quit()
            step++
        }
    }
    ]
}
