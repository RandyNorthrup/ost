// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --chcal-test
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

    // --chcal-test[=<tab name>] with --open-chat=<channel id> --shots=<dir>:
    // a channel's Channel calendar tab (default "Channel Calendar"): the
    // channel's events it shows (CHCAL lines) and its picture, then next
    // week and the Week view; --chcal-add also adds one through + (the tab
    // dialog, Channel calendar picked by id) named "OST chcal".
    Timer {
        running: Qt.application.arguments.some(a => a === "--chcal-test" || a.startsWith("--chcal-test=")) && backend.signedIn
        interval: 2500; repeat: true
        property int step: 0
        onTriggered: {
            const arg = k => (Qt.application.arguments.find(a => a.startsWith(k + "=")) || "").slice(k.length + 1)
            const id = arg("--open-chat"), which = arg("--chcal-test") || "Channel Calendar"
            const dir = (arg("--shots") || ".") + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + "chcal-" + n + ".png"))
            if (chatBackend.currentChatId !== id) {
                const ch = (chatBackend.teamsJson ? JSON.parse(chatBackend.teamsJson) : []).reduce((a, t) => a.concat(t.channels || []), []).find(c => c.id === id)
                chatBackend.selectChat(id, ch ? ch.name : "OST chcal test"); return
            }
            const cal = () => conversation.channelCalendarForTest()
            const log = n => { var c = cal(); console.warn("CHCAL", n, c ? JSON.stringify({ view: c.view, days: c.days.map(d => d.toDateString()), meetings: c.meetingsForTest().map(m => [m.subject, m.start, m.end]), failed: c.failed }) : "no tab") }
            const adding = Qt.application.arguments.indexOf("--chcal-add") >= 0
            if (step === 1) {
                console.warn("CHCAL tabs", JSON.stringify(conversation.channelTabs.map(t => ({ name: t.name, kind: t.kind, app: t.app_id }))))
                if (adding) {
                    tabConfig.placeName = conversation.chatName
                    tabConfig.start({ id: "44263ed4-f1ac-4e96-93aa-d24dd50459ea", name: "Channel calendar", icon: "", config_url: "" }, id, conversation.teamId, true)
                } else conversation.tab = which
            }
            else if (step === 2 && adding) { console.warn("CHCAL dialog", tabConfig.stateForTest()); tabConfig.contentItem.parent.grabToImage(r => r.saveToFile(dir + "chcal-dialog.png")); tabConfig.fillForTest("OST chcal", ""); tabConfig.save() }
            else if (step === 6 && adding) { console.warn("CHCAL added", tabConfig.stateForTest(), JSON.stringify(conversation.channelTabs.map(t => t.name))); conversation.tab = "OST chcal" }
            else if (step === 4 || step === 9) { log("week"); shot("week") }
            else if (step === 10) cal().shift(1)
            else if (step === 12) { log("next"); shot("next") }
            else if (step === 13) cal().view = "week"
            else if (step === 15) { log("full"); shot("full") }
            else if (step === 16) Qt.quit()
            step++
        }
    }
    ]
}
