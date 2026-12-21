// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --rename-suggest-test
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

    // --rename-suggest-test[=<file in My files>]: Rename's Copilot Suggested
    // names on ost-share-test.txt (or the file named): the folded row,
    // opened (loading pills, then the names or OneDrive's message), Get new
    // suggestions, a name picked into the box; nothing is renamed (the
    // dialog is closed). Also checks a folder and an .mp4 get no row.
    // RENAMESUGG lines; pictures rename-suggest-*.png.
    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--rename-suggest-test")) && backend.signedIn
        interval: 1500; repeat: true
        property int step: 0
        property var it: null
        property int wait: 0
        onTriggered: {
            const shots = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=/tmp").slice(8)
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(shots + "/rename-suggest-" + tag + ".png"))
            const want = (Qt.application.arguments.find(a => a.startsWith("--rename-suggest-test=")) || "").slice(22) || "ost-share-test.txt"
            const fa = needOneDrive().fileActions
            const d = needOneDrive().driveData
            const find = n => (d.items || []).find(i => i.name === n)
            const log = (tag, x) => console.warn("RENAMESUGG", tag, JSON.stringify(x === undefined ? fa.renameSuggestionsForTest() : x))
            const st = fa.renameSuggestionsForTest()
            if (step === 0) { rail.current = "onedrive"; needOneDrive().open("myfiles") }
            else if (step === 2 && !(d.items || []).length) return
            else if (step === 2) {
                it = find(want)
                const folder = (d.items || []).find(i => i.is_folder)
                if (folder) { fa.renameOpenForTest(folder); log("folder " + folder.name) }
                if (!it) { log("missing", want); Qt.quit(); return }
            }
            else if (step === 3) { fa.closeAllForTest(); fa.renameOpenForTest({ name: "clip.mp4", is_folder: false, drive_id: it.drive_id, id: it.id }); log("mp4") }
            else if (step === 4) { fa.closeAllForTest(); fa.renameOpenForTest(it) }
            else if (step === 6) { log("folded"); cap("folded") }
            else if (step === 7) fa.renameToggleSuggestionsForTest()
            else if (step === 8) { log("asking"); cap("loading") }
            else if (step === 9) { if (st.loading && ++wait < 60) return; wait = 0; log("answer"); cap("answer") }
            else if (step === 10) { if (st.names.length >= 3) fa.renameResuggestForTest(); else step = 12 }
            else if (step === 11) { if (st.loading && ++wait < 60) return; wait = 0; log("again"); cap("again") }
            else if (step === 13) { fa.renamePickSuggestionForTest(0); log("picked") }
            else if (step === 14) { cap("picked"); fa.closeAllForTest() }
            else if (step === 15) { log("closed (not renamed)", !!find(want)); Qt.quit() }
            step++
        }
    }
    ]
}
