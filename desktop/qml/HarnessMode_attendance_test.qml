// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --attendance-test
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

    // --attendance-test=<meeting chat id> [--attendance-channel=<channel
    // id>,<post id>]: Teams' Attendance card and view: capture the meeting
    // chat's cards, open the newest meeting's report (the tab), its picker,
    // download the report; then the channel meeting's post view, its card
    // and the channel report.
    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--attendance-test=")) && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        onTriggered: {
            const id = Qt.application.arguments.find(a => a.startsWith("--attendance-test=")).slice(18)
            const chan = (Qt.application.arguments.find(a => a.startsWith("--attendance-channel=")) || "").slice(21).split(",")
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-att-" + n + ".png")))
            const msgs = () => chatBackend.messagesJson ? JSON.parse(chatBackend.messagesJson) : []
            if (step === 0) { chatBackend.selectChat(id, "OST calendar test: created from OST") }
            else if (step === 3) {
                const ends = msgs().filter(m => m.kind === "call" && m.call_id && m.call_state !== "started")
                console.warn("ATT can", conversation.canSeeAttendance, "meeting", chatBackend.chatMeetingJson.slice(0, 300), "ends", JSON.stringify(ends.map(m => [m.call_id, m.call_state, m.call_seconds])))
                shot("chat")
            }
            else if (step === 4) {
                const ends = msgs().filter(m => m.kind === "call" && m.call_id && m.call_state !== "started")
                if (ends.length) conversation.openAttendance(ends[ends.length - 1].call_id)
            }
            else if (step === 6) { const v = conversation.attendanceViewForTest(); console.warn("ATT view", conversation.tab, JSON.stringify(conversation.tabNames), v ? v.callId : "-", calendarBackend.attendanceJson.slice(0, 600)); shot("view") }
            else if (step === 7) { const v = conversation.attendanceViewForTest(); if (v) v.openPickerForTest() }
            else if (step === 8) shot("picker")
            else if (step === 9) { const v = conversation.attendanceViewForTest(); if (v) { v.children.forEach(c => c.close && c.close()); calendarBackend.downloadAttendanceReport(v.thread, v.organizer, v.callId) } }
            else if (step === 11) console.warn("ATT download", backend.statusText)
            else if (step === 12) { if (chan.length === 2) chatBackend.selectChat(chan[0], "General"); else Qt.quit() }
            else if (step === 15) conversation.openPostView(chan[1])
            else if (step === 18) shot("post")
            else if (step === 19) { const pv = conversation.postViewForTest ? conversation.postViewForTest() : null; console.warn("ATT post view", !!pv) }
            else if (step === 20) conversation.channelAttendance = { organizer: backend.userOid, message: chan[1], call: "" }
            else if (step === 22) { console.warn("ATT channel", calendarBackend.attendanceJson.slice(0, 400)); shot("channel") }
            else if (step === 23) Qt.quit()
            step++
        }
    }
    ]
}
