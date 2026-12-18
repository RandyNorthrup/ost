// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --attach-test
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

    // --attach-test: in the test group chat, Teams' Attach: the popover (and a
    // search with no results), the cloud file picker's Home, Navigation
    // Pane, My files, People, Meetings and Media, then ost-share-test.txt
    // picked into the compose box; --attach-send sends it as "OST TEST
    // 119". --attach-channel does it in OST Test Team > OST layout test,
    // opening the picker with Browse Teams and Channels ("OST TEST 121").
    // Logs ATTACH lines.
    Timer {
        running: Qt.application.arguments.indexOf("--attach-test") >= 0 && backend.signedIn && harness.testGroupChat() !== null
        interval: 2500; repeat: true
        property int step: 0
        property int waited: 0
        onTriggered: {
            const m = conversation.attachMenuForTest(), p = conversation.cloudPickerForTest()
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            const log = (...a) => console.warn("ATTACH", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const chan = Qt.application.arguments.indexOf("--attach-channel") >= 0
            if (step === 0) {
                if (chan) {
                    const team = (chatBackend.teamsJson ? JSON.parse(chatBackend.teamsJson) : []).find(t => t.name === "OST Test Team")
                    const ch = team ? team.channels.find(c => c.name === "OST layout test") : null
                    if (!ch) return
                    chatBackend.selectChat(ch.id, ch.name)
                } else { const c = harness.testGroupChat(); if (!c) { harness.stopNoTestChat(); return } chatBackend.selectChat(c.id, c.name) }
            }
            else if (step === 2) conversation.attachFile()
            else if (step === 4) { log("menu", m.stateForTest()); cap("menu") }
            else if (step === 5) m.searchForTest("ost-share")
            else if (step === 7) { log("search", m.stateForTest()); cap("noresults") }
            else if (step === 8) { m.close(); if (chan) m.browseChannels(); else { p.entry = "home"; p.open() } }
            else if (step === 10) { log("home", p.stateForTest()); cap("home") }
            else if (step === 11) p.openForTest("nav")
            else if (step === 12) cap("nav")
            else if (step === 13) { p.openForTest("nav"); p.openForTest("people") }
            else if (step === 15) { log("people", p.stateForTest()); cap("people") }
            else if (step === 16) p.openForTest("meetings")
            else if (step === 18) { log("meetings", p.stateForTest()); cap("meetings") }
            else if (step === 19) p.openForTest("media")
            else if (step === 21) { log("media", p.stateForTest()); cap("media") }
            else if (step === 22) p.openForTest("myfiles")
            else if (step === 24) { log("myfiles", p.stateForTest()); cap("myfiles") }
            else if (step === 25) log("picked", p.pickForTest("ost-share-test.txt"))
            else if (step === 26) { log("selected", p.stateForTest().selected); cap("picked") }
            else if (step === 27) p.attachForTest()
            else if (step === 30) { const c = conversation.cloudForTest(); if (c.some(x => x.loading) && waited++ < 20) return; log("compose", c); cap("compose") }
            else if (step === 31) { if (Qt.application.arguments.indexOf("--attach-send") < 0) Qt.quit(); else { conversation.setComposeText(chan ? "OST TEST 121 cloud file in a channel from OST" : "OST TEST 119 cloud file from OST"); } }
            else if (step === 32) conversation.sendForTest()
            else if (step === 36) { log("sent; status", backend.statusText); cap("sent"); Qt.quit() }
            step++
        }
    }
    ]
}
