// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --reply-extras-test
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

    // --reply-extras-test=<menu|important|schedule|loop|clip|meetnow|postview|threadlog|cards|windows>
    // --shots=<dir> [--reply-channel=<name>] [--reply-post=<text>]
    // (TASK-0420): Reply in thread on the newest post holding <text> ("OST
    // TEST 420 post" by default) in OST Test Team > <name> ("OST test
    // channel"): REPLYX lines with the box's tools and its + menu, delivery
    // options and schedule items (pictures replyx-*). Then, by mode:
    // important sends an Important reply; schedule schedules one for the
    // next 8:00 AM, logs it waiting in its thread and cancels it (unless
    // --reply-keep); loop sends one with a Loop component; clip records a
    // 4 s silent clip on linuxlt's test camera A and sends it; meetnow
    // opens Meet Now's pre-join and, with --reply-meet-join, joins without
    // audio or camera, stays 30 s and ends the meeting. SENT lines log the
    // reply as it came back.
    Timer {
        readonly property string mode: (Qt.application.arguments.find(a => a.startsWith("--reply-extras-test=")) || "").slice(20)
        running: mode.length > 0 && backend.signedIn && chatBackend.teamsJson.length > 2
        interval: 2000; repeat: true
        property int step: 0
        property int waited: 0
        property string post: ""
        property string sentAt: ""
        property string draft: ""
        property var rec: null
        onTriggered: {
            const args = Qt.application.arguments
            const arg = k => { var a = args.find(a => a.startsWith(k + "=")); return a ? a.slice(k.length + 1) : "" }
            const dir = (arg("--shots") || "/tmp") + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + "replyx-" + n + ".png"))
            const log = (...a) => console.warn("REPLYX", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const team = JSON.parse(chatBackend.teamsJson).find(t => t.name === "OST Test Team")
            const channel = team ? team.channels.find(c => c.name === (arg("--reply-channel") || "OST test channel").replace(/~/g, " ")) : null
            if (!channel) { log("no channel"); Qt.quit(); return }
            const cp = conversation.channelPostsForTest()
            const box = () => cp.replyBoxForTest(post)
            const mine = () => JSON.parse(chatBackend.scheduledJson || "[]").filter(s => String(s.conversation).indexOf(";messageid=" + post) > 0 && /OST TEST 420/.test(s.message.text || ""))
            const text = { important: "OST TEST 420 important reply from OST", schedule: "OST TEST 420 scheduled reply from OST", loop: "OST TEST 420 reply with a Loop component from OST", clip: "OST TEST 420 reply with a video clip from OST" }[mode] || ""
            if (step === 0) { rail.current = "chat"; chatBackend.selectChat(channel.id, channel.name); step++; return }
            if (step === 1) {
                const want = (arg("--reply-post") || "OST TEST 420 post").replace(/~/g, " ")
                const posts = cp.posts.filter(g => g.post && !g.post.deleted && (g.post.text || "").indexOf(want) >= 0)
                if ((!conversation.postsLayout || !posts.length) && waited++ < 15) return
                if (!posts.length) { log("no post"); Qt.quit(); return }
                post = posts[posts.length - 1].id
                cp.showPost(post)
                waited = 0; step++; return
            }
            // threadlog: the post's thread as OST has it (its call events).
            if (mode === "threadlog") {
                if (waited++ < 3) return
                const r = JSON.parse(chatBackend.messagesJson || "[]").filter(m => m.root_id === post || m.id === post)
                log("thread", r.map(m => ({ id: m.id, kind: m.kind, time: m.time, text: (m.text || "").slice(0, 60), call: m.call_state, secs: m.call_seconds })))
                shot("threadlog"); Qt.quit(); return
            }
            // postview: the post's view (See details) and its reply box.
            if (mode === "postview") {
                const pv = () => conversation.postViewForTest()
                const pb = () => pv() ? pv().composeForTest() : null
                if (step === 2) conversation.openPostView(post)
                else if (step === 4) { log("postview tools", pb().toolModel.map(t => t.id + (t.disabled ? " (disabled)" : ""))); pb().plusForTest() }
                else if (step === 5) { log("postview plus", pb().plusFlyoutForTest().items.map(i => i.label)); shot("postview-plus") }
                else if (step === 6) { pb().closePlusForTest(); pb().deliveryForTest() }
                else if (step === 7) { const d = pb().deliveryPopupForTest(); log("postview delivery", { w: d.width, h: d.height }); shot("postview-delivery"); d.close() }
                else if (step === 8) { pb().importance = "high"; pb().insertText("OST TEST 420 important reply from OST's post view"); sentAt = String(Date.now()) }
                else if (step === 9) pb().trySubmit()
                else if (step > 9) {
                    const r = JSON.parse(chatBackend.messagesJson || "[]").filter(m => m.root_id === post && /post view/.test(m.text || "") && !String(m.id).startsWith("lie"))
                    if (!r.length) { if (waited++ > 30) { log("SENT none"); Qt.quit() } ; step++; return }
                    console.warn("SENT", JSON.stringify(r[r.length - 1]).slice(0, 1200)); shot("postview-sent"); Qt.quit()
                }
                step++; return
            }
            // cards (TASK-0424): the post's Loop component and clip replies
            // in the posts list, the post view and a thread window
            // (pictures replyx-cards-*); CARDS lines with what each draws.
            if (mode === "cards") {
                const parts = m => {
                    var out = []
                    for (var p of m.flow || []) if (p.video !== undefined) out.push("clip " + JSON.stringify(((m.videos || [])[p.video] || {}).duration))
                    for (var c of m.cards || []) if (c.content_type === "application/vnd.microsoft.card.fluidEmbedCard") out.push("loop " + String((c.content || {}).componentUrl || "").slice(0, 60))
                    return out
                }
                if (step === 2) {
                    const g = cp.posts.find(g => g.id === post)
                    for (const r of g ? g.replies : []) if (parts(r).length) log("list reply", r.id, (r.text || "").slice(0, 60), parts(r))
                    shot("cards-list")
                } else if (step === 4) conversation.openPostView(post)
                else if (step === 7) {
                    const pv = conversation.postViewForTest()
                    for (const r of pv ? pv.replies : []) if (parts(r).length) log("postview reply", r.id, parts(r))
                    pv.flickForTest().contentY = pv.flickForTest().contentHeight / 3
                } else if (step === 9) shot("cards-postview-1")
                else if (step === 10) conversation.postViewForTest().flickForTest().contentY = conversation.postViewForTest().flickForTest().contentHeight * 2 / 3
                else if (step === 12) shot("cards-postview-2")
                else if (step === 13) { rec = conversation.openThreadWindow({ id: post }); rec.width = 900; rec.height = 900 }
                else if (step === 17) { const f = rec.flickForTest(); f.contentY = Math.max(0, f.contentHeight - f.height) ; }
                else if (step === 19) rec.contentItem.grabToImage(r => r.saveToFile(dir + "replyx-cards-window.png"))
                else if (step >= 21) { rec.close(); Qt.quit(); return }
                step++; return
            }
            // windows (TASK-0424): a reply scheduled from the posts list
            // waits at the end of its thread in the post view, a thread
            // window and the channel window; it's edited there with the main
            // window on another channel, then cancelled. Pictures
            // replyx-win-*; WIN lines; SC lines as the schedule mode's.
            if (mode === "windows") {
                const wtext = "OST TEST 424 scheduled reply from OST"
                const ours = () => JSON.parse(chatBackend.windowScheduledJson || "[]").filter(s => String(s.conversation) === channel.id + ";messageid=" + post && /OST TEST 424/.test(s.message.text || ""))
                const shownIn = list => (list || []).filter(m => !!m.scheduled_at && /OST TEST 424/.test(m.text || "")).map(m => ({ id: m.id, text: m.text, at: new Date(m.scheduled_at).toISOString() }))
                if (!rec) rec = {}
                if (step === 2) cp.openReplyForTest(post)
                else if (step === 3) { const b = box(); b.scheduleAt = b.nextEight() + (b.nextEight() - Date.now() < 3600000 ? 86400000 : 0); b.insertText(wtext) }
                else if (step === 4) box().trySubmit()
                else if (step === 5) { rec.tw = conversation.openThreadWindow({ id: post }); rec.cw = window.openChannelWindow(channel.id); rec.cw.height = 1000; conversation.openPostView(post) }
                else if (!draft) {
                    const s = ours()
                    if (!s.length) { if (waited++ > 30) { log("SC none"); Qt.quit() } ; return }
                    draft = s[0].id; waited = 0
                    log("SC pending", s.map(x => ({ id: x.id, conversation: x.conversation, at: new Date(x.send_at_ms).toISOString(), text: x.message.text })))
                } else if (waited === 3) {
                    const pv = conversation.postViewForTest()
                    const g = rec.cw.postsForTest().posts.find(g => g.id === post)
                    console.warn("WIN", "postview", JSON.stringify(shownIn(pv ? pv.replies : [])))
                    console.warn("WIN", "thread window", JSON.stringify(shownIn(rec.tw.replies)))
                    console.warn("WIN", "channel window", JSON.stringify(shownIn(g ? g.replies : [])))
                    const f = rec.tw.flickForTest(); f.contentY = Math.max(0, f.contentHeight - f.height)
                    rec.cw.postsForTest().showPost(post)
                    if (pv) { const pf = pv.flickForTest(); pf.contentY = Math.max(0, pf.contentHeight - pf.height) }
                } else if (waited === 5) {
                    rec.tw.contentItem.grabToImage(r => r.saveToFile(dir + "replyx-win-thread.png"))
                    rec.cw.grabForTest(dir + "replyx-win-channel.png")
                    shot("win-postview")
                } else if (waited === 6) {
                    // The main window on another channel: the windows keep it.
                    const other = team.channels.find(c => c.id !== channel.id)
                    if (other) chatBackend.selectChat(other.id, other.name)
                } else if (waited === 10) {
                    console.warn("WIN", "main on", chatBackend.currentChatId, "thread window", JSON.stringify(shownIn(rec.tw.replies)))
                    // Edit it from the thread window (its Edit, then Done).
                    rec.tw.hostForTest().editingId = "scheduled:" + draft
                } else if (waited === 12) {
                    const s = ours()[0]
                    chatBackend.editScheduled(draft, s.message.client_message_id || "", "<p>OST TEST 424 scheduled reply edited in a thread window</p>", "[]", String(s.send_at_ms), "", "{}")
                    rec.tw.hostForTest().editingId = ""
                } else if (waited === 18) {
                    log("SC edited", ours().map(x => ({ id: x.id, conversation: x.conversation, at: new Date(x.send_at_ms).toISOString(), text: x.message.text })))
                    console.warn("WIN", "thread window after edit", JSON.stringify(shownIn(rec.tw.replies)))
                    rec.tw.contentItem.grabToImage(r => r.saveToFile(dir + "replyx-win-edited.png"))
                } else if (waited === 19) { if (args.indexOf("--reply-keep") >= 0) { Qt.quit(); return } for (const x of ours()) chatBackend.cancelScheduled(x.id) }
                else if (waited === 24) {
                    log("SC after", ours().map(x => x.id))
                    console.warn("WIN", "thread window after delete", JSON.stringify(shownIn(rec.tw.replies)))
                    rec.tw.close(); rec.cw.close(); Qt.quit()
                }
                if (draft) waited++
                step++; return
            }
            const acts = [
                () => cp.openReplyForTest(post),
                () => { log("tools", box().toolModel.map(t => t.id + (t.disabled ? " (disabled)" : "")), "loopAllowed", box().loopAllowed, "channels fluid", backend.ecsSetting("channels", "fluid")); box().plusForTest() },
                () => {
                    var f = box().plusFlyoutForTest(), pb = box().toolForTest("message-extension-flyout-command"), p = pb.mapToItem(null, 0, 0)
                    log("plus", f.items.map(i => i.label), "flyout", [f.x, f.y, f.width, f.height], "button", [p.x, p.y, pb.width, pb.height], "window", window.width)
                    shot("plus")
                },
                () => { box().closePlusForTest(); var d = box().deliveryPopupForTest(); d.anchorItem = box().toolForTest("message-extension-flyout-command"); d.open() },
                () => { var d = box().deliveryPopupForTest(); log("delivery", [d.x, d.y, d.width, d.height]); shot("delivery") },
                () => { box().deliveryPopupForTest().close(); if (mode === "menu") Qt.quit() }
            ]
            if (step - 2 < acts.length) { acts[step - 2](); step++; return }
            const at = step - 2 - acts.length
            const b = box()
            if (mode === "important") {
                if (at === 0) { b.importance = "high"; b.insertText(text) }
                else if (at === 1) { shot("important"); sentAt = String(Date.now()); b.trySubmit() }
                else if (at >= 2) {
                    const r = JSON.parse(chatBackend.messagesJson || "[]").filter(m => m.root_id === post && m.text === text && !String(m.id).startsWith("lie"))
                    if (!r.length) { if (waited++ > 30) { log("SENT none"); Qt.quit() } ; return }
                    console.warn("SENT", JSON.stringify(r[r.length - 1]).slice(0, 2000)); shot("important-sent"); Qt.quit()
                }
            } else if (mode === "schedule") {
                if (at === 0) { b.scheduleAt = b.nextEight(); b.insertText(text) }
                else if (at === 1) { log("tools", b.toolModel.map(t => t.id + (t.disabled ? " (disabled)" : ""))); shot("schedule") }
                else if (at === 2) b.trySubmit()
                else if (at === 3) log("box after", { open: !!box(), text: box() ? box().plainText() : null, scheduleAt: box() ? box().scheduleAt : null })
                else if (!draft) {
                    const s = mine()
                    if (!s.length) { if (waited++ > 30) { log("SC none"); Qt.quit() } ; return }
                    draft = s[0].id
                    log("SC pending", s.map(x => ({ id: x.id, conversation: x.conversation, at: new Date(x.send_at_ms).toISOString(), text: x.message.text })))
                    cp.showPost(post)
                } else if (waited++ === 2) shot("schedule-thread")
                else if (waited === 4) { if (args.indexOf("--reply-keep") >= 0) { Qt.quit(); return } chatBackend.cancelScheduled(draft) }
                else if (waited > 6) { log("SC after", mine().map(x => x.id)); shot("schedule-cancelled"); Qt.quit() }
            } else if (mode === "loop") {
                if (at === 0) b.insertLoop()
                else if (!sentAt) {
                    if (!b.loop || !b.loop.url) { if (waited++ > 40) { log("loop never made", b.loop); Qt.quit() } ; return }
                    log("loop", b.loop); b.insertText(text); shot("loop"); sentAt = String(Date.now()); waited = 0
                    Qt.callLater(() => b.trySubmit())
                } else {
                    const r = JSON.parse(chatBackend.messagesJson || "[]").filter(m => m.root_id === post && (m.text || "").indexOf(text) >= 0 && !String(m.id).startsWith("lie"))
                    if (!r.length) { if (waited++ > 30) { log("SENT none"); Qt.quit() } ; return }
                    if (waited++ < 8) return
                    console.warn("SENT", JSON.stringify(r[r.length - 1]).slice(0, 3000)); shot("loop-sent"); Qt.quit()
                }
            } else if (mode === "clip") {
                // Only ever on the test camera (never the laptop's own), with
                // the microphone muted (and OST_MIC_DEVICE's).
                const testCam = () => rec && rec.cameraList.find(d => d.name === "OST test camera A")
                const onTestCam = () => !!testCam() && rec.cameraOn && rec.cameraId === testCam().path
                if (at === 0) { cp.host.recordClipFor(b) }
                else if (at === 1) {
                    rec = conversation.clipRecorderForTest()
                    rec.testSilent = true
                    // (Its muted microphone too: the instance's virtual one,
                    // never the machine's own; no recording without it.)
                    const vmic = (args.find(a => a.startsWith("--reply-mic=")) || "--reply-mic=").slice(12)
                    const mic = rec.micsForTest().find(m => m.name === vmic || m.id === vmic)
                    if (!mic || args.indexOf("--reply-probe") >= 0) { log(mic ? "mic" : "no virtual mic", vmic, rec.micsForTest()); rec.cameraOn = false; Qt.quit(); return }
                    if (rec.micId !== mic.id) rec.micId = mic.id
                    rec.pickCameraForTest("OST test camera A")
                    if (!onTestCam()) { if (waited++ < 10) step--; else { log("no test camera", rec.stateForTest().cams); rec.cameraOn = false; Qt.quit() } }
                    else waited = 0
                } else if (at === 2) {
                    if (!onTestCam() || !rec.micId) { log("not on the test camera and virtual mic"); rec.cameraOn = false; Qt.quit(); return }
                    log("recording on", testCam().name); rec.startRecording()
                } else if (!sentAt && rec.stage !== "review" && !b.videoClip) {
                    if (rec.stage === "recording" && waited++ >= 3) { rec.stopAndReview(); waited = 0 }
                    else if (waited > 60) { log("stuck", rec.stateForTest()); Qt.quit() }
                } else if (!sentAt && rec.stage === "review") { log("review", rec.stateForTest().recordedMs); rec.continueForTest(); waited = 0 }
                else if (!sentAt) {
                    const c = b.videoClip
                    if (!c || !c.id) { if (c && c.error) { log("upload failed", c.error); Qt.quit(); return } if (waited++ > 40) { log("upload timeout", c); Qt.quit() } ; return }
                    log("stored", c); b.insertText(text); shot("clip"); sentAt = String(Date.now()); waited = 0
                    Qt.callLater(() => b.trySubmit())
                } else {
                    const r = JSON.parse(chatBackend.messagesJson || "[]").filter(m => m.root_id === post && (m.text || "").indexOf(text) >= 0 && /^[0-9]+$/.test(String(m.id)) && Number(m.id) > Number(sentAt) - 120000)
                    if (!r.length) { if (waited++ > 30) { log("SENT none"); Qt.quit() } ; return }
                    console.warn("SENT", JSON.stringify(r[r.length - 1]).slice(0, 3000)); shot("clip-sent"); Qt.quit()
                }
            } else if (mode === "meetnow") {
                if (at === 0) { b.plusForTest() }
                else if (at === 1) { b.closePlusForTest(); b.meetNowRequested() }
                else if (at === 2) { log("prejoin", { visible: needPreJoin().visible, meetNow: needPreJoin().meetNow, channel: needPreJoin().meetChannel, root: needPreJoin().meetRoot, subject: needPreJoin().subject, camera: needPreJoin().cameraOn }); needPreJoin().contentItem.grabToImage(r => r.saveToFile(dir + "replyx-prejoin.png")) }
                else if (at === 3) { if (args.indexOf("--reply-meet-join") < 0) { needPreJoin().close(); Qt.quit(); return } needPreJoin().join(false, false, false) }
                else if (at < 18) { if (at % 3 === 0) log("call", { state: callBackend.callState, thread: callBackend.callThreadId, muted: callBackend.callMuted }) }
                else if (at === 18) { log("ending", callBackend.callState); callBackend.endMeeting() }
                else if (at === 22) { log("after", callBackend.callState); cp.showPost(post); shot("meet-after") }
                else if (at === 45) { const r = JSON.parse(chatBackend.messagesJson || "[]").filter(m => m.root_id === post || m.id === post || m.linked_root === post); log("thread", r.map(m => ({ id: m.id, kind: m.kind, root: m.root_id, text: (m.text || "").slice(0, 80), call: m.call_event || m.event || null }))); Qt.quit() }
            }
            step++
        }
    }
    ]
}
