// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --presend-test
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

    // --presend-test[=<chat name>] with --shots=<dir>: Teams' pre-send
    // checks in that chat (default OST Test 2): each case is put in the
    // compose box and Send pressed with the box in dry-run, so nothing can
    // go; logs PRESEND <case> <banner> <text kept> and captures
    // presend-<case>.png while the banner shows.
    Timer {
        readonly property var args: Qt.application.arguments
        running: args.some(a => a.startsWith("--presend-test")) && backend.signedIn && chatList.chats.length > 1
        interval: 1500; repeat: true
        property int step: 0
        property var chat: null
        onTriggered: {
            const dir = (args.find(a => a.startsWith("--shots=")) || "--shots=/tmp/presend").slice(8) + "/"
            const want = (args.find(a => a.startsWith("--presend-test=")) || "--presend-test=OST Test 2").slice(15)
            const c = conversation.composeForTest()
            const cases = [
                ["empty", () => {}],
                // (insert() reads HTML, which drops plain spaces.)
                ["spaces", () => c.editor.insert(0, "&nbsp; &nbsp;")],
                ["too-large", () => c.insertText("OST presend " + "x".repeat(91000))],
                ["schedule-past", () => { c.insertText("OST presend past"); c.scheduleAt = Date.now() - 60000 }],
                ["clip-uploading", () => { c.insertText("OST presend clip"); c.videoClip = { uploading: true, path: "", thumb: "", width: 1280, height: 720, duration: 3 } }],
                ["bot-mention", () => { c.sendTo = "channel"; c.insertText("OST presend "); c.editor.insert(c.editor.cursorPosition, '<a href="mention:28:00000000-0000-0000-0000-000000000000">Bot</a>&nbsp;') }],
                ["fine", () => c.insertText("OST presend fine")]
            ]
            if (step === 0) {
                chat = chatList.chats.find(x => x.name === want) || null
                if (!chat) { console.warn("PRESEND no chat", want); Qt.quit(); return }
                chatBackend.selectChat(chat.id, chat.name)
                step = 1; return
            }
            const i = Math.floor((step - 1) / 2)
            if (i >= cases.length) {
                c.dryRun = false; c.clear(); c.scheduleAt = 0; c.videoClip = null; c.sendTo = ""
                chatBackend.setDraft(chat.id, ""); Qt.quit(); return
            }
            if ((step - 1) % 2 === 0) {
                c.dryRun = true; c.clear(); c.scheduleAt = 0; c.videoClip = null; c.sendTo = ""; c.bannerText = ""
                cases[i][1]()
                c.trySubmit()
                console.warn("PRESEND", cases[i][0], JSON.stringify(c.bannerText), "kept", c.plainText().length)
                window.contentItem.grabToImage(r => r.saveToFile(dir + "presend-" + cases[i][0] + ".png"))
            }
            step++
        }
    }
    ]
}
