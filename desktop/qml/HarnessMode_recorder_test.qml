// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --recorder-test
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

    // --recorder-test: in the OST Test 2 chat, Record video clip without the
    // camera or the room's sound: Record audio (the microphone picture,
    // recorded silently), Screen, the device menus, recording, paused,
    // review and Close's question (--recorder-mic[=<device id>]: with the
    // microphone on; --recorder-camera[=<camera name>], "~"
    // for spaces: in camera mode on that camera, default linuxlt's test
    // camera A). --recorder-send instead continues: the
    // clip goes into the compose box, is stored, and is sent with
    // --recorder-send=<text>. Logs RECORDER lines.
    Timer {
        running: Qt.application.arguments.indexOf("--recorder-test") >= 0 && chatList.chats.length > 1
        interval: 2000; repeat: true
        property int step: 0
        property int waited: 0
        property var rec: null
        onTriggered: {
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            const log = (...a) => console.warn("RECORDER", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const sendArg = Qt.application.arguments.find(a => a.startsWith("--recorder-send"))
            if (step === 0) {
                const c = chatList.chats.find(x => x.name === "OST Test 2")
                if (!c) { log("no chat"); Qt.quit(); return }
                chatBackend.selectChat(c.id, c.name)
            } else if (step === 2) {
                rec = conversation.clipRecorderForTest()
                // --recorder-mic[=<device id>, "~" for spaces]: record with the
                // microphone on (the one named, else the instance's
                // OST_MIC_DEVICE): only on a virtual microphone.
                const micArg = Qt.application.arguments.find(a => a === "--recorder-mic" || a.startsWith("--recorder-mic="))
                rec.testSilent = !micArg
                if (micArg && micArg.indexOf("=") > 0) rec.micId = micArg.slice(micArg.indexOf("=") + 1).replace(/~/g, " ")
                rec.openFor(chatBackend.currentChatId)
                rec.cameraOn = false
            } else if (step === 4) { log("audio", rec.stateForTest()); cap("audio") }
            else if (step === 5) rec.screenOn = true
            else if (step === 6) { log("screen", rec.stateForTest()); cap("screen") }
            else if (step === 7) { rec.screenOn = false; rec.openCamMenuForTest() }
            else if (step === 8) cap("cammenu")
            else if (step === 9) { rec.closeMenusForTest(); rec.openMicMenuForTest() }
            else if (step === 10) cap("micmenu")
            else if (step === 11) {
                rec.closeMenusForTest()
                // --recorder-camera: camera mode on the test camera (never
                // the laptop's own).
                const camArg = Qt.application.arguments.find(a => a === "--recorder-camera" || a.startsWith("--recorder-camera="))
                if (camArg && !rec.cameraOn) {
                    const name = camArg.indexOf("=") > 0 ? camArg.slice(camArg.indexOf("=") + 1).replace(/~/g, " ") : "OST test camera A"
                    rec.pickCameraForTest(name)
                    if (!rec.cameraOn && waited++ % 5 === 0) log("camera not listed", name, rec.stateForTest().cams)
                    return
                }
                // --recorder-screen: screen mode (the desktop's own picker).
                if (Qt.application.arguments.indexOf("--recorder-screen") >= 0) rec.screenOn = true
                rec.startRecording()
            }
            // (Screen recording waits for the desktop's picker.)
            else if (step === 12 && rec.stage !== "recording") { if (waited++ < 60) return; log("never started", rec.stateForTest()); Qt.quit(); return }
            else if (step === 14) { log("recording", rec.stateForTest()); cap("recording") }
            else if (step === 15) rec.pauseForTest()
            else if (step === 16) { log("paused", rec.stateForTest()); cap("paused") }
            else if (step === 17) rec.resumeForTest()
            else if (step === 19) rec.stopAndReview()
            else if (step === 21) { log("review", rec.stateForTest()); cap("review") }
            else if (step === 22) { if (sendArg) rec.continueForTest(); else rec.confirmClose = true }
            else if (step === 23) { if (!sendArg) { cap("confirm"); step = 99; return } log("compose", conversation.composeForTest().videoClip); cap("compose") }
            else if (step === 24) {
                const c = conversation.composeForTest().videoClip
                if (!c || !c.id) { if (c && c.error) { log("upload failed", c.error); Qt.quit(); return } if (waited++ < 30) return; log("upload timeout"); Qt.quit(); return }
                log("stored", c); cap("stored")
                const text = sendArg.indexOf("=") > 0 ? decodeURIComponent(sendArg.slice(sendArg.indexOf("=") + 1)) : ""
                if (text) conversation.insertTextForTest(text)
            } else if (step === 25) conversation.sendForTest()
            else if (step === 29) { const m = conversation.messages.filter(m => (m.videos || []).length > 0).pop(); log("sent", m ? { text: m.text, videos: m.videos, mine: m.mine } : null); cap("sent") }
            else if (step === 30) Qt.quit()
            else if (step === 100) Qt.quit()
            step++
        }
    }
    ]
}
