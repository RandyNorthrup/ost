// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --leave-test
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

    // --leave-test=<chat name> with --shots=<dir>: only for a test chat
    // whose name starts "OST TEST". Its list menu (with Leave), Teams'
    // "Leave this chat?", then Leave; logs whether the list still has it
    // (LEAVE lines; leave-*.png). With --leave-remove-others it first
    // removes everyone else (so nobody is left in the test chat).
    Timer {
        readonly property string target: (Qt.application.arguments.find(a => a.startsWith("--leave-test=")) || "").slice(13)
        running: target.length > 0 && backend.signedIn && chatList.chats.length > 0
        interval: 3000; repeat: true
        property int step: 0
        property var chat: null
        onTriggered: {
            const st = step++
            const dir = ((Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=/tmp/act").slice(8)) + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + "leave-" + n + ".png"))
            const log = (...a) => console.warn("LEAVE", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const others = () => (chatBackend.chatMembersJson ? JSON.parse(chatBackend.chatMembersJson) : []).filter(m => !m.me)
            if (st === 0) {
                chat = chatList.chats.find(c => c.name === target)
                if (!chat || !target.startsWith("OST TEST")) { log("no test chat", target); Qt.quit(); return }
                rail.current = "chat"; chatBackend.selectChat(chat.id, chat.name)
            }
            else if (st === 2) {
                log("members", JSON.stringify((chatBackend.chatMembersJson ? JSON.parse(chatBackend.chatMembersJson) : []).map(m => m.name)))
                if (Qt.application.arguments.indexOf("--leave-remove-others") >= 0) for (const m of others()) { log("remove", m.name); chatBackend.removeChatMember(chat.id, m.mri) }
            }
            else if (st === 5) { log("left with", JSON.stringify(others().map(m => m.name))); chatList.openRowMenuForTest(chat.id); const r = chatList.rowsForTest[chat.id]; log("menu", r ? JSON.stringify(r.menuItemsForTest().map(i => i.label || "-")) : "no row") }
            else if (st === 6) shot("menu")
            else if (st === 7) { chatList.closeRowMenuForTest(); const r = chatList.rowsForTest[chat.id]; if (r) r.leaveForTest().open() }
            else if (st === 8) shot("dialog")
            else if (st === 9) { const r = chatList.rowsForTest[chat.id]; if (r) { r.leaveForTest().close(); chatBackend.leaveChat(chat.id) } }
            else if (st === 12) { log("still listed", chatList.chats.some(c => c.id === chat.id), "open", chatBackend.currentChatName); shot("after") }
            else if (st === 13) Qt.quit()
        }
    }
    ]
}
