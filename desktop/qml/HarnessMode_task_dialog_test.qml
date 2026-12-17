// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --task-dialog-test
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

    // --task-dialog-test=<findmeetingtime|createaplanner|remindme> with
    // --open-chat=<chat id> --shots=<dir>: the workflow suggestion's
    // Workflows dialog (Teams' task module) in OST's TeamsJS host: its
    // state and host events after 15 and 30 s (TASKDIALOG lines,
    // task-dialog-*.png), then Close (the dialog answers "User
    // cancelled/closed the task module."); nothing is submitted.
    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--task-dialog-test=")) && backend.signedIn
        interval: 2500; repeat: true
        property int step: 0
        onTriggered: {
            const arg = k => (Qt.application.arguments.find(a => a.startsWith(k + "=")) || "").slice(k.length + 1)
            const id = arg("--open-chat"), page = arg("--task-dialog-test")
            const dir = (arg("--shots") || ".") + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + "task-dialog-" + n + ".png"))
            if (chatBackend.currentChatId !== id) { chatBackend.selectChat(id, (chatList.chats.find(c => c.id === id) || { name: "OST dialog test" }).name); return }
            if (step === 1) conversation.openWorkflowDialog(page, { title: "OST test" })
            else if (step === 7) { console.warn("TASKDIALOG 15s", conversation.workflowDialog ? conversation.workflowDialog.stateForTest() : "none"); shot("15s") }
            else if (step === 13) { console.warn("TASKDIALOG 30s", conversation.workflowDialog ? conversation.workflowDialog.stateForTest() : "none"); shot("30s") }
            else if (step === 14) { if (conversation.workflowDialog) conversation.workflowDialog.close() }
            else if (step === 15) { console.warn("TASKDIALOG closed", !conversation.workflowDialog); Qt.quit() }
            step++
        }
    }
    ]
}
