// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --help-test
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

    // --help-test: Help (F1): home, its lower half, a category, an article,
    // a search, and the Help app in place; captures each.
    Timer {
        running: Qt.application.arguments.indexOf("--help-test") >= 0 && chatList.chats.length > 1
        interval: 1500
        property int step: 0
        property var hw: null
        repeat: true
        onTriggered: {
            const cap = (item, tag) => item.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            if (step === 0) hw = window.openHelp()
            else if (step === 2) { cap(hw.contentItem, "help-home"); console.warn("HELP library", JSON.stringify(hw.viewForTest().library.map(c => [c.title, c.articles.length]))) }
            else if (step === 3) { const f = hw.viewForTest().children.find(c => c.contentY !== undefined); if (f) f.contentY = 620 }
            else if (step === 4) cap(hw.contentItem, "help-home2")
            else if (step === 5) hw.viewForTest().openForTest({ page: "category", id: "chat" })
            else if (step === 6) cap(hw.contentItem, "help-category")
            else if (step === 7) hw.viewForTest().openForTest({ page: "article", id: "chat/find-in-a-chat" })
            else if (step === 8) cap(hw.contentItem, "help-article")
            else if (step === 9) hw.viewForTest().openForTest({ page: "search", q: "share screen" })
            else if (step === 10) { cap(hw.contentItem, "help-search"); console.warn("HELP search", JSON.stringify(hw.viewForTest().results.map(a => a.title))) }
            else if (step === 11) { hw.close(); rail.openApp("help") }
            else if (step === 13) cap(window.contentItem, "help-app")
            else if (step === 14) Qt.quit()
            step++
        }
    }
    ]
}
