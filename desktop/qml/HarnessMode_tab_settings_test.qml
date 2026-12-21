// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --tab-settings-test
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

    // --tab-settings-test=<tab>: in the channel --open-chat names, that
    // app tab's menu (TABSETTINGS menu: its keys), then its Settings: the
    // dialog with the app's configuration page after 20 s (TABSETTINGS
    // dialog, tab-settings-dialog.png); once the page reports a valid
    // setup (pick its item yourself, e.g. over QTWEBENGINE_REMOTE_DEBUGGING;
    // up to 3 minutes) it saves as Teams and logs the tab's address before
    // and after (TABSETTINGS saved), tab-settings-after.png. Quits unless
    // --tab-settings-stay.
    Timer {
        readonly property string which: (Qt.application.arguments.find(a => a.startsWith("--tab-settings-test=")) || "").slice(20)
        running: which.length > 0 && backend.signedIn
        interval: 2500; repeat: true
        property int step: 0
        property int wait: 0
        property string before: ""
        onTriggered: {
            const id = (Qt.application.arguments.find(a => a.startsWith("--open-chat=")) || "").slice(12)
            if (chatBackend.currentChatId !== id) {
                const ch = (chatBackend.teamsJson ? JSON.parse(chatBackend.teamsJson) : []).reduce((a, t) => a.concat(t.channels), []).find(c => c.id === id)
                if (ch) { rail.current = "chat"; chatBackend.selectChat(ch.id, ch.name) }
                return
            }
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-tab-settings-" + n + ".png")))
            const t = conversation.channelTabs.find(x => x.name === which)
            if (step === 0) {
                if (!t) return
                before = t.content_template
                console.warn("TABSETTINGS menu", JSON.stringify(t.menu.map(m => m.key)), "config", !!t.config_url)
                conversation.tab = which
            }
            else if (step === 2) conversation.tabMenuShowForTest(which)
            else if (step === 3) { shot("menu"); conversation.tabMenuCloseForTest() }
            // Only where Teams offers it (the tab's menu has Settings).
            else if (step === 4) { if (!t.menu.some(m => m.key === "updateTab")) { console.warn("TABSETTINGS not offered on", which); Qt.quit(); return } conversation.tabAction("updateTab", t) }
            else if (step === 12) { console.warn("TABSETTINGS dialog", tabConfig.stateForTest(), "update", tabConfig.update, "app", tabConfig.app ? tabConfig.app.name : ""); shot("dialog") }
            else if (step === 13) {
                if (!tabConfig.appValid && wait++ < 72) return
                console.warn("TABSETTINGS valid", tabConfig.stateForTest()); tabConfig.save()
            }
            else if (step === 14) { if (tabConfig.opened && wait++ < 150) return; console.warn("TABSETTINGS closed", !tabConfig.opened, tabConfig.failure) }
            else if (step === 18) {
                console.warn("TABSETTINGS saved", JSON.stringify({ name: t ? t.name : "", before: before, after: t ? t.content_template : "" }))
                shot("after")
                // --tab-settings-remove: the test tab goes again.
                if (Qt.application.arguments.indexOf("--tab-settings-remove") >= 0 && t) { conversation.tabChangeForTest("remove", which, ""); return step++ }
                if (Qt.application.arguments.indexOf("--tab-settings-stay") < 0) Qt.quit()
            }
            else if (step === 21) { console.warn("TABSETTINGS removed", JSON.stringify(conversation.tabNames)); if (Qt.application.arguments.indexOf("--tab-settings-stay") < 0) Qt.quit() }
            step++
        }
    }
    ]
}
