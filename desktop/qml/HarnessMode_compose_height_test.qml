// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --compose-height-test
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

    // --compose-height-test: in the test group chat, 30 lines in the compose box
    // (Teams' box stops at its 270 px editor and scrolls); COMPOSEHEIGHT
    // line with the box's and the text's heights, compose-height.png; the
    // box is cleared again.
    Timer {
        running: Qt.application.arguments.indexOf("--compose-height-test") >= 0 && backend.signedIn && harness.testGroupChat() !== null
        interval: 2000; repeat: true
        property int step: 0
        onTriggered: {
            const c = conversation.composeForTest()
            switch (step) {
            case 0: { const ch = harness.testGroupChat(); if (!ch) { harness.stopNoTestChat(); return } chatBackend.selectChat(ch.id, ch.name); break }
            case 2: { let t = ""; for (let i = 1; i <= 30; i++) t += (i > 1 ? "<br>" : "") + "OST_TEST_203_line_" + i; c.focusEditor(); c.insertText(t); break }
            case 3: {
                const p = c.mapToItem(window.contentItem, 0, 0)
                console.warn("COMPOSEHEIGHT", JSON.stringify({ box: { x: p.x, y: p.y, w: c.width, h: c.height }, window: [window.width, window.height] }))
                window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-compose-height.png")))
                break
            }
            case 4: c.clear(); chatBackend.setDraft(chatBackend.currentChatId, ""); break
            case 5: Qt.quit(); return
            }
            step++
        }
    }
    ]
}
