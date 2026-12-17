// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --recorder-edit-test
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

    // --recorder-edit-test: in the OST Test 2 chat, Record audio (silently),
    // then the review's editing: Split, Trim, Record more, Rearrange and
    // Music; --recorder-edit-send=<text> then continues and sends the
    // rendered clip. Logs RECEDIT lines.
    Timer {
        running: Qt.application.arguments.indexOf("--recorder-edit-test") >= 0 && chatList.chats.length > 1
        interval: 1500; repeat: true
        property int step: 0
        property int waited: 0
        property var rec: null
        onTriggered: {
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            const log = (...a) => console.warn("RECEDIT", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const sendArg = Qt.application.arguments.find(a => a.startsWith("--recorder-edit-send="))
            switch (step) {
            case 0: { const c = chatList.chats.find(x => x.name === "OST Test 2"); if (!c) { log("no chat"); Qt.quit(); return } chatBackend.selectChat(c.id, c.name); break }
            case 2: rec = conversation.clipRecorderForTest(); rec.testSilent = true; rec.openFor(chatBackend.currentChatId); rec.cameraOn = false; break
            case 4: rec.startRecording(); break
            case 10: rec.stopAndReview(); break
            case 12: log("review", rec.editForTest()); cap("review"); break
            case 13: rec.seekForTest(4000); break
            case 14: log("canSplit", rec.editForTest().canSplit); rec.splitAtPlayhead(); break
            case 15: log("split", rec.editForTest()); cap("split"); break
            case 16: rec.selected = 0; rec.trimForTest(1000, 3000); break
            case 17: cap("trim"); break
            case 18: rec.confirmTrimForTest(); log("trimmed", rec.editForTest()); rec.stage = "setup"; break
            case 19: rec.startRecording(); break
            case 23: rec.stopAndReview(); break
            case 25: log("more", rec.editForTest()); cap("more"); rec.selected = 2; rec.moveSelected(-1); break
            case 26: log("rearranged", rec.editForTest()); rec.musicPanelForTest(true); break
            case 27: cap("music"); break
            case 28: rec.pickSongForTest(0, 0); break
            case 29: log("player", rec.playerForTest()); break
            case 30: log("music", rec.editForTest().music); log("player", rec.playerForTest()); cap("withmusic"); break
            case 31:
                if (!sendArg) { step = 99; return }
                rec.continueForTest(); break
            case 32: {
                const c = conversation.composeForTest().videoClip
                log("compose", c ? { rendering: c.rendering, uploading: c.uploading, path: c.path, id: c.id, error: c.error } : null)
                if (!c || !c.id) { if (c && c.error) { log("failed", c.error); Qt.quit(); return } if (waited++ < 60) return; log("timeout"); Qt.quit(); return }
                cap("stored")
                conversation.insertTextForTest(decodeURIComponent(sendArg.slice(sendArg.indexOf("=") + 1)))
                break
            }
            case 33: conversation.sendForTest(); break
            case 37: { const m = conversation.messages.filter(m => (m.videos || []).length > 0).pop(); log("sent", m ? { text: m.text, videos: m.videos } : null); cap("sent"); break }
            case 39: Qt.quit(); return
            case 100: rec.confirmClose = true; break
            case 101: Qt.quit(); return
            }
            step++
        }
    }
    ]
}
