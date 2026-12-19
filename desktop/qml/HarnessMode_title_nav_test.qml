// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --title-nav-test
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

    // --title-nav-test with --shots=<dir>: Teams' history places and menu,
    // and the slash list: a group chat, a 1:1 chat, Calendar, Settings ▸
    // Privacy, back once; Back's history menu (titlenav-history.png), then
    // Ctrl+/'s commands (titlenav-slash.png). TITLENAV lines.
    Timer {
        running: Qt.application.arguments.indexOf("--title-nav-test") >= 0 && backend.signedIn && chatList.chats.length > 1
        interval: 2000; repeat: true
        property int step: 0
        property int slashTries: 0
        onTriggered: {
            const st = step++
            const dir = ((Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=/tmp/shell").slice(8)) + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + "titlenav-" + n + ".png"))
            const log = (...a) => console.warn("TITLENAV", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const pick = name => { var c = chatList.chats.find(x => x.name === name); if (c) chatBackend.selectChat(c.id, c.name); return !!c }
            if (st === 0) { rail.current = "chat"; log("group", pick(harness.testGroupChatName())) }
            else if (st === 1) log("one-on-one", pick("OST Test 3"))
            else if (st === 2) rail.current = "calendar"
            else if (st === 3) window.launchSettings("privacy")
            else if (st === 4) { window.goBack(); }
            else if (st === 5) { log("back", titleBar.historyItems(titleBar.backPlaces).map(i => i.label)); log("forward", titleBar.historyItems(titleBar.forwardPlaces).map(i => i.label)); titleBar.toggleBackHistory() }
            else if (st === 6) shot("history")
            else if (st === 7) { titleBar.toggleBackHistory(); titleBar.showCommands() }
            // (The apps come from the network: wait for them, up to 20 s.)
            else if (st === 8 && !titleBar.slashApps.length && slashTries++ < 10) step = 8
            else if (st === 8) { log("slash", titleBar.slashMatches.map(m => (m.suggested ? "(italic) " : "") + (m.title || m.name || "") + " | " + (m.desc || ""))); shot("slash") }
            else { titleBar.leaveSlash(); log("done"); Qt.quit() }
        }
    }
    ]
}
