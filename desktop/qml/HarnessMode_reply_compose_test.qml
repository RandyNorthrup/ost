// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --reply-compose-test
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

    // --reply-compose-test --shots=<dir> [--reply-channel=<name>]
    // [--reply-send [--reply-file=<path>] [--reply-picture=<png>]] (TASK-0417): a posts channel's
    // Reply in thread (OST Test Team > "OST test channel 2" by default) on
    // its newest post: REPLY lines with the row's geometry (closed, open,
    // formatting bar), its tools, the @ picker's rows ("@", "@OST"), two
    // boxes open at once, Esc with a draft and empty, Discard, a click
    // beside the posts; pictures reply-<step>. --reply-send then sends a
    // formatted reply with a mention of OST Test 2 (and the file) and logs
    // it as it came back (SENT).
    Timer {
        running: Qt.application.arguments.indexOf("--reply-compose-test") >= 0 && backend.signedIn && chatBackend.teamsJson.length > 2
        interval: 2000; repeat: true
        property int step: 0
        property int waited: 0
        property string post: ""
        property string other: ""
        property string sentAt: ""
        onTriggered: {
            const args = Qt.application.arguments
            const arg = k => { var a = args.find(a => a.startsWith(k + "=")); return a ? a.slice(k.length + 1) : "" }
            const dir = (arg("--shots") || "/tmp") + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + "reply-" + n + ".png"))
            const team = JSON.parse(chatBackend.teamsJson).find(t => t.name === "OST Test Team")
            const channel = team ? team.channels.find(c => c.name === (arg("--reply-channel") || "OST test channel 2")) : null
            if (!channel) { console.warn("REPLY no channel"); Qt.quit(); return }
            const cp = conversation.channelPostsForTest()
            const box = id => cp.replyBoxForTest(id)
            const log = (tag, id) => {
                var b = box(id)
                console.warn("REPLY", tag, JSON.stringify(Object.assign({ post: id, geometry: cp.replyGeometryForTest(id), focus: cp.replyFocus,
                    text: b ? b.plainText() : null, hint: b ? !b.empty : null,
                    tools: b ? b.toolModel.map(t => t.id).concat(b.endModel.map(t => t.id)) : null })))
            }
            if (step === 0) { rail.current = "chat"; chatBackend.selectChat(channel.id, channel.name); step++; return }
            if (step === 1) {
                const posts = cp.posts.filter(g => g.post && !g.post.deleted && g.post.kind !== "call")
                if ((!conversation.postsLayout || posts.length < 2) && waited++ < 15) return
                post = posts[posts.length - 1].id; other = posts[posts.length - 2].id
                cp.showPost(post)
                step++; return
            }
            // One action per tick, in order (the list from step 2 on).
            const acts = [
                () => { log("closed", post); shot("closed") },
                () => cp.openReplyForTest(post),
                () => { log("open", post); shot("open") },
                () => box(post).mentionForTest("@"),
                () => { console.warn("REPLY mention bare", JSON.stringify(box(post).mentionRowsForTest()), "roster", box(post).mentionRoster); shot("at-bare") },
                () => box(post).mentionForTest("OST"),
                () => { console.warn("REPLY mention OST", JSON.stringify(box(post).mentionRowsForTest())); shot("at-OST") },
                () => { box(post).clearForTest(); box(post).formatting = true },
                () => { log("formatting", post); shot("formatting") },
                () => { box(post).formatting = false; box(post).mentionForTest("OST TEST 417 draft") },
                () => { log("draft", post); shot("draft") },
                // Two at once: the draft stays while the other is open.
                () => cp.openReplyForTest(other),
                () => { log("two-draft", post); log("two-empty", other); shot("two") },
                // Esc: the empty one closes; the one with a draft stays.
                () => { cp.escapeReply(other); cp.escapeReply(post) },
                () => { log("esc-empty", other); log("esc-draft", post); shot("esc") },
                // Discard asks, then closes it.
                () => { box(post).formatting = true; box(post).discardForTest() },
                () => shot("discard"),
                () => box(post).confirmDiscardForTest(),
                () => { log("discarded", post); cp.openReplyForTest(post) },
                // A click beside the posts closes the focused empty box.
                () => { log("reopened", post); cp.gutterTapForTest() },
                () => { log("gutter", post); if (args.indexOf("--reply-send") < 0) Qt.quit() },
                () => { var b = cp.openReplyForTest(post); b.setHtml("<b>OST TEST 417</b> <i>L1 reply from OST</i> to "); b.mentionForTest("@") },
                () => box(post).mentionForTest("OST Test 2"),
                () => {
                    var b = box(post)
                    console.warn("REPLY send rows", JSON.stringify(b.mentionRowsForTest()))
                    b.pickMentionForTest(0)
                    var f = arg("--reply-file")
                    if (f) b.files = [f]
                    // A pasted picture (uploaded to the media store first).
                    var pic = arg("--reply-picture")
                    if (pic) b.pictureForTest(pic, 64, 64)
                },
                () => { log("before-send", post); shot("before-send") },
                () => { sentAt = String(Date.now()); box(post).trySubmit() },
                () => { log("sent", post); shot("sent") }
            ]
            if (step - 2 < acts.length) { acts[step - 2](); step++; return }
            // The reply as it came back.
            if (sentAt === "done") { Qt.quit(); return }
            const r = JSON.parse(chatBackend.messagesJson || "[]").filter(m => m.root_id === post && m.id !== post && /OST TEST 417/.test(m.text || "") && Number(m.id) >= Number(sentAt) - 60000)
            if (r.length) {
                const m = r[r.length - 1]
                console.warn("SENT", JSON.stringify(m).slice(0, 3000))
                shot("arrived")
                sentAt = "done"
            } else if (waited++ > 40) { console.warn("SENT none"); Qt.quit() }
        }
    }
    ]
}
