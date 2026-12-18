// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --video-effects-test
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

    // --video-effects-test: Teams' video effects on the camera. Before
    // joining (a Meet now's pre-join, never joined): the camera on, the
    // effects picker with None, Standard blur, Portrait blur, a catalog
    // picture and an animated background, Adjust brightness and Soft focus,
    // then the "More video effects" pane. With --video-effects-call it then
    // starts a Meet now in a group chat of test accounts only
    // (testGroupChat())
    // with the camera on, opens Camera ▾ and the Video effects and settings
    // pane (both tabs), adds a picture it makes (/tmp/ost-bg-test.jpg) with
    // Add new (and a too small one, /tmp/ost-bg-small.png), opens Show all,
    // removes the upload and hangs up (--video-effects-hold: after two
    // minutes with a catalog picture behind you). The effects are put back as
    // they were. Logs VFX lines.
    Timer {
        running: Qt.application.arguments.indexOf("--video-effects-test") >= 0 && backend.signedIn && chatList.chats.length > 0
        interval: 2000; repeat: true
        property int step: 0
        property int holdSteps: 0
        property var before: null
        onTriggered: {
            const capPre = tag => needPreJoin().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            const capCall = tag => needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            const log = (...a) => console.warn("VFX", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const fx = videoEffects
            const pic = () => fx.catalog.find(e => !e.animated)
            const anim = () => fx.catalog.find(e => e.animated)
            const inCall = Qt.application.arguments.indexOf("--video-effects-call") >= 0
            // --video-effects-hold: stay two minutes in the call with a
            // catalog picture behind you (to watch from another client).
            const hold = Qt.application.arguments.indexOf("--video-effects-hold") >= 0
            switch (step) {
            case 0: before = { b: fx.background, k: fx.blurKind, br: fx.brightness, sf: fx.softFocus, m: fx.mirror }; log("before", before); fx.setBackground("none"); fx.setBrightness(false); fx.setSoftFocus(false); needPreJoin().openMeetNow("", "OST effects test"); break
            case 1: needPreJoin().cameraOn = true; needPreJoin().effectsOpen = true; fx.load(); break
            case 3: log("catalog", fx.catalog.length, fx.catalog.slice(0, 2)); capPre("none"); break
            case 4: fx.setBackground("blur"); break
            case 6: capPre("blur"); break
            case 7: fx.setBlur("portrait"); break
            case 9: capPre("portrait"); break
            case 10: fx.setBlur("standard"); fx.setBackground(pic().id); log("picture", pic().name); break
            case 14: capPre("picture"); break
            case 15: fx.setBackground(anim().id); log("animated", anim().name); break
            case 19: capPre("animated"); break
            case 20: capPre("animated2"); break
            case 21: fx.setBackground("none"); fx.setBrightness(true); break
            case 23: capPre("brightness"); break
            case 24: fx.setBrightness(false); fx.setSoftFocus(true); break
            case 26: capPre("softfocus"); break
            case 27: fx.setSoftFocus(false); fx.setBackground("blur"); needPreJoin().effectsPaneOpen = true; break
            case 29: capPre("pane"); break
            case 30: needPreJoin().effectsPaneOpen = false; needPreJoin().cameraOn = false; break
            case 31: capPre("cameraoff"); break
            case 32: needPreJoin().cancel(); if (!inCall) step = 61; break
            case 33: {
                // Only test accounts are rung (a Meet now in a group chat
                // rings its members), and the uploads are pictures made here.
                const c = harness.testGroupChat()
                if (!c) { log("no group chat of test accounts only; not calling"); needPreJoin().cancel(); step = 61; break }
                log("call chat", c.name, c.memberNames)
                chatBackend.selectChat(c.id, c.name)
                harness.makeTestPicture("/tmp/ost-bg-test.jpg", 1280, 720)
                harness.makeTestPicture("/tmp/ost-bg-small.png", 64, 36)
                break
            }
            case 34: callBackend.meetNow(); break
            case 40: log("call", callBackend.callState); if (!needCallWindow().cameraOn) needCallWindow().runControl("VideoButton"); break
            case 43: needCallWindow().videoOptionsForTest(); break
            case 45: capCall("flyout"); break
            case 46: needCallWindow().videoFlyoutForTest().close(); needCallWindow().side = "video"; break
            case 48: capCall("callpane"); break
            case 49: needCallWindow().videoEffectsPaneForTest().tab = "settings"; break
            case 50: capCall("settings"); break
            case 51: { const pane = needCallWindow().videoEffectsPaneForTest(); pane.tab = "effects"; pane.addForTest("/tmp/ost-bg-test.jpg", m => log("add", m, fx.background)) } break
            case 52: capCall("added"); break
            case 53: needCallWindow().videoOptionsForTest(); break
            case 54: capCall("uploadflyout"); break
            case 55: needCallWindow().videoFlyoutForTest().close(); needCallWindow().videoEffectsPaneForTest().addForTest("/tmp/ost-bg-small.png", m => log("upload too small", m)); break
            case 56: capCall("toosmall"); break
            case 57: needCallWindow().videoEffectsPaneForTest().showAll = true; break
            case 58: capCall("showall"); break
            case 59: { const u = fx.uploads[fx.uploads.length - 1]; log("uploads", fx.uploads.length); needCallWindow().videoEffectsPaneForTest().notice = fx.removeUpload(u.id) } break
            case 60: capCall("removed"); log("after remove", fx.uploads.length, fx.background); if (hold) { needCallWindow().side = ""; fx.setBackground(pic().id); log("holding with", pic().name) } break
            case 61: if (hold && holdSteps++ < 60) return; if (inCall) callBackend.hangUp(); break
            case 62: fx.setBlur(before.k); fx.setBackground(before.b); fx.setBrightness(before.br); fx.setSoftFocus(before.sf); fx.setMirror(before.m); break
            case 64: log("after", callBackend.callState, { b: fx.background, k: fx.blurKind }); Qt.quit(); return
            }
            step++
        }
    }
    ]
}
