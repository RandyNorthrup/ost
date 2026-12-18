// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --thread-attach-test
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

    // --thread-attach-test: OST Test Team > General's newest post in its
    // thread view: Attach there opens Teams' Attach popover (with Browse
    // Teams and Channels) and the cloud file picker. Nothing is sent. Logs
    // THREADATTACH lines; pictures thread-attach-*.png.
    Timer {
        running: Qt.application.arguments.indexOf("--thread-attach-test") >= 0 && backend.signedIn && !!chatBackend.teamsJson
        interval: 2000; repeat: true
        property int step: 0
        property var view: null
        onTriggered: {
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-thread-attach-" + tag + ".png")))
            const log = (...a) => console.warn("THREADATTACH", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            switch (step) {
            case 0: {
                const team = JSON.parse(chatBackend.teamsJson).find(t => t.name === "OST Test Team")
                const ch = team ? team.channels.find(c => c.name === "General") : null
                if (!ch) return
                chatBackend.selectChat(ch.id, ch.name); break
            }
            case 3: {
                const post = (conversation.messages || []).filter(p => !p.deleted && p.kind !== "call").slice(-1)[0]
                log("post", post ? post.id : null)
                if (!post) { Qt.quit(); return }
                conversation.openPostView(post.id); break
            }
            case 5: { view = conversation.postViewForTest(); log("view", !!view); if (!view) { Qt.quit(); return } view.composeForTest().attachRequested(view.composeForTest().attachButton()); break }
            case 7: { const m = view.cloudAttachForTest().attachMenuNow(); log("menu", m.stateForTest()); cap("menu"); break }
            case 8: { const ca = view.cloudAttachForTest(); ca.closeMenu(); ca.cloudPickerNow().entry = "home"; ca.cloudPickerNow().open(); break }
            case 10: { const p = view.cloudAttachForTest().cloudPickerNow(); log("picker", p.stateForTest()); cap("picker"); p.close(); break }
            case 11: Qt.quit(); return
            }
            step++
        }
    }
    ]
}
