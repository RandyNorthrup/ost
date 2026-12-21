// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --team-actions-test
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

    // --team-actions-test=<team group id> --shots=<dir> [--team-leave]
    // [--team-archive]: the team menu (ta-menu.png), Teams' Archive, Leave
    // and Delete confirmations (ta-archive.png, ta-leave.png, ta-delete.png
    // with its checkbox ticked), all cancelled. --team-leave says Yes to
    // Leave (the last owner: ta-lastowner.png). --team-archive archives the
    // team (logged) and restores it; quit.
    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--team-actions-test=")) && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        onTriggered: {
            const id = (Qt.application.arguments.find(a => a.startsWith("--team-actions-test=")) || "").slice(20)
            const dir = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=.").slice(8) + "/"
            const leave = Qt.application.arguments.indexOf("--team-leave") >= 0
            const archive = Qt.application.arguments.indexOf("--team-archive") >= 0
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + n + ".png"))
            const teams = chatBackend.teamsJson ? JSON.parse(chatBackend.teamsJson) : []
            const team = teams.find(t => t.id === id)
            if (!team) return
            const tm = chatList.teamMenuForTest(), d = tm.teamActionForTest()
            if (step === 0) { tm.team = team; tm.show(chatList, 120, 200) }
            else if (step === 1) shot("ta-menu")
            else if (step === 2) { tm.menu.close(); d.start("archive", team.name) }
            else if (step === 3) shot("ta-archive")
            else if (step === 4) { d.close(); d.start("leave", team.name) }
            else if (step === 5) shot("ta-leave")
            else if (step === 6) { d.close(); d.start("delete", team.name); d.checked = true }
            else if (step === 7) shot("ta-delete")
            else if (step === 8) { d.close(); if (leave) { tm.team = team; chatBackend.channelAction("team-leave", team.id, team.thread_id, "") } }
            else if (step === 10) { console.warn("TEAM leave", chatBackend.channelActionResult); if (leave) shot("ta-lastowner") }
            else if (step === 11) { d.close(); if (!archive) Qt.quit(); else chatBackend.channelAction("team-archive", team.id, team.thread_id, JSON.stringify({ readOnly: false })) }
            else if (step === 16) console.warn("TEAM archived", chatBackend.channelActionResult, JSON.stringify((JSON.parse(chatBackend.teamsJson || "[]").find(t => t.id === id) || {}).archived))
            else if (step === 17) chatBackend.channelAction("team-restore", team.id, team.thread_id, "")
            else if (step === 22) { console.warn("TEAM restored", chatBackend.channelActionResult, JSON.stringify((JSON.parse(chatBackend.teamsJson || "[]").find(t => t.id === id) || {}).archived)); Qt.quit() }
            step++
        }
    }
    ]
}
