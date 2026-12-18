// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --app-host-test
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

    // --app-host-test[=<tab name>] with --open-chat=<channel id>
    // --shots=<dir>: a channel's app tab (default Notes) in OST's TeamsJS
    // host (docs/spec/app-host.md): the host's events (APPHOST lines) and
    // pictures after 15, 35 and 55 s, then the tab's Reload, Expand, Open
    // in new window and App permissions (app-host-*.png); quits, unless
    // --app-host-stay (to inspect the views over DevTools).
    Timer {
        running: Qt.application.arguments.some(a => a === "--app-host-test" || a.startsWith("--app-host-test=")) && backend.signedIn
        interval: 2500; repeat: true
        property int step: 0
        property var popped: null
        onTriggered: {
            const arg = k => (Qt.application.arguments.find(a => a.startsWith(k + "=")) || "").slice(k.length + 1)
            const id = arg("--open-chat"), which = arg("--app-host-test") || "Notes"
            const dir = (arg("--shots") || ".") + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + "app-host-" + n + ".png"))
            if (chatBackend.currentChatId !== id) {
                const ch = (chatBackend.teamsJson ? JSON.parse(chatBackend.teamsJson) : []).reduce((a, t) => a.concat(t.channels || []), []).find(c => c.id === id)
                chatBackend.selectChat(id, ch ? ch.name : "OST app host test"); return
            }
            const host = conversation.hostedTabForTest()
            const state = () => host ? host.hostStateForTest() : "no host"
            if (step === 1) { console.warn("APPHOST tabs", JSON.stringify(conversation.channelTabs.map(t => ({ name: t.name, kind: t.kind, hosted: !!t.content_template })))); conversation.tab = which }
            else if (step === 6) { console.warn("APPHOST 15s", state()); shot("15s") }
            else if (step === 14) { console.warn("APPHOST 35s", state()); shot("35s") }
            else if (step === 22) { console.warn("APPHOST 55s", state()); console.warn("APPHOST menu", JSON.stringify(conversation.tabMenuForTest(which))); shot("55s") }
            else if (step === 23) conversation.tabActionForTest(which, "reloadTab")
            else if (step === 31) { console.warn("APPHOST reloaded", state()); shot("reloaded") }
            else if (step === 32) conversation.tabActionForTest(which, "expandTab")
            else if (step === 36) { console.warn("APPHOST expanded", conversation.tabExpanded, state()); shot("expanded") }
            else if (step === 37) { conversation.tabExpanded = false; const t = conversation.channelTabs.find(t => t.name === which); if (t) popped = conversation.popOutTab(t) }
            else if (step === 49 && popped) {
                const h = popped.hostedForTest()
                console.warn("APPHOST window", popped.width + "x" + popped.height, popped.title, h ? h.hostStateForTest() : "no host")
                popped.contentItem.grabToImage(r => r.saveToFile(dir + "app-host-window.png"))
            }
            else if (step === 50 && popped) { popped.close(); popped = null }
            else if (step === 51) conversation.tabActionForTest(which, "devicePermissions")
            else if (step === 53) shot("permissions")
            else if (step === 54 && Qt.application.arguments.indexOf("--app-host-stay") < 0) Qt.quit()
            step++
        }
    }
    ]
}
