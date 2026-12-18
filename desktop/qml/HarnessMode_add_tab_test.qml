// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --add-tab-test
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

    // --add-tab-test with --open-chat=<chat or channel id> --shots=<dir>:
    // Teams' Add a tab: the header, "+" (a channel's menu first, then Apps),
    // the picker (logs its grid and collections; See all), Website's
    // configuration (an invalid URL, then --add-tab-url=<url>, if given,
    // saved with --add-tab-name=<name>, posting unless --add-tab-nopost),
    // the header with the new tab and its menu; with --add-tab-remove the
    // tab is removed again. Captures add-tab-<step>.png and quits.
    Timer {
        running: Qt.application.arguments.indexOf("--add-tab-test") >= 0 && backend.signedIn
        interval: 2500; repeat: true
        property int step: 0
        property int saveWait: 0
        property bool appSaved: false
        property string added: ""
        onTriggered: {
            const arg = k => (Qt.application.arguments.find(a => a.startsWith(k + "=")) || "").slice(k.length + 1)
            const has = k => Qt.application.arguments.indexOf(k) >= 0
            const id = arg("--open-chat")
            const dir = (arg("--shots") || ".") + "/"
            const url = arg("--add-tab-url"), name = arg("--add-tab-name") || "Website"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + "add-tab-" + n + ".png"))
            if (chatBackend.currentChatId !== id) {
                const ch = (chatBackend.teamsJson ? JSON.parse(chatBackend.teamsJson) : []).reduce((a, t) => a.concat(t.channels || []), []).find(c => c.id === id)
                const cc = chatList.chats.find(c => c.id === id); chatBackend.selectChat(id, ch ? ch.name : (cc ? cc.name : "")); return
            }
            const s = tabPicker.store
            if (step === 0) { console.warn("ADDTAB tabs", JSON.stringify(conversation.tabNames), "meeting", chatBackend.chatMeetingJson); shot("header") }
            else if (step === 1) { if (conversation.isChannel) { conversation.addTabMenuForTest(); } else conversation.addTab() }
            else if (step === 2) { shot(conversation.isChannel ? "menu" : "picker-loading"); if (conversation.isChannel) { conversation.addTabMenuForTest().close(); tabPicker.showTabs(id, "channel", conversation.teamThread) } }
            else if (step > 2 && step < 14) {
                if ((!s || s.loading) && step < 13) { step++; return }
                console.warn("ADDTAB picker", JSON.stringify(s ? { grid: (s.installed || []).map(a => a.name), collections: (s.collections || []).map(x => x.title + " (" + x.apps.length + "): " + x.apps.slice(0, 3).map(a => a.name).join(", ")), error: s.error || "" } : null))
                shot("picker"); step = 14; return
            }
            else if (step === 15) tabPicker.gridAll = true
            else if (step === 16) shot("picker-all")
            else if (step === 17) {
                tabPicker.gridAll = false
                // --add-tab-app=<name>: that app's own configuration page
                // instead (in OST's TeamsJS host), logged and captured
                // after 20 s; nothing is saved.
                const want = arg("--add-tab-app")
                const web = (s && s.installed || []).find(a => want ? a.name === want : a.id === "com.microsoft.teamspace.tab.web")
                if (!web) { console.warn("ADDTAB no", want || "Website", "in the grid"); Qt.quit(); return }
                tabPicker.pickTabApp(web)
            }
            else if (step === 18) shot("config")
            else if (step === 26 && arg("--add-tab-app") && !appSaved) { console.warn("ADDTAB app config", tabConfig.stateForTest()); shot("config-app"); step++; return }
            // --add-tab-save: wait (up to 3 minutes) until the page reports
            // a valid setup (pick its item yourself, e.g. over the DevTools
            // port), then Save as Teams; then the result, the tabs and the
            // new tab as for a website (--add-tab-remove removes it).
            else if (step === 27 && arg("--add-tab-app") && has("--add-tab-save") && !appSaved) {
                if (!tabConfig.appValid && saveWait++ < 72) return
                console.warn("ADDTAB app save", tabConfig.stateForTest()); appSaved = true; if (has("--add-tab-nopost")) tabConfig.setPost(false); tabConfig.save(); step = 24; return
            }
            else if (step === 27 && arg("--add-tab-app") && !appSaved) { tabConfig.close(); Qt.quit(); return }
            else if (step > 18 && step < 26 && arg("--add-tab-app") && !appSaved) { step++; return }
            else if (step > 23 && step < 27 && appSaved) { if (tabConfig.saving && saveWait++ < 120) return; step = 27; return }
            else if (step === 19) tabConfig.fillForTest(name, "http://example")
            else if (step === 20) { console.warn("ADDTAB invalid", tabConfig.stateForTest()); shot("config-invalid") }
            else if (step === 21) { tabConfig.fillForTest(name, url || "https://example.com") }
            else if (step === 22) { console.warn("ADDTAB valid", tabConfig.stateForTest()); shot("config-valid"); if (!url) { tabConfig.close(); Qt.quit(); return } }
            else if (step === 23) { if (has("--add-tab-nopost")) tabConfig.setPost(false); tabConfig.save() }
            else if (step === 27) {
                console.warn("ADDTAB result", appHostBackend.channelTabResult)
                const r = JSON.parse(appHostBackend.channelTabResult || "{}")
                added = r.ok ? r.tab : ""
                console.warn("ADDTAB tabs after", JSON.stringify(conversation.tabNames), JSON.stringify(conversation.channelTabs.map(t => ({ id: t.id, name: t.name, kind: t.kind, menu: t.context_menu.map(m => m.key) }))))
                shot("added")
            }
            else if (step === 28) { const t = conversation.channelTabs.find(t => t.id === added); if (t) conversation.tabMenuShowForTest(t.name) }
            else if (step === 29) shot("added-menu")
            else if (step === 30) { conversation.tabMenuCloseForTest(); if (!has("--add-tab-remove") || !added) { Qt.quit(); return } const t = conversation.channelTabs.find(t => t.id === added); if (t) conversation.tabDialogForTest("remove", t.name) }
            else if (step === 31) shot("remove-dialog")
            else if (step === 32) { const t = conversation.channelTabs.find(t => t.id === added); if (t) conversation.tabChangeForTest("remove", t.name, "") }
            else if (step === 35) { conversation.tabDialogCloseForTest(); console.warn("ADDTAB removed", appHostBackend.channelTabResult, JSON.stringify(conversation.tabNames)); shot("removed") }
            else if (step === 36) Qt.quit()
            step++
        }
    }
    ]
}
