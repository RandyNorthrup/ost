// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --search-communities-test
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

    // --search-communities-test[=<words>]: the results page's Communities
    // tab (Viva Engage's CommunitySearchTeams); logs SEARCH-COMMUNITIES.
    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--search-communities-test")) && chatList.chats.length > 1
        interval: 3500; repeat: true
        property int step: 0
        onTriggered: {
            const arg = (Qt.application.arguments.find(a => a.startsWith("--search-communities-test=")) || "").slice(26) || "OST"
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            if (step === 0) window.openSearch(arg)
            else if (step === 2) needSearch().setTab("communities")
            else if (step === 4) { const p = needSearch().page; console.warn("SEARCH-COMMUNITIES", JSON.stringify({ rows: needSearch().rowsForTest().map(r => r.t), error: needSearch().result ? needSearch().result.error : null, n: p ? (p.communities || []).length : null, tabs: needSearch().shownTabs })); cap("sp-communities") }
            else if (step === 5) Qt.quit()
            step++
        }
    }
    ]
}
