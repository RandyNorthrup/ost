// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --members-test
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

    // --members-test=<team group id> --shots=<dir>: Manage team ▸ Members
    // (mb-members.png, the roster logged), then Pending requests
    // (mb-pending.png, logged); quit.
    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--members-test=")) && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        onTriggered: {
            const id = (Qt.application.arguments.find(a => a.startsWith("--members-test=")) || "").slice(15)
            const dir = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=.").slice(8) + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + n + ".png"))
            if (step === 0) window.openManageTeam(id, "members")
            else if (step === 3) { console.warn("MEMBERS", JSON.stringify(needManageTeam().membersForTest().members)); shot("mb-members") }
            else if (step === 4) needManageTeam().tab = "pending"
            else if (step === 5) needManageTeam().tab = "apps"
            else if (step === 9) { console.warn("APPS", JSON.stringify(needManageTeam().appsForTest().apps).slice(0, 600)); shot("mb-apps") }
            else if (step === 10) { needManageTeam().appsForTest().webhookForTest().start() }
            else if (step === 11) shot("mb-webhook")
            else if (step === 12) { needManageTeam().appsForTest().webhookForTest().close(); shot("mb-apps2") }
            else if (step === 13) needManageTeam().tab = "pending"
            else if (step === 15) { console.warn("PENDING", needManageTeam().pendingForTest().loaded, JSON.stringify(needManageTeam().pendingForTest().requests)); shot("mb-pending") }
            else if (step === 16) Qt.quit()
            step++
        }
    }
    ]
}
