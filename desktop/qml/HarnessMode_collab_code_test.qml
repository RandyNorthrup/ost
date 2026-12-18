// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --collab-code-test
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

    // --collab-code-test (TASK-0617): in your own chat, types a code block
    // ("```" then "let x = 1;"), picks Make this collaborative and waits for
    // the Loop code block (made in your chat files) and Loop's answer
    // (LOOPHOST compose codeInserted), logging COLLAB <what> and capturing
    // collab-<what>.png next to the shot path; then discards it, which
    // deletes its file, as Teams' Discard.
    Timer {
        running: Qt.application.arguments.indexOf("--collab-code-test") >= 0 && backend.signedIn && chatList.chats.length > 1
        interval: 2000; repeat: true
        property int step: 0
        property int waited: 0
        onTriggered: {
            const c = conversation.composeForTest()
            const log = (tag, x) => console.warn("COLLAB", tag, JSON.stringify(x))
            const cap = tag => { if (window.shotPath) window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-collab-" + tag + ".png"))) }
            if (step === 0) {
                const self = chatList.chats.find(x => x.id === "48:notes")
                if (!self) { log("no chat", ""); Qt.quit(); return }
                chatBackend.selectChat(self.id, self.name)
            } else if (step === 2) {
                window.requestActivate(); c.clearForTest(); c.focusEditor(); draftTyper.typeText("```let x = 1;")
            } else if (step === 3) {
                log("before", c.collabForTest(false)); cap("before")
                log("started", c.collabForTest(true))
            } else if (step === 4) {
                const st = c.collabForTest(false)
                if ((st.pending || !st.itemId) && waited++ < 20) return
                log("after", st); cap("after")
            } else if (step === 5) {
                c.discardLoopForTest(); c.clearForTest()
            } else if (step === 7) {
                log("done", c.collabForTest(false)); Qt.quit()
            }
            step++
        }
    }
    ]
}
