// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --create-channel-test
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

    // --create-channel-test=<team group id> --shots=<dir> [--create-name=<name>]:
    // Create a channel from the team menu (cc-empty.png, cc-types.png,
    // cc-filled.png); with --create-name, creates it as Standard / Posts and
    // logs the result; quit.
    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--create-channel-test=")) && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        onTriggered: {
            const id = (Qt.application.arguments.find(a => a.startsWith("--create-channel-test=")) || "").slice(22)
            const name = (Qt.application.arguments.find(a => a.startsWith("--create-name=")) || "").slice(14)
            const dir = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=.").slice(8) + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + n + ".png"))
            const team = (chatBackend.teamsJson ? JSON.parse(chatBackend.teamsJson) : []).find(t => t.id === id)
            if (!team) return
            const d = chatList.teamMenuForTest().createChannelForTest()
            if (step === 0) d.start(team.id, team.name)
            else if (step === 1) shot("cc-empty")
            else if (step === 2) d.fillForTest(name || "OST harness channel", "", "PostReply", false)
            else if (step === 3) { d.contentItem.children[1].children[0]; shot("cc-filled-notype") }
            else if (step === 4) d.fillForTest(name || "OST harness channel", (Qt.application.arguments.find(a => a.startsWith("--create-type=")) || "--create-type=Standard").slice(14), "PostReply", false)
            else if (step === 5) shot("cc-filled")
            else if (step === 6) { if (name) d.create(); else d.close() }
            else if (step === 10) console.warn("CREATE", chatBackend.channelActionResult)
            else if (step === 11) shot("cc-member-step")
            else if (step === 12) { console.warn("MEMBER STEP", d.memberStepForTest().opened); d.memberStepForTest().close() }
            else if (step === 14) Qt.quit()
            step++
        }
    }
    ]
}
