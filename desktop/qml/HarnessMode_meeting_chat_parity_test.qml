// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --meeting-chat-parity-test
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

    // --meeting-chat-parity-test (TASK-0400): Calendar's Meet now, alone,
    // joined with the mic and camera off; the meeting chat pane's rows
    // (MEETCHATPARITY rows: kind, event, call state, time, text, Attendance
    // card) and its compose tools, live; then left, the chat's rows in the
    // main window and in its own window with that window's compose tools.
    // --meeting-chat-stay=<s>: stay that long in the meeting first (for a
    // side-by-side look). --meeting-chat-loop: also make a Loop component
    // in the pane's compose and in the chat window's, and send each with a
    // test line. --meeting-chat-rows=<name>: only an existing meeting
    // chat's rows, in the main window and its own. Captures
    // meeting-chat-{pane,pane-loop,ended,window,window-loop}.png.
    Timer {
        running: Qt.application.arguments.indexOf("--meeting-chat-parity-test") >= 0 && backend.signedIn
        interval: 4000; repeat: true
        property int step: 0
        property int held: 0
        property string thread: ""
        property var chatWin: null
        readonly property int stay: parseInt((Qt.application.arguments.find(a => a.startsWith("--meeting-chat-stay=")) || "").slice(20)) || 0
        readonly property bool withLoop: Qt.application.arguments.indexOf("--meeting-chat-loop") >= 0
        readonly property string subject: "OST TEST 400 meet now"
        // --meeting-chat-rows=<chat name> (~ for spaces): only that existing
        // meeting chat's rows and its window's tools (no meeting).
        readonly property string rowsOf: (Qt.application.arguments.find(a => a.startsWith("--meeting-chat-rows=")) || "").slice(20).replace(/~/g, " ")
        onTriggered: {
            const log = (...a) => console.warn("MEETCHATPARITY", ...a)
            const shot = (w, tag) => w.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-meeting-chat-" + tag + ".png")))
            const tools = c => JSON.stringify(c.composeForTest().toolModel.map(t => t.id))
            const rows = c => JSON.stringify(c.rowsForTest())
            if (rowsOf && step < 24) {
                const c = chatList.chats.find(x => x.name === rowsOf)
                if (!c) { if (step > 10) { log("no chat", rowsOf); Qt.quit() } step++; return }
                thread = c.id
                step = 24
            }
            // A Loop component in a compose box: made, then sent with a line.
            const loopStep = (c, w, n, tag) => {
                var box = c.composeForTest()
                if (n === 0) { log(tag, "loop allowed", box.loopAllowed); box.insertLoop() }
                else if (n === 4) { log(tag, "loop", JSON.stringify(box.loop)); shot(w, tag + "-loop") }
                else if (n === 5) { c.insertTextForTest("OST TEST 400 Loop from the " + tag); c.sendForTest() }
            }
            if (step === 0) calendarBackend.calendarAction("meetNow", JSON.stringify({ subject: subject, start: true }))
            else if (step === 3) { log("prejoin", needPreJoin().visible, "meetNow", needPreJoin().meetNow); needPreJoin().audio = "computer"; needPreJoin().micOn = false; needPreJoin().cameraOn = false }
            else if (step === 4) needPreJoin().joinNow()
            else if (step === 8) {
                thread = callBackend.callThreadId
                log("joined", callBackend.callState, "thread", thread.slice(0, 40))
                if (needCallWindow().inviteDialogForTest().visible) needCallWindow().inviteDialogForTest().close()
                if (needCallWindow().side !== "chat") needCallWindow().runControl("ChatButton")
            }
            else if (step === 11) { log("pane chat", chatBackend.currentChatId === thread, "tools", tools(needCallWindow().chatPane)); log("pane rows", rows(needCallWindow().chatPane)); shot(needCallWindow(), "pane") }
            else if (step === 12 && held * 4 < stay) { held++; if (held % 5 === 0) log("pane rows", rows(needCallWindow().chatPane)); return }
            else if (step >= 13 && step <= 18) { if (withLoop) loopStep(needCallWindow().chatPane, needCallWindow(), step - 13, "pane"); else step = 18 }
            else if (step === 19) { log("pane rows before leaving", rows(needCallWindow().chatPane)); callBackend.hangUp() }
            else if (step === 24) { log("left", callBackend.callState); chatBackend.selectChat(thread, rowsOf || subject) }
            else if (step === 27) { log("ended rows", chatBackend.currentChatId === thread, rows(conversation)); shot(window, "ended") }
            else if (step === 28) chatWin = window.openChatWindow(thread, rowsOf || subject, "", "")
            else if (step === 31) { const c = chatWin.conversationForTest(); log("window tools", tools(c)); log("window rows", rows(c)); shot(chatWin, "window") }
            else if (step >= 32 && step <= 37) { if (withLoop) loopStep(chatWin.conversationForTest(), chatWin, step - 32, "window"); else step = 37 }
            else if (step === 40) { if (withLoop) log("window rows after", rows(chatWin.conversationForTest())); chatWin.close(); Qt.quit() }
            step++
        }
    },

    Connections {
        target: calendarBackend
        enabled: Qt.application.arguments.indexOf("--meeting-chat-parity-test") >= 0
        function onCalendarActionDone(op, result, error) {
            if (op !== "meetNow") return
            let r = {}
            try { r = JSON.parse(result) } catch (e) {}
            console.warn("MEETCHATPARITY made", !!r.joinUrl, error)
            if (r.joinUrl && !(!!preJoin && preJoin.visible)) needPreJoin().openMeetNowLink(r.joinUrl, r.subject || "Meeting")
        }
    }
    ]
}
