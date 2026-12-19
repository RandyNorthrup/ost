// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --undo-mention-test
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

    // --undo-mention-test --shots=<dir> (TASK-0416, TASK-0418). In OST Test
    // Team: the @ picker's rows (MENTION lines; pictures at-<where>-<query>)
    // for Teams' queries in "OST test channel"'s compose and in a thread of
    // "OST threads test" shown as a chat; then posts "OST TEST 416 OST undo
    // post <time>" in "OST test channel", replies "OST TEST 416 OST undo
    // reply <time>", deletes the reply, then the post (UNDO lines: the Undo buttons and
    // where they sit in the card; pictures undo-*), opens the post's view
    // (Followed threads'), and restores the reply and the post with their Undo
    // buttons (RESTORED lines). Deletes only what it posted. --undo-only
    // skips the @ part; --undo-restore=<id,…> first restores your messages
    // an earlier run left deleted. The @ rows are also checked in a post's
    // Reply in thread box.
    Timer {
        running: Qt.application.arguments.indexOf("--undo-mention-test") >= 0 && backend.signedIn && chatBackend.teamsJson.length > 2
        interval: 2500; repeat: true
        property int step: 0
        property int waited: 0
        property string threadsRoot: ""
        property string postId: ""
        property string replyId: ""
        readonly property string runTag: Qt.formatTime(new Date(), "hhmmss")
        property var replyBox: null
        property var restore: ((Qt.application.arguments.find(a => a.startsWith("--undo-restore=")) || "").slice(15)).split(",").filter(s => /^[0-9]+$/.test(s))
        readonly property var postQueries: ["OST", "chan", "gen", "team", "test", "2"]
        readonly property var threadQueries: ["OST", "chan", "gen", "team", ""]
        function undoButtons(rootItem) {
            const out = []
            const walk = it => {
                for (var c of it.children) {
                    if (c.visible && c.tombX !== undefined && c.messageId !== undefined) {
                        var card = c.parent
                        while (card && card.objectName !== "postCard") card = card.parent
                        var p = card ? c.mapToItem(card, 0, 0) : Qt.point(c.x, c.y)
                        out.push({ id: c.messageId, x: Math.round(p.x * 10) / 10, y: Math.round(p.y * 10) / 10, w: Math.round(c.width * 10) / 10, h: c.height, tombX: c.tombX, text: c.text, underline: c.font.underline, weight: c.font.weight, color: String(c.color), item: c })
                    }
                    if (c.visible) walk(c)
                }
            }
            walk(rootItem)
            return out
        }
        onTriggered: {
            const dir = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=/tmp").slice(8) + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + n + ".png"))
            const team = JSON.parse(chatBackend.teamsJson).find(t => t.name === "OST Test Team")
            const ch = team ? team.channels.find(c => c.name === "OST test channel") : null
            const threads = team ? team.channels.find(c => c.name === "OST threads test") : null
            if (!ch || !threads) { console.warn("UNDO no channel"); Qt.quit(); return }
            const p = t => "<p>" + t + "</p>"
            // (Sent: its server id, not the client id it shows under until then.)
            const mine = t => JSON.parse(chatBackend.messagesJson || "[]").filter(m => m.mine && (m.text || "").indexOf(t) >= 0 && /^[0-9]+$/.test(String(m.id)) && m.id !== m.client_message_id && !m.send_state).pop() || null
            const report = (tag, buttons) => console.warn("UNDO", tag, JSON.stringify(buttons.map(b => { var o = Object.assign({}, b); delete o.item; return o })))
            // Each query: typed, then its rows and a picture, then cleared.
            const ask = (base, queries, c, where) => {
                var i = Math.floor((step - base) / 2)
                if (i >= queries.length) { c.clearForTest(); return false }
                if ((step - base) % 2 === 0) { c.clearForTest(); c.focusEditor(); c.mentionForTest("@" + queries[i]) }
                else { console.warn("MENTION", where, JSON.stringify("@" + queries[i]), JSON.stringify(c.mentionRowsForTest())); shot("at-" + where + "-" + (queries[i] || "bare")) }
                return true
            }
            if (step > 400) { console.warn("UNDO timed out"); Qt.quit(); return }
            if (step === 0) { rail.current = "chat"; chatBackend.selectChat(ch.id, ch.name); step = Qt.application.arguments.indexOf("--undo-only") >= 0 ? 70 : 1; return }
            if (step === 1) { conversation.posting = true; step = 10; return }
            if (step >= 10 && step < 24) { if (ask(10, postQueries, conversation.composeForTest(), "posts")) { step++; return } conversation.posting = false; step = 24; return }
            // A post's Reply in thread box (TASK-0417's ComposeBox) offers the same.
            if (step === 24) {
                const cp = conversation.channelPostsForTest()
                const g = cp.posts.filter(g => g.post && !g.post.deleted && g.post.kind === "message").pop()
                replyBox = g ? cp.openReply(g.id) : null
                console.warn("MENTION reply box", g ? g.id : "none", !!replyBox)
                step = replyBox ? 25 : 40; return
            }
            if (step >= 25 && step < 40) { if (ask(25, ["OST", "chan", "gen"], replyBox, "reply")) { step++; return } conversation.channelPostsForTest().closeReply(replyBox.postId); replyBox = null; step = 40; return }
            if (step === 40) { chatBackend.selectChat(threads.id, threads.name); step++; return }
            if (step === 41) {
                const roots = JSON.parse(chatBackend.messagesJson || "[]").filter(m => m.kind === "message" && (!m.root_id || m.root_id === m.id) && !m.deleted)
                if (!roots.length && waited++ < 8) return
                threadsRoot = roots.length ? roots[roots.length - 1].id : ""
                chatList.quickOpen = "followed"
                quickView.threadPick = { thread_id: threads.id, reply_chain: threadsRoot, channel: true }
                step = 50; return
            }
            if (step >= 50 && step < 70) { if (ask(50, threadQueries, followedChat.composeForTest(), "thread")) { step++; return } step = 70; return }
            if (step === 70) { quickView.threadPick = null; chatList.quickOpen = ""; chatBackend.selectChat(ch.id, ch.name); waited = 0; step++; return }
            // (--undo-restore=<id,…>: first restore what an earlier run left
            // deleted, by id; ours only.)
            if (step === 71 && restore.length) {
                const shown = JSON.parse(chatBackend.messagesJson || "[]")
                if (!restore.every(id => shown.some(m => m.id === id)) && waited++ < 8) return
                for (const id of restore) if (shown.some(m => m.id === id && m.deleted && m.mine)) chatBackend.undoDeleteMessage(id)
                console.warn("UNDO restore", JSON.stringify(restore.map(id => [id, shown.some(m => m.id === id && m.deleted && m.mine)])))
                restore = []; return
            }
            if (step === 71) { chatBackend.sendChannelPost(ch.id, p("OST TEST 416 OST undo post " + runTag), "[]", ""); step++; return }
            if (step >= 72 && step < 90) {
                const m = mine("OST TEST 416 OST undo post " + runTag)
                if (m) { postId = m.id; chatBackend.sendThreadReply(ch.id, postId, p("OST TEST 416 OST undo reply " + runTag), "[]", "", false); step = 90 } else step++
                return
            }
            if (step >= 90 && step < 110) {
                const r = mine("OST TEST 416 OST undo reply " + runTag)
                console.warn("UNDO posted", postId, r ? r.id : "pending")
                if (r) { replyId = r.id; chatBackend.deleteMessage(replyId); step = 110 } else step++
                return
            }
            if (step === 112) {
                const cp = conversation.channelPostsForTest()
                cp.repliesForTest(postId)
                report("list reply deleted", undoButtons(cp.undoRootForTest())); shot("undo-list-reply"); chatBackend.deleteMessage(postId); step++; return
            }
            if (step === 115) {
                const cp = conversation.channelPostsForTest()
                cp.repliesForTest(postId)
                report("list both deleted", undoButtons(cp.undoRootForTest())); shot("undo-list-both")
                step++; return
            }
            if (step === 116) {
                chatList.quickOpen = "followed"
                quickView.threadPick = { thread_id: ch.id, reply_chain: postId, channel: true }
                waited = 0; step++; return
            }
            const inView = () => needFollowedPost().thread.filter(m => m.id === postId || m.id === replyId).map(m => [m.id, !!m.deleted, !!m.undoable])
            if (step === 117) {
                const v = inView()
                if (v.length < 2 && waited++ < 12) return
                console.warn("UNDO post view", needFollowedPost().visible, JSON.stringify(v), JSON.stringify(needFollowedPost().stateForTest()))
                step++; return
            }
            if (step === 118) {
                const b = undoButtons(needFollowedPost().undoRootForTest())
                report("post view both deleted", b); shot("undo-view-both")
                const r = b.find(x => x.id === replyId)
                if (r) r.item.restore()
                waited = 0; step++; return
            }
            if (step === 119) {
                const v = inView()
                if (v.some(x => x[0] === replyId && x[1]) && waited++ < 8) return
                console.warn("RESTORED reply (post view)", JSON.stringify(v))
                step++; return
            }
            if (step === 121) {
                const b = undoButtons(needFollowedPost().undoRootForTest())
                report("post view post deleted", b); shot("undo-view-reply-restored")
                const q = b.find(x => x.id === postId)
                if (q) q.item.restore()
                waited = 0; step++; return
            }
            if (step === 122) {
                const v = inView()
                if (v.some(x => x[0] === postId && x[1]) && waited++ < 8) return
                console.warn("RESTORED post (post view)", JSON.stringify(v))
                step++; return
            }
            if (step === 124) {
                shot("undo-view-restored")
                step++; return
            }
            if (step === 125) {
                quickView.threadPick = null; chatList.quickOpen = ""
                chatBackend.selectChat(ch.id, ch.name)
                step++; return
            }
            if (step === 128) {
                const cp = conversation.channelPostsForTest()
                const r = cp.repliesForTest(postId)
                console.warn("RESTORED list", JSON.stringify(r ? [r.post && [r.post.id, !!r.post.deleted], r.replies.map(x => [x.id, !!x.deleted])] : null))
                report("list after restore", undoButtons(cp.undoRootForTest())); shot("undo-list-restored")
                step++; return
            }
            if (step === 130) {
                Qt.quit(); return
            }
            step++
        }
    }
    ]
}
