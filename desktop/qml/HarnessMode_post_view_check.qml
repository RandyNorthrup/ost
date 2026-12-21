// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --post-view-check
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

    // --post-view-check[=schedule] --shots=<dir> [--reply-post=<text>]
    // (TASK-0442, TASK-0448): opens the post holding <text> ("OST TEST 420
    // post" by default) in OST Test Team > OST test channel in the post
    // view and in a 588 x 493 thread window (Teams' pop-out size), and
    // logs each one's replies as drawn (PVCHECK lines: id, deleted,
    // tombstone, scheduled, place in the card); pictures pvcheck-*. With
    // =schedule it first schedules "OST TEST 448 scheduled reply in a
    // narrow window" for the next 8:00 AM from the posts list's reply
    // box, logs and pictures it in both, then cancels it (SC after: none
    // left) and logs and pictures the tombstone it leaves (… after).
    Timer {
        readonly property string mode: { const a = Qt.application.arguments.find(a => a === "--post-view-check" || a.startsWith("--post-view-check=")); return a === undefined ? "" : a === "--post-view-check" ? "view" : a.slice(18) }
        running: Qt.application.arguments.some(a => a === "--post-view-check" || a.startsWith("--post-view-check=")) && mode.length > 0 && backend.signedIn && chatBackend.teamsJson.length > 2
        interval: 2000; repeat: true
        property int step: 0
        property int waited: 0
        property string post: ""
        property var tw: null
        onTriggered: {
            const args = Qt.application.arguments
            const arg = k => { var a = args.find(a => a.startsWith(k + "=")); return a ? a.slice(k.length + 1) : "" }
            const dir = (arg("--shots") || "/tmp") + "/"
            const team = JSON.parse(chatBackend.teamsJson).find(t => t.name === "OST Test Team")
            const channel = team ? team.channels.find(c => c.name === "OST test channel") : null
            if (!channel) { console.warn("PVCHECK no channel"); Qt.quit(); return }
            const cp = conversation.channelPostsForTest()
            const text = "OST TEST 448 scheduled reply in a narrow window"
            const ours = () => JSON.parse(chatBackend.windowScheduledJson || "[]").concat(JSON.parse(chatBackend.scheduledJson || "[]")).filter(s => String(s.conversation) === channel.id + ";messageid=" + post && (s.message.text || "").indexOf(text) >= 0)
            const tail = rows => rows.slice(-4)
            if (step === 0) { rail.current = "chat"; chatBackend.selectChat(channel.id, channel.name); step++; return }
            if (step === 1) {
                const want = (arg("--reply-post") || "OST TEST 420 post").replace(/~/g, " ")
                const posts = cp.posts.filter(g => g.post && !g.post.deleted && (g.post.text || "").indexOf(want) >= 0)
                if ((!conversation.postsLayout || !posts.length) && waited++ < 15) return
                if (!posts.length) { console.warn("PVCHECK no post"); Qt.quit(); return }
                post = posts[posts.length - 1].id
                waited = 0; step = mode === "schedule" ? 2 : 10; return
            }
            if (step === 2) { cp.openReplyForTest(post); step++; return }
            if (step === 3) { const b = cp.replyBoxForTest(post); b.scheduleAt = b.nextEight() + (b.nextEight() - Date.now() < 3600000 ? 86400000 : 0); b.insertText(text); step++; return }
            if (step === 4) { cp.replyBoxForTest(post).trySubmit(); step++; return }
            if (step === 5) {
                const s = ours()
                if (!s.length) { if (waited++ > 20) { console.warn("PVCHECK SC none"); Qt.quit() } return }
                console.warn("PVCHECK SC pending", JSON.stringify(s.map(x => ({ id: x.id, conversation: x.conversation, at: new Date(x.send_at_ms).toISOString() }))))
                waited = 0; step = 10; return
            }
            if (step === 10) { tw = conversation.openThreadWindow({ id: post }); tw.width = 588; tw.height = 493; conversation.openPostView(post); step++; return }
            if (step === 14) {
                const pv = conversation.postViewForTest()
                console.warn("PVCHECK thread", JSON.stringify(tail((tw.thread || []).map(m => ({ id: m.id, deleted: !!m.deleted, kind: m.kind, text: (m.text || "").slice(0, 40) })))))
                console.warn("PVCHECK window", tw.width, tw.height, JSON.stringify(tail(tw.viewForTest().replyRowsForTest())))
                // TASK-0447: Open Copilot in the window's header, and why.
                const cs = JSON.parse(chatBackend.composeCopilotJson || "{}")
                const heads = []
                const walk = it => { for (var k of it.children) { if (k.visible && k.Accessible && k.Accessible.name && k.width > 0 && k.width < 140 && k.height > 20 && k.height < 40 && k.mapToItem(tw.contentItem, 0, 0).y < 100) heads.push(k.Accessible.name); walk(k) } }
                walk(tw.contentItem)
                console.warn("PVCHECK copilot", JSON.stringify({ licensed: cs.licensed, channel: cs.channel, channelPost: cs.channelPost,
                    licensedFlag: backend.ecsSetting("copilot", "enableBizChatCopilotInChannelLicensed"), unlicensedFlag: backend.ecsSetting("copilot", "enableBizChatCopilotInChannelUnlicensed"),
                    l2: backend.ecsSetting("channels", "enableChannelCopilotInL2Header"), header: heads }))
                if (pv) console.warn("PVCHECK postview", pv.width, JSON.stringify(tail(pv.replyRowsForTest())))
                const f = tw.flickForTest(); f.contentY = Math.max(0, f.contentHeight - f.height)
                if (pv) { const pf = pv.flickForTest(); pf.contentY = Math.max(0, pf.contentHeight - pf.height) }
            }
            if (step === 16) { tw.contentItem.grabToImage(r => r.saveToFile(dir + "pvcheck-window.png")); window.contentItem.grabToImage(r => r.saveToFile(dir + "pvcheck-postview.png")) }
            if (step === 17 && mode === "schedule") { for (const x of ours()) chatBackend.cancelScheduled(x.id) }
            // (Cancelled: Teams' tombstone stays where the reply was.)
            if (step === 21 && mode === "schedule") {
                console.warn("PVCHECK SC after", JSON.stringify(ours().map(x => x.id)))
                const pv = conversation.postViewForTest()
                console.warn("PVCHECK window after", JSON.stringify(tail(tw.viewForTest().replyRowsForTest())))
                if (pv) console.warn("PVCHECK postview after", JSON.stringify(tail(pv.replyRowsForTest())))
                const g = cp.posts.find(g => g.id === post)
                console.warn("PVCHECK list after", JSON.stringify(g ? g.replies.slice(-3).map(m => ({ id: m.id, deleted: !!m.deleted, mine: !!m.mine, undoable: !!m.undoable })) : null))
                const f = tw.flickForTest(); f.contentY = Math.max(0, f.contentHeight - f.height)
                if (pv) { const pf = pv.flickForTest(); pf.contentY = Math.max(0, pf.contentHeight - pf.height) }
            }
            if (step === 23 && mode === "schedule") { tw.contentItem.grabToImage(r => r.saveToFile(dir + "pvcheck-window-after.png")); window.contentItem.grabToImage(r => r.saveToFile(dir + "pvcheck-postview-after.png")) }
            if (step === 25) { tw.close(); console.warn("PVCHECK done"); Qt.quit(); return }
            step++
        }
    }
    ]
}
