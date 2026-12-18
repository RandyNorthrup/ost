// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --teleprompter-test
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

    // --teleprompter-test: the recorder's Script (Teams' teleprompter): a
    // script typed in, then read (scrolling, the word marked), the scroll
    // speed and a larger font. Logs PROMPT lines.
    Timer {
        running: Qt.application.arguments.indexOf("--teleprompter-test") >= 0 && chatList.chats.length > 1
        interval: 1500; repeat: true
        property int step: 0
        property var rec: null
        onTriggered: {
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            const log = (...a) => console.warn("PROMPT", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const text = "Hello everyone, this is a short update on the OST project.\nWe finished the video clip recorder today, and the editing works as it does in Teams.\nNext we will build the effects."
            switch (step) {
            case 0: { const c = chatList.chats.find(x => x.name === "OST Test 2"); chatBackend.selectChat(c.id, c.name); break }
            case 2: rec = conversation.clipRecorderForTest(); rec.testSilent = true; rec.openFor(chatBackend.currentChatId); rec.cameraOn = false; break
            case 3: log("open", rec.teleprompterForTest(true)); break
            case 4: cap("empty"); rec.teleprompterForTest(true, text); break
            case 5: cap("typed"); log("typed", rec.teleprompterForTest(true, undefined, true)); break
            case 8: log("playing", rec.teleprompterForTest(true)); cap("playing"); break
            case 9: log("paused", rec.teleprompterForTest(true, undefined, false)); break
            case 10: log("positions", rec.teleprompterSpeedForTest(true)); break
            case 11: cap("speed"); break
            case 12: rec.teleprompterSpeedForTest(false); rec.teleprompterFontForTest(2); break
            case 13: log("font", rec.teleprompterForTest(true)); cap("font"); break
            case 14: rec.teleprompterFontForTest(-2); rec.teleprompterForTest(false); break
            case 15: Qt.quit(); return
            }
            step++
        }
    }
    ]
}
