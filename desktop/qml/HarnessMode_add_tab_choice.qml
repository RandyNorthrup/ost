// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --add-tab-choice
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

    // --add-tab-choice=<newList|existingList|existingPage> with
    // --open-chat=<channel id> --shots=<dir>: a channel's "+" choice as
    // Teams: New list / Existing list add the Lists tab and open its page
    // (ADDTAB choice result, tabs, the page's host events after 20 s);
    // Existing page needs --add-tab-link=<Loop link>: the link looked up
    // (the card), then Confirm. --add-tab-remove removes the new tab.
    // Pictures add-tab-choice-*.png; quits (--add-tab-stay keeps it open).
    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--add-tab-choice=")) && backend.signedIn
        interval: 2500; repeat: true
        property int step: 0
        property string added: ""
        onTriggered: {
            const arg = k => (Qt.application.arguments.find(a => a.startsWith(k + "=")) || "").slice(k.length + 1)
            const has = k => Qt.application.arguments.indexOf(k) >= 0
            const id = arg("--open-chat"), which = arg("--add-tab-choice"), link = arg("--add-tab-link")
            const dir = (arg("--shots") || ".") + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + "add-tab-choice-" + n + ".png"))
            if (chatBackend.currentChatId !== id) {
                const ch = (chatBackend.teamsJson ? JSON.parse(chatBackend.teamsJson) : []).reduce((a, t) => a.concat(t.channels || []), []).find(c => c.id === id)
                chatBackend.selectChat(id, ch ? ch.name : ""); return
            }
            const dlg = conversation.existingPageDialogForTest()
            if (step === 1) { console.warn("ADDTAB choice tabs", JSON.stringify(conversation.tabNames)); conversation.addTabMenuForTest() }
            else if (step === 2) { shot("menu"); conversation.addTabMenuForTest().close(); conversation.addTabChoice(which) }
            else if (step === 3 && which === "existingPage") { shot("page-dialog"); dlg.fillForTest(link); dlg.next() }
            else if (step === 5 && which === "existingPage") { console.warn("ADDTAB choice page", dlg.stateForTest()); shot("page-card"); dlg.next() }
            else if (step === 8) {
                const r = JSON.parse(appHostBackend.channelTabResult || "{}")
                added = r.ok ? r.tab : ""
                console.warn("ADDTAB choice result", appHostBackend.channelTabResult)
                console.warn("ADDTAB choice tabs after", JSON.stringify(conversation.channelTabs.map(t => ({ id: t.id, name: t.name, kind: t.kind }))), "open", conversation.tab)
                shot("added")
            }
            else if (step === 16) { const h = conversation.hostedTabForTest(); console.warn("ADDTAB choice host", h ? h.hostStateForTest() : "none"); shot("page-20s") }
            else if (step === 17) { if (has("--add-tab-stay")) return; if (!has("--add-tab-remove") || !added) { Qt.quit(); return } const t = conversation.channelTabs.find(t => t.id === added); if (t) conversation.tabChangeForTest("remove", t.name, "") }
            else if (step === 20) { console.warn("ADDTAB choice removed", appHostBackend.channelTabResult, JSON.stringify(conversation.tabNames)); Qt.quit() }
            step++
        }
    }
    ]
}
