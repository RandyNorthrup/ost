// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --team-settings-test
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

    // --team-settings-test=<team group id> --shots=<dir> [--settings-write]:
    // Manage team ▸ Settings with every section open (ts-all.png, the
    // settings logged), Edit team details (ts-edit.png) and Change picture
    // (ts-picture.png), both cancelled. With --settings-write: upload custom
    // apps off then on again (logged), the description set to "Test team for
    // the OST desktop client (safe to delete)." (logged), a team code
    // generated (ts-code.png, logged) and removed; quit.
    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--team-settings-test=")) && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        onTriggered: {
            const id = (Qt.application.arguments.find(a => a.startsWith("--team-settings-test=")) || "").slice(21)
            const dir = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=.").slice(8) + "/"
            const write = Qt.application.arguments.indexOf("--settings-write") >= 0
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + n + ".png"))
            if (step === 0) { window.openManageTeam(id, "settings"); step++; return }
            const v = needManageTeam().settingsForTest()
            // --team-picture-default: Remove + Save (Teams' default picture), then quit.
            // --team-picture-file=<png>: upload that picture instead.
            const picFile = (Qt.application.arguments.find(a => a.startsWith("--team-picture-file=")) || "").slice(20)
            if (Qt.application.arguments.indexOf("--team-picture-default") >= 0 || picFile) {
                const t = (JSON.parse(chatBackend.teamsJson || "[]").find(t => t.id === id) || {})
                if (step === 2) chatBackend.channelAction("team-picture", t.id, t.thread_id, JSON.stringify({ path: picFile }))
                else if (step === 5) { console.warn("TSET picture", chatBackend.channelActionResult); shot("ts-picture-after") }
                else if (step === 6) Qt.quit()
                step++
                return
            }
            const team = (JSON.parse(chatBackend.teamsJson || "[]").find(t => t.id === id) || {})
            if (step === 3) { console.warn("TSET", JSON.stringify(v.settings).slice(0, 400), JSON.stringify(v.tags), v.code); v.openAllForTest() }
            else if (step === 4) shot("ts-all")
            else if (step === 5) v.editDialogForTest().start(team)
            else if (step === 6) shot("ts-edit")
            else if (step === 7) { v.editDialogForTest().close(); v.pictureDialogForTest().start() }
            else if (step === 8) shot("ts-picture")
            else if (step === 9) { v.pictureDialogForTest().close(); if (!write) Qt.quit(); else v.change("userSettings", { uploadCustomApp: false }) }
            else if (step === 11) { console.warn("TSET custom off", v.user.uploadCustomApp); v.change("userSettings", { uploadCustomApp: true }) }
            else if (step === 13) { console.warn("TSET custom on", v.user.uploadCustomApp); const d = v.editDialogForTest(); d.start(team); d.setDescriptionForTest("Test team for the OST desktop client (safe to delete)."); d.done() }
            else if (step === 16) { console.warn("TSET description", team.description); chatBackend.channelAction("team-code", team.id, team.thread_id, "generate") }
            else if (step === 18) { console.warn("TSET code", v.code); shot("ts-code") }
            else if (step === 22) chatBackend.channelAction("team-code", team.id, team.thread_id, "remove")
            else if (step === 24) { console.warn("TSET code removed", JSON.stringify(v.code)); Qt.quit() }
            step++
        }
    }
    ]
}
