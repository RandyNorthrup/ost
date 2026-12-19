// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --channel-rows-test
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

    // --channel-rows-test=<post id> with --open-chat=<channel id>
    // --shots=<dir> (TASK-0380): that post's replies line (CHROWS line,
    // cr-posts.png); the post's ··· menu and its newest reply's from someone
    // else and from you (CHROWS menu lines, cr-*menu.png); Report this
    // message on that reply, cancelled (cr-report.png: nothing is sent);
    // Share to Outlook on the post, closed without sending, which discards
    // its draft (cr-sto.png); Immersive Reader on the reply (cr-ir.png);
    // then Chat ▸ Reminders (CHROWS reminders, cr-reminders.png), and quit.
    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--channel-rows-test=")) && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        property var post: null
        property var theirs: null
        property var mine: null
        onTriggered: {
            const id = (Qt.application.arguments.find(a => a.startsWith("--open-chat=")) || "").slice(12)
            const rootId = (Qt.application.arguments.find(a => a.startsWith("--channel-rows-test=")) || "").slice(20)
            const dir = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=.").slice(8) + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + n + ".png"))
            const h = conversation.messageHostForTest()
            const labels = () => JSON.stringify(h.messageMenuNow().items.map(i => i.separator ? "----" : i.label + (i.enabled === false ? " (off)" : "") + (i.more ? " > " + i.more.map(x => x.label).join(", ") : "")))
            if (step === 0) {
                if (chatBackend.currentChatId !== id) {
                    const ch = (chatBackend.teamsJson ? JSON.parse(chatBackend.teamsJson) : []).reduce((a, t) => a.concat(t.channels), []).find(c => c.id === id)
                    if (ch) chatBackend.selectChat(ch.id, ch.name)
                    return
                }
                if (!conversation.teamName || !conversation.postRepliesForTest(rootId)) return
            }
            if (step === 2) {
                const r = conversation.postRepliesForTest(rootId)
                post = r.post
                theirs = r.replies.filter(m => !m.mine && !m.deleted).pop() || null
                mine = r.replies.filter(m => m.mine && !m.deleted).pop() || null
                console.warn("CHROWS line", JSON.stringify(r.line), "bold", r.bold, "readTo", r.channelReadTo, "post", r.post ? r.post.thread_read_to + "/" + r.post.thread_bookmark : "", "replies", r.replies.length, JSON.stringify(r.replies.map(m => (m.mine ? "you" : m.sender) + "@" + m.id)))
            }
            else if (step === 3) shot("cr-posts")
            else if (step === 4 && post) conversation.openMessageMenu(post, conversation, false, conversation.width - 400, 150, "post")
            else if (step === 5) { console.warn("CHROWS menu post", post && post.mine ? "mine" : "theirs", labels()); shot("cr-postmenu") }
            else if (step === 6) { h.messageMenuNow().close(); if (theirs) conversation.openMessageMenu(theirs, conversation, false, conversation.width - 400, 150, "reply") }
            else if (step === 7 && theirs) { console.warn("CHROWS menu reply theirs", labels()); shot("cr-replymenu") }
            else if (step === 8) { h.messageMenuNow().close(); if (mine) conversation.openMessageMenu(mine, conversation, false, conversation.width - 400, 150, "reply") }
            else if (step === 9 && mine) { console.warn("CHROWS menu reply mine", labels()); shot("cr-myreplymenu") }
            else if (step === 10) { h.messageMenuNow().close(); if (theirs) { chatBackend.reportResult = ""; h.reportDialogNow().message = theirs; h.reportDialogNow().open() } }
            else if (step === 11) { console.warn("CHROWS report open", h.reportDialogNow().opened); shot("cr-report") }
            // Cancel: the report is never sent.
            else if (step === 12) { h.reportDialogNow().close(); console.warn("CHROWS report cancelled", JSON.stringify(chatBackend.reportResult)) }
            else if (step === 13 && post) h.shareToOutlookNow().start(post)
            else if (step === 19) {
                const d = h.shareToOutlookNow().dialog
                console.warn("CHROWS sto", JSON.stringify({ thread: h.chatId, events: h.shareToOutlookNow().events, dialog: d ? JSON.parse(d.stateForTest()).events : null }))
                shot("cr-sto")
            }
            else if (step === 20) h.shareToOutlookNow().close()
            else if (step === 22) { console.warn("CHROWS sto closed", JSON.stringify(h.shareToOutlookNow().events)); if (theirs || post) h.openImmersiveReader(theirs || post) }
            else if (step === 27) { console.warn("CHROWS ir", h.immersiveReaderNow().stateForTest()); shot("cr-ir") }
            else if (step === 28) h.immersiveReaderNow().close()
            else if (step === 29) { rail.current = "chat"; chatList.openQuick("reminders") }
            else if (step === 32) {
                const items = JSON.parse(chatBackend.remindersJson || "[]")
                console.warn("CHROWS reminders", JSON.stringify(items.map(r => ({ channel: r.channel, topic: r.topic, chain: r.reply_chain === r.message_id ? "post" : "reply", subject: r.parent_subject, sender: r.sender, preview: (r.preview || "").slice(0, 40), due: r.is_due, completed: r.completed > 0 }))))
                shot("cr-reminders")
            }
            else if (step === 33) Qt.quit()
            step++
        }
    }
    ]
}
