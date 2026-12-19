// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --videoclip-test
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

    // --videoclip-test: in the OST Test 2 chat, OST TEST 135's video clip
    // (recorded in Teams): its card, playing, the speed and options menus,
    // Quality ▸ 480p, Keyboard shortcuts, the ··· menu and the end screen;
    // --videoclip-download also downloads it. Logs VIDEOCLIP lines.
    Timer {
        running: Qt.application.arguments.indexOf("--videoclip-test") >= 0 && chatList.chats.length > 1
        interval: 2500; repeat: true
        property int step: 0
        property int waited: 0
        property var card: null
        function find(item, name) {
            if (!item) return null
            if (item.objectName === name) return item
            const kids = item.children || []
            for (let i = 0; i < kids.length; i++) { const f = find(kids[i], name); if (f) return f }
            return null
        }
        onTriggered: {
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            const log = (...a) => console.warn("VIDEOCLIP", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            if (step === 0) {
                const c = chatList.chats.find(x => x.name === "OST Test 2")
                if (!c) { log("no chat"); Qt.quit(); return }
                chatBackend.selectChat(c.id, c.name)
            } else if (step === 2) {
                const m = conversation.messages.filter(m => (m.videos || []).length > 0).pop()
                if (!m) { if (waited++ < 10) return; log("no clip message"); Qt.quit(); return }
                log("message", { text: m.text, flow: m.flow, videos: m.videos })
                conversation.jumpToMessage(m.id)
                card = { id: m.videos[0].id }
            } else if (step === 4) {
                card = find(window.contentItem, "videoClip-" + card.id)
                if (!card) { log("no card"); Qt.quit(); return }
                const p = card.mapToItem(window.contentItem, 0, 0)
                log("card", { x: p.x, y: p.y, w: card.width, h: card.height, state: card.stateForTest() })
                cap("preview")
            } else if (step === 5) card.play()
            else if (step === 8) { log("playing", card.stateForTest()); cap("playing") }
            else if (step === 9) { card.pauseForTest(); card.seekForTest(0.3) }
            else if (step === 10) { log("paused", card.stateForTest()); cap("paused") }
            else if (step === 11) card.openSpeedForTest()
            else if (step === 12) cap("speed")
            else if (step === 13) { card.closeMenusForTest(); card.openOptionsForTest() }
            else if (step === 14) cap("options")
            else if (step === 15) { card.closeMenusForTest(); card.openQualityForTest() }
            else if (step === 16) { log("qualities", card.stateForTest().qualities); cap("quality") }
            else if (step === 17) { card.closeMenusForTest(); card.setQuality("video_480p") }
            else if (step === 20) { log("480p", card.stateForTest()); card.pauseForTest() }
            else if (step === 21) card.showShortcutsForTest(true)
            else if (step === 22) cap("shortcuts")
            else if (step === 23) { card.showShortcutsForTest(false); card.openClipMenuForTest() }
            else if (step === 24) cap("menu")
            else if (step === 25) { card.closeMenusForTest(); card.seekForTest(0.95); card.resumeForTest() }
            else if (step === 28) { log("end", card.stateForTest()); cap("ended") }
            // --videoclip-download: the ··· menu's Download video too.
            else if (step === 29 && Qt.application.arguments.indexOf("--videoclip-download") >= 0) chatBackend.videoClipDownload(card.videoClip.url)
            else if (step === 32) { log("status", backend.statusText); Qt.quit() }
            step++
        }
    }
    ]
}
