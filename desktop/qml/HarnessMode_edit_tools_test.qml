// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --edit-tools-test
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

    // --edit-tools-test=<phase> (TASK-0263): the edit box's Attach files
    // and Actions and apps in your own chat (OST Test 1 (You)), on your
    // newest message starting "OST TEST 263". Phases: send (sends "OST TEST
    // 263 edit tools"), measure (the tools, the short + menu, delivery
    // options and Attach popover, then Cancel), apply (Important and the
    // file --edit-tools-file=<path>, Done), restore (Standard, the file
    // taken out, Done), loop (Collaborate with Loop, Done) and clip (the
    // video --edit-tools-clip=<mp4>,<poster png>,<ms> stored, Done).
    // EDITTOOLS lines; -edit-tools*.png.
    Timer {
        readonly property string phase: (Qt.application.arguments.find(a => a.startsWith("--edit-tools-test=")) || "").slice(18)
        readonly property string filePath: (Qt.application.arguments.find(a => a.startsWith("--edit-tools-file=")) || "").slice(18)
        readonly property var clipArg: (Qt.application.arguments.find(a => a.startsWith("--edit-tools-clip=")) || "").slice(18).split(",")
        running: phase.length > 0 && backend.signedIn && chatList.chats.length > 0
        interval: 2000; repeat: true
        property int step: 0
        property int waited: 0
        property var target: null
        property Item anchorTool: null
        onTriggered: {
            const log = (...a) => console.warn("EDITTOOLS", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const box = conversation.editBoxForTest()
            const geo = it => { if (!it) return null; var p = it.mapToItem(window.contentItem, 0, 0); return { x: Math.round(p.x * 10) / 10, y: Math.round(p.y * 10) / 10, w: Math.round(it.width * 10) / 10, h: Math.round(it.height * 10) / 10 } }
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-edit-tools-" + n + ".png")))
            const now = () => (conversation.messages || []).find(m => target && m.id === target.id) || {}
            const show = m => ({ text: m.text, importance: m.importance, files: (m.files || []).map(f => f.name), cards: (m.cards || []).map(c => c.content_type), videos: (m.videos || []).map(v => v.id), edited: !!m.edited })
            if (step === 0) {
                const c = chatList.chats.find(c => c.name === "OST Test 1 (You)") || chatList.chats.find(c => c.name.indexOf("(You)") >= 0)
                if (!c) { log("no self chat"); Qt.quit(); return }
                rail.current = "chat"; chatBackend.selectChat(c.id, c.name)
            } else if (step === 2) {
                if (phase === "send") { chatBackend.sendMessage("OST TEST 263 edit tools"); log("sent"); step = 90; return }
                target = (conversation.messages || []).filter(m => m.mine && m.kind === "message" && !m.deleted && String(m.text || "").indexOf("OST TEST 263") === 0).pop() || null
                if (!target && waited++ < 10) return
                waited = 0
                if (!target) { log("no OST TEST 263 message"); Qt.quit(); return }
                log("message", target.id, show(target))
                conversation.jumpToMessage(target.id)
                conversation.startEdit(target)
            } else if (step === 3) {
                if (!box) { log("no edit box"); Qt.quit(); return }
                log("edit box", geo(box), "tools", box.toolModel.map(t => [t.id, geo(box.toolForTest(t.id))]), "end", box.endModel.map(t => [t.id, geo(box.toolForTest(t.id))]),
                    "files", box.editFiles, "importance", box.importance)
                if (phase === "measure") {
                    anchorTool = box.toolForTest("message-extension-flyout-command")
                    const f = box.plusFlyoutForTest(); f.anchorItem = anchorTool; f.open()
                } else if (phase === "apply") {
                    box.importance = "high"
                    if (filePath) box.editLocalFiles = [filePath]
                    log("extras", JSON.parse(box.editExtras())); shot("apply"); box.trySubmit()
                } else if (phase === "restore") {
                    box.importance = ""
                    const f = box.editFiles.find(f => f.name === filePath.split("/").pop()) || box.editFiles[box.editFiles.length - 1]
                    if (f) box.cloudRemoved(f.key)
                    log("extras", JSON.parse(box.editExtras())); box.trySubmit()
                } else if (phase === "loop") {
                    const f = box.plusFlyoutForTest(); f.anchorItem = box.toolForTest("message-extension-flyout-command"); f.open()
                    log("plus items", f.items.map(i => i.key))
                    f.close(); box.insertLoop()
                } else if (phase === "clip") {
                    conversation.clipBox = box
                    box.videoClip = { path: clipArg[0], thumb: clipArg[1], duration: Number(clipArg[2] || 3000), width: 1280, height: 720, uploading: true, id: "", url: "" }
                    chatBackend.videoClipUpload(conversation.chatId, clipArg[0], clipArg[1])
                }
            } else if (step === 4) {
                if (phase === "measure") {
                    const f = box.plusFlyoutForTest()
                    log("plus", { opened: f.opened, plain: f.plain, x: f.x, y: f.y, w: f.width, h: f.height, items: f.items.map(i => i.label) }, "anchor", geo(anchorTool))
                    shot("plus")
                    f.close()
                    const d = box.deliveryPopupForTest(); d.anchorItem = anchorTool; d.open()
                } else if (phase === "loop") {
                    if (!(box && box.loop && box.loop.url) && waited++ < 30) return
                    waited = 0
                    log("loop", box ? box.loop : null, "card", box ? geo(box.loopCardForTest()) : null)
                    shot("loop")
                    if (box) box.trySubmit()
                } else if (phase === "clip") {
                    if (!(box && box.videoClip && box.videoClip.id) && waited++ < 40) return
                    waited = 0
                    log("clip", box ? box.videoClip : null)
                    shot("clip")
                    if (box) { log("extras", JSON.parse(box.editExtras())); box.trySubmit() }
                } else {
                    if (box) { log("still editing"); return }
                    if (!now().edited && waited++ < 8) return
                    log("after", show(now())); step = 90; return
                }
            } else if (step === 5) {
                if (phase === "measure") {
                    const d = box.deliveryPopupForTest()
                    log("delivery", { opened: d.opened, x: d.x, y: d.y, w: d.width, h: d.height }, "window", window.contentItem.width)
                    shot("delivery")
                    d.close()
                    box.openEditAttach(box.toolForTest("FilePicker"))
                } else {
                    if (box) { log("still editing"); return }
                    if (waited++ < 4) return
                    log("after", show(now())); step = 90; return
                }
            } else if (step === 6) {
                const m = box.editAttach ? box.editAttach.menu : null
                log("attach", m ? { opened: m.opened, x: m.x, y: m.y, w: m.width, h: m.height } : null, "attach button", geo(box.toolForTest("FilePicker")))
                shot("attach")
                if (m) m.close()
                box.cancelled()
            } else if (step === 7) {
                log("cancelled", "editing:", !!conversation.editBoxForTest(), show(now()))
                Qt.quit(); return
            } else if (step >= 90) {
                if (step === 92) { Qt.quit(); return }
            }
            step++
        }
    }
    ]
}
