// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --edit-copilot-test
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

    // --edit-copilot-test (TASK-0260): Write with Copilot while editing a
    // sent message, in your own chat (OST Test 1 (You)): your newest
    // message's Edit, the edit box's tools, Write with Copilot's popover
    // over the edit box, Rewrite, Replace into the edit box, then Cancel;
    // nothing is saved. EDITCOPILOT lines; -edit-copilot.png.
    Timer {
        running: Qt.application.arguments.indexOf("--edit-copilot-test") >= 0 && backend.signedIn && chatList.chats.length > 0
        interval: 2000; repeat: true
        property int step: 0
        property int waited: 0
        property var target: null
        onTriggered: {
            const log = (...a) => console.warn("EDITCOPILOT", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const box = conversation.editBoxForTest()
            const pop = box ? box.copilotForTest() : null
            if (step === 0) {
                const c = chatList.chats.find(c => c.name === "OST Test 1 (You)") || chatList.chats.find(c => c.name.indexOf("(You)") >= 0)
                if (!c) { log("no self chat"); Qt.quit(); return }
                rail.current = "chat"; chatBackend.selectChat(c.id, c.name)
            } else if (step === 2) {
                target = (conversation.messages || []).filter(m => m.mine && m.kind === "message" && !m.deleted && (m.text || "").length > 0).pop() || null
                if (!target && waited++ < 10) return
                waited = 0
                if (!target) { log("no message of yours"); Qt.quit(); return }
                log("message", target.id, target.text)
                conversation.jumpToMessage(target.id)
                conversation.startEdit(target)
            } else if (step === 3) {
                if (!box) { log("no edit box"); Qt.quit(); return }
                log("edit tools", box.toolModel.map(t => t.id), "end", box.endModel.map(t => t.id))
                box.openCopilot(null)
            } else if (step === 4) {
                const b = box.mapToItem(window.contentItem, 0, 0)
                const st = pop.stateForTest()
                const p = pop.contentItem.mapToItem(window.contentItem, 0, 0)
                log("popover", { opened: pop.opened, x: p.x, y: p.y, w: st.w, h: st.h, empty: st.empty }, "edit box", { x: b.x, y: b.y, w: box.width, h: box.height })
                window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-edit-copilot.png")))
                pop.actForTest("rewrite")
            } else if (step === 5) {
                const st = pop.stateForTest()
                const a = st.answers[st.index] || {}
                if (!a.done && !a.error && waited++ < 30) return
                waited = 0
                log("answer", a.label, a.error || "", a.text)
                window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-edit-copilot-answer.png")))
                pop.actForTest("replace")
            } else if (step === 6) {
                log("edit box after Replace", box.plainText(), "popover open", pop.opened)
                box.cancelled()
            } else if (step === 7) {
                log("cancelled", "editing:", !!conversation.editBoxForTest(), "message now", ((conversation.messages || []).find(m => target && m.id === target.id) || {}).text)
                Qt.quit(); return
            }
            step++
        }
    }
    ]
}
