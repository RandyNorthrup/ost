// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --tombstone-mention-test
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

    // --tombstone-mention-test --shots=<dir> (TASK-0410, TASK-0413): OST
    // Test Team > General's posts with tombstones (TOMB lines; pictures
    // tomb-<post id>), then the @ picker's rows (MENTION lines; pictures
    // at-<where>-<bare|OST>) in the posts channel's compose, Activity's post
    // view, a Followed thread's post view, the threads channel "OST threads
    // test" and its thread shown as a chat. Nothing is sent.
    Timer {
        running: Qt.application.arguments.indexOf("--tombstone-mention-test") >= 0 && backend.signedIn && chatBackend.teamsJson.length > 2
        interval: 2500; repeat: true
        property int step: 0
        property int waited: 0
        property var tombs: []
        property string designRoot: ""
        property string threadsRoot: ""
        onTriggered: {
            const dir = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=/tmp").slice(8) + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + n + ".png"))
            const team = JSON.parse(chatBackend.teamsJson).find(t => t.name === "OST Test Team")
            const general = team ? team.channels.find(c => c.general) : null
            const threads = team ? team.channels.find(c => c.name === "OST threads test") : null
            if (!general) { console.warn("TOMB no channel"); Qt.quit(); return }
            const rows = (where, c) => console.warn("MENTION", where, JSON.stringify(c ? c.mentionRowsForTest() : null), "roster", c ? c.mentionRoster : "")
            // (Each compose: "@", then "@OST", then cleared.)
            const atSteps = (base, where, c, before) => {
                if (step === base) { if (before) before(); return true }
                if (step === base + 1) { c.clearForTest(); c.focusEditor(); c.mentionForTest("@"); return true }
                if (step === base + 2) { rows(where + " bare", c); shot("at-" + where + "-bare"); c.mentionForTest("OST"); return true }
                if (step === base + 3) { rows(where + " OST", c); shot("at-" + where + "-OST"); c.clearForTest(); return true }
                return false
            }
            if (step === 0) { rail.current = "chat"; chatBackend.selectChat(general.id, general.name); step++; return }
            if (step === 1) {
                const cp = conversation.channelPostsForTest()
                if (cp.posts.length === 0 && waited++ < 12) return
                tombs = cp.posts.filter(g => (g.post && g.post.deleted) || g.replies.some(r => r.deleted))
                const design = cp.posts.find(g => g.post && g.post.scheduled_meeting && /Design review/.test(g.post.scheduled_meeting.title || ""))
                designRoot = design ? design.id : (tombs.length ? tombs[0].id : "")
                console.warn("TOMB posts", cp.posts.length, "with tombstones", tombs.length, "design", designRoot)
                step = 100; return
            }
            if (step >= 100 && step < 100 + 2 * tombs.length) {
                const i = Math.floor((step - 100) / 2), g = tombs[i]
                const cp = conversation.channelPostsForTest()
                if ((step - 100) % 2 === 0) {
                    const r = cp.repliesForTest(g.id)
                    console.warn("TOMB", g.id, JSON.stringify({ post: g.post ? [g.post.sender, !!g.post.deleted, (g.post.text || "").slice(0, 40)] : null, replies: g.replies.map(x => [x.sender, !!x.deleted, (x.text || "").slice(0, 30)]), line: r.line }))
                } else shot("tomb-" + g.id)
                step++; return
            }
            if (step >= 100 && step < 200) { step = 200; return }
            // The posts channel's compose (Post in channel).
            if (atSteps(200, "posts", conversation.composeForTest(), () => { conversation.posting = true })) { step++; return }
            if (step === 204) { conversation.posting = false; step = 210; return }
            // Activity's post view of the Design review post.
            if (atSteps(210, "activity", needActivityPost().composeForTest(), () => {
                rail.current = "activity"; activityView.selectedId = "t410"
                window.activityPost = window.activityPostOf({ thread_id: general.id, reply_chain: designRoot, message_id: designRoot })
            })) { step++; return }
            // A Followed thread's post view.
            if (atSteps(214, "followed", needFollowedPost().composeForTest(), () => {
                window.activityPost = null; activityView.selectedId = ""; rail.current = "chat"; chatList.quickOpen = "followed"
                quickView.threadPick = { thread_id: general.id, reply_chain: designRoot, channel: true }
            })) { step++; return }
            if (step === 218) { quickView.threadPick = null; chatList.quickOpen = ""; if (!threads) { Qt.quit(); return } chatBackend.selectChat(threads.id, threads.name); step = 220; waited = 0; return }
            // The threads channel's compose, then its thread as a chat.
            if (atSteps(220, "threads", conversation.composeForTest(), null)) { step++; return }
            if (step === 224) {
                const roots = JSON.parse(chatBackend.messagesJson || "[]").filter(m => m.kind === "message" && !m.root_id || m.root_id === m.id)
                threadsRoot = roots.length ? roots[roots.length - 1].id : ""
                chatList.quickOpen = "followed"
                quickView.threadPick = { thread_id: threads.id, reply_chain: threadsRoot, channel: true }
                step = 225; return
            }
            if (atSteps(225, "threads-thread", followedChat.composeForTest(), null)) { step++; return }
            if (step === 229) { quickView.threadPick = null; chatList.quickOpen = ""; Qt.quit() }
            step++
        }
    }
    ]
}
