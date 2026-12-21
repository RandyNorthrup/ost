// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --channel-window-clip-test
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

    // --channel-window-clip-test=<post|reply|close> --shots=<dir>
    // [--clip-channel=<name>] [--clip-mic-off] [--clip-delete] (TASK-0434):
    // OST Test Team > <name> ("OST test channel", "~" for spaces) in a
    // window of its own; its new post box (post) or the newest post's reply
    // box (reply) shows the + menu (CWCLIP plus) and records a clip there,
    // camera off (refused if any camera is listed), with the microphone on
    // (the instance's OST_MIC_DEVICE) or silent (--clip-mic-off): about 8 s,
    // reviewed, put in the box, stored, sent with "OST TEST 434 …" (SENT
    // logs it as it came back, deleted after with --clip-delete). close:
    // the window is closed 4 s into a recording (its microphone must go).
    // delete: deletes --clip-delete-ids=<id,…> once the window shows them.
    // Pictures cwclip-*.
    Timer {
        readonly property string mode: (Qt.application.arguments.find(a => a.startsWith("--channel-window-clip-test=")) || "").slice(27)
        running: mode.length > 0 && backend.signedIn && chatBackend.teamsJson.length > 2
        interval: 2000; repeat: true
        property int step: 0
        property int waited: 0
        property var w: null
        property var rec: null
        property var b: null
        property string post: ""
        property string sentAt: ""
        property string sentId: ""
        onTriggered: {
            const args = Qt.application.arguments
            const arg = k => { var a = args.find(a => a.startsWith(k + "=")); return a ? a.slice(k.length + 1) : "" }
            const dir = (arg("--shots") || "/tmp") + "/"
            const log = (...a) => console.warn("CWCLIP", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const shot = n => { if (w) w.grabForTest(dir + "cwclip-" + n + ".png") }
            const team = JSON.parse(chatBackend.teamsJson).find(t => t.name === "OST Test Team")
            const channel = team ? team.channels.find(c => c.name === (arg("--clip-channel") || "OST test channel").replace(/~/g, " ")) : null
            if (!channel) { log("no channel"); Qt.quit(); return }
            const text = mode === "reply" ? "OST TEST 434 reply with a video clip from OST's channel window" : "OST TEST 434 post with a video clip from OST's channel window"
            const stop = why => { log(why); if (rec) { rec.cameraOn = false; if (rec.opened) rec.reset() } Qt.quit() }
            if (step === 0) { w = window.openChannelWindow(channel.id); if (!w) return; step++; return }
            // delete: the test messages --clip-delete-ids=<id,…> and your
            // own "OST TEST 434" ones the window shows (replies first), then
            // what it shows of them.
            if (mode === "delete") {
                const ids = arg("--clip-delete-ids").split(",").filter(s => s)
                const ours = m => m.mine && !m.deleted && /^[0-9]+$/.test(String(m.id)) && (m.text || "").indexOf("OST TEST 434") >= 0
                const shown = () => w.messages.filter(m => ids.indexOf(String(m.id)) >= 0 || (m.mine && (m.text || "").indexOf("OST TEST 434") >= 0))
                if (step === 1) {
                    if (w.messages.filter(m => ids.indexOf(String(m.id)) >= 0).length < ids.length && waited++ < 30) return
                    const all = ids.concat(w.messages.filter(ours).map(m => String(m.id)).filter(id => ids.indexOf(id) < 0))
                    const isReply = id => { var m = w.messages.find(m => String(m.id) === id); return !!m && !!m.root_id && m.root_id !== m.id }
                    all.sort((a, b) => (isReply(b) ? 1 : 0) - (isReply(a) ? 1 : 0))
                    log("to delete", all, shown().map(m => ({ id: m.id, root: m.root_id || "", deleted: !!m.deleted, videos: (m.videos || []).length, text: (m.text || "").slice(0, 80) })))
                    for (const id of all) chatBackend.deleteMessage(id)
                    waited = 0; step++; return
                }
                if (waited++ < 5) return
                log("after delete", shown().map(m => ({ id: m.id, deleted: !!m.deleted, text: (m.text || "").slice(0, 80) })))
                w.close(); Qt.quit(); return
            }
            if (step === 1) {
                const posts = w.messages.filter(m => m.kind === "message" && !m.deleted && (!m.root_id || m.root_id === m.id) && /^[0-9]+$/.test(String(m.id)))
                if (!posts.length) { if (waited++ < 20) return; stop("no posts"); return }
                post = posts[posts.length - 1].id
                waited = 0
                if (mode === "reply") b = w.postsForTest().openReplyForTest(post)
                else { w.postsForTest().startPost(); b = w.composeForTest() }
                if (!b) { stop("no box"); return }
                step++; return
            }
            if (step === 2) { log("box", { mode: mode, post: post, canRecordClip: b.canRecordClip }); b.plusForTest(); step++; return }
            if (step === 3) { log("plus", b.plusFlyoutForTest().items.filter(i => !i.hidden).map(i => i.label)); shot(mode + "-plus"); b.closePlusForTest(); step++; return }
            if (step === 4) {
                // The + menu's Record video clip; the camera off at once.
                b.recordClipRequested()
                rec = w.clipRecorderForTest()
                rec.cameraOn = false
                rec.testSilent = args.indexOf("--clip-mic-off") >= 0
                log("recorder", { opened: rec.opened, inWindow: rec.parent ? rec.parent.Window.window === w : false, chat: rec.chatId, window: [w.width, w.height], recorder: [rec.width, rec.height] })
                step++; return
            }
            if (step === 5) {
                const st = rec.stateForTest()
                // (The test PCs have no camera: never record if one is listed.)
                if (st.cams.length) { stop("camera listed, not recording: " + JSON.stringify(st.cams)); return }
                if (rec.cameraOn) { stop("camera on"); return }
                log("setup", st); shot(mode + "-recorder")
                rec.startRecording()
                waited = 0; step++; return
            }
            if (step === 6) {
                if (rec.stage !== "recording") { if (waited++ < 10) return; stop("never started " + JSON.stringify(rec.stateForTest())); return }
                if (waited++ < 2) return
                log("recording", rec.stateForTest()); shot(mode + "-recording")
                if (mode === "close") { log("closing the window while recording"); w.close(); w = null; waited = 0; step = 50; return }
                waited = 0; step++; return
            }
            if (step === 7) { if (waited++ < 2) return; rec.stopAndReview(); waited = 0; step++; return }
            if (step === 8) {
                if (rec.stage !== "review") { if (waited++ < 10) return; stop("no review"); return }
                log("review", rec.stateForTest()); rec.continueForTest(); waited = 0; step++; return
            }
            if (step === 9) {
                const c = b.videoClip
                if (!c || !c.id) { if (c && c.error) { stop("upload failed " + c.error); return } if (waited++ < 40) return; stop("upload timeout " + JSON.stringify(c)); return }
                log("stored", { id: c.id, path: c.path, duration: c.duration, w: c.width, h: c.height })
                console.warn("CWCLIP file", c.path)
                b.insertText(text); shot(mode + "-stored")
                sentAt = String(Date.now())
                Qt.callLater(() => b.trySubmit())
                waited = 0; step++; return
            }
            if (step === 10) {
                const r = w.messages.filter(m => (m.text || "").indexOf(text) >= 0 && /^[0-9]+$/.test(String(m.id)) && Number(m.id) > Number(sentAt) - 120000)
                if (!r.length || !(r[r.length - 1].videos || []).length) {
                    if (waited++ < 90) return
                    log("shown", w.messages.filter(m => (m.text || "").indexOf("OST TEST 434") >= 0).map(m => ({ id: m.id, state: m.send_state || "", root: m.root_id || "", videos: (m.videos || []).length, text: (m.text || "").slice(0, 80) })))
                    stop("SENT none"); return
                }
                const m = r[r.length - 1]
                sentId = m.id
                console.warn("SENT", JSON.stringify({ id: m.id, root: m.root_id || "", post: mode === "reply" ? post : "", text: m.text, videos: m.videos, box: b ? !!b.videoClip : "closed" }))
                shot(mode + "-sent")
                if (args.indexOf("--clip-delete") < 0) { Qt.quit(); return }
                chatBackend.deleteMessage(sentId)
                waited = 0; step++; return
            }
            if (step === 11) {
                if (waited++ < 4) return
                const m = w.messages.find(m => m.id === sentId)
                log("deleted", { id: sentId, shown: !!m, deleted: m ? !!m.deleted : true })
                w.close(); Qt.quit(); return
            }
            if (step >= 50) { if (waited++ === 3) { log("after close", { recorder: rec ? rec.stage : "gone" }) } if (waited > 5) Qt.quit(); return }
        }
    }
    ]
}
