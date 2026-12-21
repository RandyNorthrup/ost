// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --search-steps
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

    // --search-steps=<step>|<step>|…: drive the search box (TitleBar.
    // searchStepForTest: focus, type:<text>, pill:<label>, pick:<n>,
    // hover:<n>, action:<n>:<act>, tab, enter, esc, backspace, goto, down;
    // shot:<name> saves the window as <png>-<name>.png), one step every
    // 3.5 s, logging SEARCHSTATE after each (TASK-0371).
    Timer {
        readonly property string arg: Qt.application.arguments.find(a => a.startsWith("--search-steps=")) || ""
        readonly property var steps: arg ? decodeURIComponent(arg.slice(15)).split("|") : []
        running: arg !== "" && backend.signedIn && chatList.chats.length > 1
        interval: 3500; repeat: true
        property int n: 0
        onTriggered: {
            if (n > 0) console.warn("SEARCHSTATE", steps[n - 1], titleBar.searchStateForTest(), rail.current, chatBackend.currentChatId, "windows=" + Object.keys(window.chatWindows || {}).join(","), needSearch().visible ? needSearch().query + " / " + needSearch().tab + " / " + JSON.stringify(needSearch().filters()) : "")
            if (n >= steps.length) { stop(); Qt.quit(); return }
            const st = steps[n++]
            if (st.indexOf("shot:") === 0) window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + st.slice(5) + ".png")))
            else titleBar.searchStepForTest(st)
        }
    }
    ]
}
