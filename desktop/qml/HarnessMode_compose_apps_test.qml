// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --compose-apps-test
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

    // --compose-apps-test: in the test group chat, "+" lists your installed apps
    // with compose commands (COMPOSEAPPS apps line, compose-apps-menu.png);
    // then Polls' action opens its task module (fetchTask; picture after 12
    // s, then closed: nothing is posted) and Power BI's search panel
    // (compose-apps-search.png, closed).
    Timer {
        running: Qt.application.arguments.indexOf("--compose-apps-test") >= 0 && backend.signedIn && harness.testGroupChat() !== null
        interval: 2000; repeat: true
        property int step: 0
        onTriggered: {
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-compose-apps-" + tag + ".png")))
            const log = (...a) => console.warn("COMPOSEAPPS", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const c = conversation.composeForTest(), t = conversation.composeAppsForTest()
            const app = name => t.apps.find(a => a.name === name)
            switch (step) {
            case 0: { const ch = harness.testGroupChat(); if (!ch) { harness.stopNoTestChat(); return } chatBackend.selectChat(ch.id, ch.name); break }
            case 2: c.openPlusForTest(); break
            case 5: log("apps", t.apps.map(a => a.name + ":" + (a.commands || []).map(k => k.type + (k.fetchTask ? "/fetch" : k.taskInfo && k.taskInfo.url ? "/page" : "")).join(","))); log("suggested", c.suggestedApps.map(a => a.name + " " + (a.count > 0 ? a.averageText + " (" + a.countText + ")" : "none") + (a.agent ? " agent" : ""))); cap("menu"); break
            case 6: c.closePlusForTest(); { const a = app("Polls"); if (a) conversation.runComposeCommand(a, a.commands[0], c) } break
            case 12: { const d = conversation.composeAppsForTest().task; log("task", d ? d.stateForTest() : null); cap("task"); if (d) d.close() } break
            case 13: { const a = app("Power BI"); if (a) conversation.runComposeCommand(a, a.commands.find(k => k.type === "query") || a.commands[0], c) } break
            case 17: { const p = t.panel; log("panel", { open: p.opened, error: p.error, results: p.results.length }); cap("search"); p.close(); log("suggested later", c.suggestedApps.map(a => a.name + " " + (a.count > 0 ? a.averageText + " (" + a.countText + ")" : "none") + (a.agent ? " agent" : ""))) } break
            case 18: Qt.quit(); return
            }
            step++
        }
    }
    ]
}
