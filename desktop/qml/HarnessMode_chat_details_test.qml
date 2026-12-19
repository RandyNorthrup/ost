// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --chat-details-test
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

    // --chat-details-test[=<chat name>] (TASK-0611/0612): opens the chat
    // (default "OST TEST 0611 picture"), its details pane ("In this chat")
    // and, in a group chat, the group picture dialog; logs CHAT-DETAILS
    // <what> and captures chat-details-<what>.png next to the shot path.
    // Nothing is changed.
    Timer {
        readonly property var args: Qt.application.arguments
        running: args.some(a => a.startsWith("--chat-details-test")) && backend.signedIn && chatList.chats.length > 1
        interval: 2000; repeat: true
        property int step: 0
        onTriggered: {
            const want = (args.find(a => a.startsWith("--chat-details-test=")) || "--chat-details-test=OST TEST 0611 picture").slice(20)
            const cap = (tag, then) => { if (!window.shotPath) { if (then) then(); return } window.contentItem.grabToImage(r => { r.saveToFile(window.shotPath.replace(".png", "-chat-details-" + tag + ".png")); if (then) then() }) }
            const log = (tag, x) => console.warn("CHAT-DETAILS", tag, JSON.stringify(x))
            if (step === 0) {
                const c = chatList.chats.find(x => x.name === want)
                if (!c) { log("no chat", want); Qt.quit(); return }
                chatBackend.selectChat(c.id, c.name)
            } else if (step === 2) {
                conversation.detailsPaneOpen = true
            } else if (step === 3) {
                log("pane", { open: conversation.detailsPaneOpen, people: conversation.detailsMembers().length, pinned: conversation.detailsPinned().length, files: conversation.detailsFiles().length })
                cap("pane", () => conversation.toggleFind())
            } else if (step === 4) {
                log("find", { details: conversation.detailsPaneOpen, finding: conversation.finding })
                conversation.finding = false
                conversation.detailsPaneOpen = false
                if (conversation.isGroup) conversation.openGroupPictureForTest()
            } else if (step === 5) {
                cap("picture")
                log("picture", { group: conversation.isGroup, custom: chatBackend.hasGroupPicture(chatBackend.currentChatId) })
            } else if (step === 6) {
                conversation.openGroupPictureEmojiForTest()
            } else if (step === 7) {
                cap("picture-emoji", () => { conversation.closeGroupPictureForTest(); Qt.quit() })
            }
            step++
        }
    }
    ]
}
