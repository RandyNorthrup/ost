// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --new-chat-compose-test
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

    // --new-chat-compose-test with --shots=<dir> --new-chat-to=<name>[,<name>…]
    // [--new-chat-name=<group name>] [--new-chat-text=<text>]
    // [--new-chat-file=<path>] [--new-chat-urgent] [--new-chat-send]:
    // the new chat form's compose box as a conversation's: the people
    // picked from Teams' suggestions (or its search), bold + italic text,
    // a file from this device, "+" (Teams' short list) and Set delivery
    // options ▸ Important (or Urgent), then, only with --new-chat-send,
    // Send: the chat is made and the message goes from its compose box.
    // NEWCHATSEND lines; newchat-compose-*.png.
    Timer {
        running: Qt.application.arguments.indexOf("--new-chat-compose-test") >= 0 && backend.signedIn
        interval: 2500; repeat: true
        property int step: 0
        property var want: []
        onTriggered: {
            const st = step++
            const arg = k => { var a = Qt.application.arguments.find(a => a.startsWith(k + "=")); return a ? a.slice(k.length + 1) : "" }
            const dir = (arg("--shots") || "/tmp/act") + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + "newchat-compose-" + n + ".png"))
            const box = needNewChat().composeBox()
            if (st === 0) { want = arg("--new-chat-to").split(",").filter(s => s); rail.current = "chat"; window.composing = true }
            else if (st === 2 || st === 4 || st === 6) {
                // Pick each from the suggestions; search for the rest.
                for (const n of want.slice()) {
                    const s = needNewChat().suggestions.find(x => x.name === n)
                    if (s) { needNewChat().pick(s); want = want.filter(w => w !== n) }
                }
                if (want.length) { needNewChat().search(want[0]); needNewChat().setFieldForTest(want[0]) }
                console.warn("NEWCHATSEND picked", JSON.stringify(needNewChat().picked), "left", JSON.stringify(want))
            }
            else if (st === 7) {
                if (want.length) { console.warn("NEWCHATSEND couldn't find", JSON.stringify(want)); Qt.quit(); return }
                needNewChat().setFieldForTest("")
                const name = arg("--new-chat-name")
                if (name) { needNewChat().naming = true; needNewChat().nameText = name }
                const text = arg("--new-chat-text") || "OST new chat compose test"
                box.setHtml("<b>" + text + "</b> <i>formatted from the new chat form</i>")
                const f = arg("--new-chat-file")
                if (f) needNewChat().attachForTest([f])
                needNewChat().plusForTest()
            }
            else if (st === 8) shot("plus")
            else if (st === 9) {
                box.closePlusForTest()
                box.importance = Qt.application.arguments.indexOf("--new-chat-urgent") >= 0 ? "urgent" : "high"
                console.warn("NEWCHATSEND message", needNewChat().message())
            }
            else if (st === 10) shot("ready")
            else if (st === 11) {
                if (Qt.application.arguments.indexOf("--new-chat-send") < 0) { window.composing = false; console.warn("NEWCHATSEND not sent"); Qt.quit(); return }
                box.trySubmit()
                console.warn("NEWCHATSEND sent", "composing", window.composing)
            }
            else if (st === 16) {
                const last = conversation.messages.slice(-2).map(m => ({ id: m.id, text: (m.text || "").slice(0, 80), html: (m.html || "").slice(0, 200), files: (m.files || []).map(f => f.name), importance: m.importance || "" }))
                console.warn("NEWCHATSEND chat", chatBackend.currentChatId, chatBackend.currentChatName, JSON.stringify(last))
                shot("sent")
            }
            else if (st === 17) Qt.quit()
        }
    }
    ]
}
