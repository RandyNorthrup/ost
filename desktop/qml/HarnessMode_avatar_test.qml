// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --avatar-test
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

    // --avatar-test: Teams' avatars (its Avatars app, hosted by
    // AvatarHost) before joining (a Meet now's pre-join, never joined):
    // the app signed in and listing your avatars, the pre-join picker on
    // its Avatars tab with your first avatar chosen and previewed, the
    // pre-join Avatars pane, then the Avatars app's builder from the app
    // bar. With --avatar-call it then joins a Meet now (nobody else in
    // it) with the avatar as your video, opens Camera ▾ and the Video
    // effects and settings pane's Avatars tab, sends a Like (the avatar's
    // emote) and hangs up. Logs AVATAR lines.
    Timer {
        running: Qt.application.arguments.indexOf("--avatar-test") >= 0 && backend.signedIn
        interval: 2000; repeat: true
        property int step: 0
        property int waited: 0
        readonly property bool inCall: Qt.application.arguments.indexOf("--avatar-call") >= 0
        property int paneAt: 0
        onTriggered: {
            // (Never a picture of your camera: only while the avatar is the
            // camera.)
            const capPre = tag => { if (!callBackend.avatarCamera() || needPreJoin().cameraOn) { console.warn("AVATAR skipped capture", tag); return }
                needPreJoin().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png"))) }
            const capMain = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            const capCall = tag => { if (!callBackend.avatarCamera()) { console.warn("AVATAR skipped capture", tag); return }
                needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png"))) }
            const log = (...a) => console.warn("AVATAR", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            switch (step) {
            case 0:
                log("app", avatarHost.app.url || "none", avatarHost.app.studio || "")
                if (!avatarHost.app.url && ++waited < 30) return
                waited = 0
                // In a call: Calendar's Meet now (a meeting of your own,
                // nobody invited); else a pre-join that is never joined.
                if (inCall) calendarBackend.calendarAction("meetNow", JSON.stringify({ subject: "OST avatar test" }))
                else needPreJoin().openMeetNow("", "OST avatar test")
                break
            case 1:
                if (!needPreJoin().visible && ++waited < 15) return
                waited = 0
                // Tall enough to show the whole picker.
                needPreJoin().height = 1060
                needPreJoin().effectsOpen = true; needPreJoin().pickerTab = "avatars"
                break
            case 2:
                if (!avatarHost.listed && ++waited < 60) return
                waited = 0
                log("listed", avatarHost.listed, avatarHost.avatars.map(a => a.name), avatarHost.backgrounds.length, "avatar camera", videoEffects.avatarCamera)
                capPre("picker-none")
                if (avatarHost.avatars.length === 0) { log("no avatars"); step = 20; return }
                videoEffects.selectAvatarBackground("")
                videoEffects.selectAvatar(avatarHost.avatars[0].id)
                break
            case 3:
                if (!callBackend.avatarDrawing() && ++waited < 90) return
                waited = 0
                log("drawing", callBackend.avatarDrawing(), "registered", avatarHost.registered, "applied", avatarHost.applied, "preview", needPreJoin().avatarPreview)
                break
            case 5: capPre("prejoin"); break
            case 6: needPreJoin().effectsPaneKind = "avatars"; needPreJoin().effectsPaneOpen = true; break
            case 12: capPre("prejoin-pane"); break
            case 13:
                needPreJoin().effectsPaneOpen = false
                if (inCall) { log("joining"); needPreJoin().joinNow(); step = 30; return }
                needPreJoin().cancel()
                break
            case 14: window.openAvatarBuilder(""); break
            case 26: capMain("builder"); break
            case 27: rail.current = "chat"; videoEffects.setAvatarCamera(false); log("done"); Qt.quit(); return
            // In the call.
            case 30:
                if (callBackend.callState !== "connected" && ++waited < 30) return
                waited = 0
                log("call", callBackend.callState, "camera", needCallWindow().cameraOn, "avatar camera", videoEffects.avatarCamera)
                // --avatar-guest: the meeting's link for a second account
                // (--join-test --join-url=…), and wait for it to join.
                if (Qt.application.arguments.indexOf("--avatar-guest") >= 0) log("join url", needPreJoin().joinUrl)
                break
            case 31:
                if (Qt.application.arguments.indexOf("--avatar-guest") >= 0 && needCallWindow().roster.length < 2 && ++waited < 120) return
                waited = 0
                log("roster", needCallWindow().roster.length)
                // Muted from here to the second Like (Teams' renderer gets no
                // visemes while you're muted).
                if (!callBackend.callMuted) callBackend.toggleMute()
                break
            // Your reaction, played by the avatar (the guest's frames show
            // it in the video itself).
            // A Like before Camera ▾ and the side pane are opened too.
            case 33: {
                const many = parseInt((Qt.application.arguments.find(x => x.startsWith("--avatar-likes=")) || "--avatar-likes=0").slice(15))
                if (many > 0) { likeLoop.left = many; likeLoop.n = 0; likeLoop.restart(); selfBurst.until = Date.now() + many * 3000 + 4000; selfBurst.restart(); waited = 0; break }
                needCallWindow().reactForTest("like"); selfBurst.until = Date.now() + 6000; selfBurst.restart(); log("reacted early like", Date.now()); break
            }
            // (While the Likes run.)
            case 34:
                if (likeLoop.running) return
                log("drawing in call", callBackend.avatarDrawing()); capCall("call"); break
            case 35: needCallWindow().videoOptionsForTest(); break
            case 36: capCall("flyout"); break
            case 37: needCallWindow().videoFlyoutForTest().close(); needCallWindow().videoEffectsPaneForTest().tab = "avatars"; needCallWindow().side = "video"; break
            // Like while muted (as Teams sends it with the mic off), laugh
            // with the mic on.
            case 40: needCallWindow().reactForTest("like"); selfBurst.until = Date.now() + 6000; selfBurst.restart(); log("reacted like", Date.now(), "muted", callBackend.callMuted); break
            case 42: needCallWindow().reactForTest("like"); selfBurst.until = Date.now() + 6000; selfBurst.restart(); log("reacted like again", Date.now()); break
            case 43: if (callBackend.callMuted) callBackend.toggleMute(); break
            case 44: capCall("pane"); break
            case 45: needCallWindow().reactForTest("laugh"); selfBurst.until = Date.now() + 6000; selfBurst.restart(); log("reacted laugh", Date.now(), "muted", callBackend.callMuted); break
            // Your hand up for 6 s: the app raises the avatar's hand.
            case 46: if (!needCallWindow().handRaised) callBackend.toggleHand(); log("hand raised", Date.now()); selfBurst.until = Date.now() + 6000; selfBurst.restart(); break
            case 47: capCall("reaction"); break
            // The guest leaving with the pane open: the pane after 2, 4, 8
            // and 16 s.
            case 48:
                if (Qt.application.arguments.indexOf("--avatar-guest") >= 0 && needCallWindow().roster.length > 1 && ++waited < 60) return
                waited = 0; log("alone again", needCallWindow().roster.length); paneAt = step
                break
            case 49: case 50: case 52: case 56: {
                if (step === 49 && needCallWindow().handRaised) callBackend.toggleHand()
                capCall("pane-left-" + (step - paneAt) * 2)
                const pg = needCallWindow().videoEffectsPaneForTest().avatarPanelForTest().pageForTest()
                if (pg) pg.stateForTest(r => log("pane page", step - paneAt, r))
                break
            }
            case 57: needCallWindow().side = ""; break
            case 58: log("hanging up"); callBackend.hangUp(); break
            case 61: log("call state", callBackend.callState); videoEffects.setAvatarCamera(false); log("done"); Qt.quit(); return
            }
            step++
        }
    }
    ]
}
