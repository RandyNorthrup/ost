// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --join-lobby-chat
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

    // --join-lobby-chat (with --join-test, as the organizer): once someone
    // waits in the lobby, capture the toast (its chat button), open the
    // Lobby tab, send "OST test 97: lobby chat from OST" and capture the
    // tab, logging the lobby thread and its messages.
    Timer {
        running: Qt.application.arguments.indexOf("--join-lobby-chat") >= 0 && callBackend.callState === "connected"
        interval: 2000; repeat: true
        property int step: -1
        onTriggered: {
            const shot = n => needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-lobbychat-" + n + ".png")))
            const lobby = needCallWindow().lobby || []
            if (step < 0) { if (lobby.length === 1) { console.warn("LOBBYCHAT waiting", JSON.stringify(lobby), "available", needCallWindow().lobbyChatAvailable, "role", needCallWindow().myRole, "toast chat", needCallWindow().lobbyToastForTest().chatShown); shot("toast"); step = 0 } return }
            step++
            if (step === 1) needCallWindow().openLobbyChat()
            else if (step === 4) { console.warn("LOBBYCHAT thread", callBackend.callLobbyThread, "tab", needCallWindow().chatTab, "shown", needCallWindow().lobbyTabShown); shot("tab") }
            else if (step === 5) { const p = needCallWindow().lobbyPaneForTest(); p.insertTextForTest("OST test 97: lobby chat from OST"); p.sendForTest() }
            else if (step === 9) { console.warn("LOBBYCHAT messages", JSON.stringify(needCallWindow().lobbyMessages.map(m => [m.kind, m.text, m.sender]))); shot("sent") }
            else if (step === 10) { needCallWindow().chatTab = "everyone"; }
            else if (step === 11) { shot("everyone"); needCallWindow().chatTab = "lobby"; needCallWindow().side = "people" }
            else if (step === 12) { shot("people"); console.warn("LOBBYCHAT stage people", JSON.stringify(needCallWindow().people.map(p => p.name))) }
        }
    }
    ]
}
