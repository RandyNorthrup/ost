// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --search-grid-test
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

    // --search-grid-test[=<words>]: Files in List view, then Grid view
    // (with its thumbnails), then a card's ··· menu; captures each and puts
    // the list back.
    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--search-grid-test")) && chatList.chats.length > 1
        interval: 3000
        property int step: 0
        repeat: true
        onTriggered: {
            const arg = (Qt.application.arguments.find(a => a.startsWith("--search-grid-test=")) || "").slice(19) || "OST"
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            const log = tag => console.warn("GRID", tag, needSearch().fileLayout, JSON.stringify(needSearch().rowsForTest().map(r => r.t)),
                                            JSON.stringify(needSearch().page && needSearch().page.files ? needSearch().page.files.hits.slice(0, 8).map(h => [h.file_name, h.file_action, h.file_by, h.file_when, needSearch().filePlace(h).join(" › ")]) : null))
            if (step === 0) { needSearch().setFileLayout("list"); window.openSearch(arg) }
            else if (step === 2) needSearch().setTab("files")
            else if (step === 4) { log("list"); cap("grid-list") }
            else if (step === 5) needSearch().setFileLayout("grid")
            else if (step === 9) { log("grid"); cap("grid-grid") }
            else if (step === 10) needSearch().openGridMenuForTest()
            else if (step === 11) cap("grid-menu")
            else if (step === 12) { needSearch().closeGridMenuForTest(); needSearch().setFileLayout("list") }
            else if (step === 13) Qt.quit()
            step++
        }
    }
    ]
}
