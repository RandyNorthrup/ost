// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --activity-newest-test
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

    // --activity-newest-test: Activity opens its newest item each time
    // (TASK-0401): NEWEST lines (the open item against the feed's top),
    // after another item was opened and Chat visited in between; the reply
    // items' titles and deleted previews. Pictures -open, -again. Opening
    // items marks them read, as in Teams.
    Timer {
        running: Qt.application.arguments.indexOf("--activity-newest-test") >= 0 && backend.signedIn && chatBackend.activityJson.length > 2
        interval: 2500; repeat: true
        property int step: 0
        function shot(n) { window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + n + ".png"))) }
        function report(tag) {
            const s = activityView.shown
            console.warn("NEWEST", tag, "open", JSON.stringify(activityView.selectedId), "top", JSON.stringify(s.length ? s[0].id : ""), "title", JSON.stringify(s.length ? s[0].title : ""), "chat", JSON.stringify(chatBackend.currentChatId), "calls", window.activityCalls)
        }
        onTriggered: {
            if (step === 0) rail.current = "activity"
            else if (step === 1) {
                report("first")
                for (const it of activityView.items.filter(i => i.kind === "reply")) console.warn("NEWEST reply", JSON.stringify(it.title), JSON.stringify(it.preview), "deleted", it.deleted)
                shot("open")
            } else if (step === 2) { const s = activityView.shown; if (s.length > 2) activityView.openItem(s[2]); report("picked-third") }
            else if (step === 3) rail.current = "chat"
            else if (step === 4) rail.current = "activity"
            else if (step === 5) { report("again"); shot("again") }
            else Qt.quit()
            step++
        }
    }
    ]
}
