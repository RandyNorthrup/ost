// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --recorder-effects-test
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

    // --recorder-effects-test: in a test chat (--recorder-chat=<name>, OST
    // Test 2 at first), Record video clip on a test camera
    // (--recorder-cam=<name>, linuxlt's test camera A at first; never the
    // laptop's own), silent: the Effects menu, Backdrops (Microsoft's stock
    // list over AugLoop, an image, Blur, a video), Stickers (one placed),
    // Filter (Lift, Vintage, Black and White, Bricks), Frame, Board, Draw
    // (a stroke), Text, Photo and a selected item, each captured; then a
    // 4 s recording with effects on, reviewed (the clip's path logged, to
    // check its frames) and Close recording. Nothing is sent.
    // --recorder-effects-screen instead checks screen mode: its tools and
    // menu, then (without a picked screen: linuxlt's portal picker can't be
    // driven) Draw on the bar drawing into a recording. Logs RECFX lines.
    Timer {
        running: Qt.application.arguments.indexOf("--recorder-effects-test") >= 0 && chatList.chats.length > 1
        interval: 1500; repeat: true
        property int step: 0
        property int waited: 0
        property int screenWait: 0
        readonly property bool realScreen: Qt.application.arguments.indexOf("--recorder-real-screen") >= 0
        property var rec: null
        onTriggered: {
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            const log = (...a) => console.warn("RECFX", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const arg = (k, d) => (Qt.application.arguments.find(a => a.startsWith(k + "=")) || ("=" + d)).split("=").slice(1).join("=")
            const screen = Qt.application.arguments.indexOf("--recorder-effects-screen") >= 0
            const fx = rec ? rec.fxForTest() : null
            const p = rec ? rec.panelsForTest() : null
            // Each entry runs on its own tick; a capture is never followed by
            // a change in the same tick (grabs finish later).
            const plan = screen ? [
                () => rec.openEffectsMenuForTest(),
                () => { log("screen setup", { draw: rec.effectsReady, menu: rec.effectsForTest().menu }); cap("screen-menu") },
                () => rec.closeMenusForTest(),
                // --recorder-real-screen: the desktop's own picker asks what to
                // record (pick a screen there within 90 s); recording starts
                // with its first picture.
                () => rec.startRecording(!realScreen),
                () => { if (realScreen && rec.stage !== "recording" && screenWait++ < 60) return false; log("screen picked", { stage: rec.stage, real: realScreen, frame: rec.screenFrameForTest() }) },
                () => { log("screen recording", { stage: rec.stage, draw: rec.effectsReady }); rec.openEffect("draw") },
                () => cap("screen-draw-drawer"),
                () => rec.drawForTest([[120, 120], [240, 200], [360, 140], [480, 220]]),
                () => cap("screen-drawn"),
                () => rec.stopAndReview(),
                () => { if (!rec.stateForTest().segments && waited++ < 30) return false },
                null,
                () => { log("screen review", rec.stateForTest()); cap("screen-review") },
                () => rec.confirmClose = true
            ] : [
                () => { log("setup", rec.stateForTest()); rec.openEffectsMenuForTest() },
                () => { log("menu", rec.effectsForTest().menu); cap("menu") },
                () => { rec.closeMenusForTest(); rec.openEffect("backdrop") },
                () => { if (!p.bdImages.length && waited++ < 20) return false; log("backdrops", { images: p.bdImages.length, videos: p.bdVideos.length, first: p.bdImages.slice(0, 3).map(i => i.name) }) },
                () => cap("backdrops"),
                () => { var it = p.bdImages.find(i => /stones/i.test(i.name)) || p.bdImages[0]; if (it) p.applyBackdrop(it); fx.drawer = "" },
                null, null,
                () => { log("backdrop image", rec.effectsForTest()); cap("backdrop-image") },
                () => fx.backdrop = { kind: "blur" },
                null,
                () => { log("blur", rec.effectsForTest()); cap("backdrop-blur") },
                () => { if (p.bdVideos.length) p.applyBackdrop(p.bdVideos[0]) },
                null, null, null,
                () => { log("backdrop video", rec.effectsForTest()); cap("backdrop-video") },
                () => { fx.backdrop = { kind: "none" }; rec.openEffect("stickers") },
                () => { if (!Object.keys(p.stickers).length && waited++ < 20) return false; log("stickers", Object.keys(p.stickers).map(k => k + ":" + p.stickers[k].length)) },
                null,
                () => cap("stickers"),
                () => { var s = (p.stickers["Smilies"] || [])[0]; if (s) p.addSticker(s) },
                null,
                () => { log("sticker", rec.effectsForTest()); cap("sticker") },
                () => rec.openEffect("filter"),
                () => cap("filter-drawer"),
                () => fx.filter = 0,
                () => cap("filter-lift"),
                () => fx.filter = 2,
                () => cap("filter-vintage"),
                () => fx.filter = 14,
                () => cap("filter-bw"),
                () => fx.filter = 16,
                () => cap("filter-bricks"),
                () => { fx.filter = -1; fx.drawer = ""; rec.openEffect("frame") },
                () => cap("frame-drawer"),
                () => fx.frame = 0,
                () => cap("frame-frostedglass"),
                () => { fx.drawer = ""; rec.openEffect("board") },
                () => fx.board = 0,
                () => { log("board", rec.effectsForTest()); cap("board") },
                () => { fx.board = -1; fx.drawer = ""; rec.openEffect("draw") },
                () => cap("draw-drawer"),
                () => rec.drawForTest([[100, 64], [180, 104], [260, 74], [340, 124]]),
                () => { fx.drawer = ""; rec.typeForTest("Hello OST") },
                null,
                () => { log("text", rec.effectsForTest()); cap("text") },
                () => { rec.overlayForTest().endText(); rec.openEffect("photo") },
                () => cap("photo-drawer"),
                () => { fx.drawer = ""; fx.selected = 0 },
                () => cap("selected"),
                () => { fx.selected = -1; fx.backdrop = { kind: "blur" }; fx.filter = 0; rec.startRecording() },
                () => { if (rec.stage !== "recording" && waited++ < 10) return false },
                () => cap("recording"),
                null,
                () => rec.stopAndReview(),
                () => { if (!rec.stateForTest().segments && waited++ < 30) return false },
                null,
                () => { log("review", rec.stateForTest()); cap("review") },
                () => rec.confirmClose = true
            ]
            if (step === 0) {
                const want = arg("--recorder-chat", "OST Test 2")
                const c = chatList.chats.find(x => x.name === want)
                if (!c) { log("no chat", chatList.chats.map(x => x.name).slice(0, 30)); Qt.quit(); return }
                chatBackend.selectChat(c.id, c.name)
            } else if (step === 2) {
                rec = conversation.clipRecorderForTest()
                rec.testSilent = true
                rec.openFor(chatBackend.currentChatId)
                rec.pickCameraForTest(arg("--recorder-cam", "OST test camera A"))
                if (screen) rec.screenOn = true
            } else if (step >= 4) {
                const i = step - 4
                if (i >= plan.length) { Qt.quit(); return }
                if (plan[i] && plan[i]() === false) return
                waited = 0
            }
            step++
        }
    }
    ]
}
