// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --agent-add-test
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

    // --agent-add-test=<app name> with --open-chat=<id> --shots=<dir>: open
    // the agent Store, open that app's details from it and press Add, as a
    // user would; logs the result and quits.
    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--agent-add-test=")) && backend.signedIn
        interval: 2500; repeat: true
        property int step: 0
        onTriggered: {
            const id = (Qt.application.arguments.find(a => a.startsWith("--open-chat=")) || "").slice(12)
            const name = (Qt.application.arguments.find(a => a.startsWith("--agent-add-test=")) || "").slice(17)
            const dir = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=.").slice(8) + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + "agentadd-" + n + ".png"))
            if (chatBackend.currentChatId !== id) { chatBackend.selectChat(id, (chatList.chats.find(c => c.id === id) || { name: "OST agent test" }).name); return }
            const s = agentStore.store
            if (step === 0) agentStore.show(id, conversation.isChannel)
            else if (step < 12 && (!s || s.loading)) { step++; return }
            else if (step < 13) {
                let app = null
                for (const c of (s.collections || [])) for (const a of c.apps) if (!app && a.name === name) app = a
                console.warn("AGENTADD found", JSON.stringify(app ? { id: app.id, name: app.name } : null))
                if (!app) { Qt.quit(); return }
                agentStore.openApp(app.id); step = 13; return
            }
            else if (step === 15) shot("details")
            else if (step === 16) needAppDetails().addOrOpen()
            else if (step === 20) { console.warn("AGENTADD result", appHostBackend.appAddedJson); shot("after") }
            else if (step === 21) { aboutBot.close(); Qt.quit() }
            step++
        }
    }
    ]
}
