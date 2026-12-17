// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --tab-perms-test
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

    // --tab-perms-test=<tab name> with --open-chat=<channel id>
    // --shots=<dir>: open the tab's App permissions, capture it, turn its
    // first permission off and on again (logging what OST would allow),
    // and quit.
    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--tab-perms-test=")) && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        property string app: ""
        onTriggered: {
            const id = (Qt.application.arguments.find(a => a.startsWith("--open-chat=")) || "").slice(12)
            const name = (Qt.application.arguments.find(a => a.startsWith("--tab-perms-test=")) || "").slice(17)
            const dir = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=.").slice(8) + "/"
            if (chatBackend.currentChatId !== id) {
                const ch = (chatBackend.teamsJson ? JSON.parse(chatBackend.teamsJson) : []).reduce((a, t) => a.concat(t.channels), []).find(c => c.id === id)
                if (ch) chatBackend.selectChat(ch.id, ch.name)
                return
            }
            if (step === 0 && conversation.tabNames.indexOf(name) < 0) return
            const p = appHostBackend.appPermissionsJson ? JSON.parse(appHostBackend.appPermissionsJson) : null
            if (step === 0) conversation.tabActionForTest(name, "devicePermissions")
            else if (step === 2) { console.warn("TABPERMS", JSON.stringify(p)); window.contentItem.grabToImage(r => r.saveToFile(dir + "tabperms.png")); app = p ? p.app : "" }
            else if (step === 3 && p && p.items && p.items.length) { appHostBackend.setAppPermission(app, p.items[0].kind, false); console.warn("TABPERMS off ->", appHostBackend.appPermission(app, p.items[0].kind)) }
            else if (step === 4) window.contentItem.grabToImage(r => r.saveToFile(dir + "tabperms-off.png"))
            else if (step === 5 && p && p.items && p.items.length) { appHostBackend.setAppPermission(app, p.items[0].kind, true); console.warn("TABPERMS on ->", appHostBackend.appPermission(app, p.items[0].kind)) }
            else if (step === 6) Qt.quit()
            step++
        }
    }
    ]
}
