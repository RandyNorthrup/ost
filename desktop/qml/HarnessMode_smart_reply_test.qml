// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --smart-reply-test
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

    // --smart-reply-test[=<chat name>] with --shots=<dir>: open that chat
    // (default "OST Test 1", for OST Test 2's profile), log the suggested
    // replies Teams' rules show (SMARTREPLY) and capture smart-replies.png,
    // then the feedback form (smart-feedback.png) and, when a file is
    // suggested, Share a file's attach menu (smart-share-file.png).
    // --smart-reply-fake puts a set with every kind on the newest message
    // first (to draw the chips the tenant's features turn off).
    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--smart-reply-test")) && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        onTriggered: {
            const st = step++
            const args = Qt.application.arguments
            const dir = (args.find(a => a.startsWith("--shots=")) || "--shots=/tmp/act").slice(8) + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + n + ".png"))
            const arg = args.find(a => a.startsWith("--smart-reply-test="))
            const name = arg ? arg.split("=").slice(1).join("=") : "OST Test 1"
            const log = (...a) => console.warn("SMARTREPLY", ...a)
            if (st === 0) { const ch = chatList.chats.find(x => x.name === name); rail.current = "chat"; if (ch) chatBackend.selectChat(ch.id, ch.name); else log("no chat", name) }
            else if (st === 4) {
                if (args.indexOf("--smart-reply-fake") >= 0) {
                    const m = (conversation.messages || []).filter(x => x.kind === "message").pop()
                    const t = new Date().toISOString()
                    const at = k => ({ title: k.title, value: k.value || k.title, kind: k.kind, time: t, target: m ? m.id : "", start_time: k.start || "", end_time: k.end || "" })
                    conversation.setSmartRepliesForTest({ target: m ? m.id : "", timestamp: t, feedback: true, replies: [
                        at({ title: "Share file", value: "0", kind: "file_sharing" }), at({ title: "Sure!", kind: "reply" }), at({ title: "Sounds good", kind: "reply" }), at({ title: "Not right now", kind: "reply" })] })
                }
                log("shown", JSON.stringify(conversation.smartRepliesForTest())); shot("smart-replies")
            }
            else if (st === 5) { const b = conversation.smartReplyFeedbackButtonForTest(); if (b.visible) conversation.smartReplyFeedbackForTest().openFor(b); log("feedback", b.visible, JSON.stringify(conversation.smartReplyFeedbackForTest().categories)) }
            else if (st === 6) shot("smart-feedback")
            else if (st === 7) { conversation.smartReplyFeedbackForTest().close(); log("share file", conversation.clickSuggestionForTest("file_sharing")) }
            else if (st === 8) shot("smart-share-file")
            else if (st === 9 && args.indexOf("--smart-reply-fake") >= 0) {
                const m = (conversation.messages || []).filter(x => x.kind === "message").pop()
                const t = new Date().toISOString()
                conversation.closeAttachForTest()
                conversation.setSmartRepliesForTest({ target: m ? m.id : "", timestamp: t, feedback: true, replies: [
                    { title: "Schedule a meeting", value: "Schedule a meeting", kind: "meeting", time: t, target: m ? m.id : "", start_time: "", end_time: "" },
                    { title: "Sure!", value: "Sure!", kind: "reply", time: t, target: m ? m.id : "", start_time: "", end_time: "" }] })
            }
            else if (st === 10 && args.indexOf("--smart-reply-fake") >= 0) { log("meeting", JSON.stringify(conversation.smartRepliesForTest())); shot("smart-meeting") }
            else if (st > 10 || (st > 8 && args.indexOf("--smart-reply-fake") < 0)) Qt.quit()
        }
    }
    ]
}
