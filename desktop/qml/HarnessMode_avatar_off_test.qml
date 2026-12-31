// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --avatar-off-test
//
// A test-harness mode (TASK-0866). Only test-harness builds have it
// (desktop/build.rs). HarnessTimers.qml makes it when the run has the flag
// above, in its own context: harness.<name>, HarnessTimers.qml's ids and
// Main.qml's (window, backend, ...) are in scope here.
// tools/harness/harness_modes.py check keeps that line in step with the
// blocks' own running conditions.

import QtQuick
// The names this file reads unqualified are HarnessTimers.qml's and
// Main.qml's (its context), which the linter can't see from here:
// qmllint disable unqualified
QtObject {
    property list<QtObject> timers: [

    // --avatar-off-test (TASK-1367 #5): a Meet now of your own, nobody
    // invited, with your first avatar as your video. Three times: "Turn
    // off Avatars" (what its button runs), 12 s in which no camera may
    // open, then the avatar as your video again. Last, as the proof that a
    // camera is seen when one opens, your camera on for 10 s and off. Lines
    // AVATAROFF with the time in ms; whoever runs it watches the camera
    // (PipeWire, "PipeWire camera: first frame"). For a stand-in camera
    // only: --avatar-off-camera=<its name> must be the camera in use, else
    // nothing is joined.
    Timer {
        running: Qt.application.arguments.indexOf("--avatar-off-test") >= 0 && backend.signedIn
        interval: 1000; repeat: true
        property int step: 0
        property int waited: 0
        property int round: 0
        readonly property string standIn: (Qt.application.arguments.find(a => a.startsWith("--avatar-off-camera=")) || "").slice(20)
        function end(why) { console.warn("AVATAROFF end", why); videoEffects.setAvatarCamera(false); step = 90 }
        onTriggered: {
            const log = (...a) => console.warn("AVATAROFF", Date.now(), ...a)
            const state = () => "camera on " + callBackend.callCameraOn + ", avatar is the camera " + callBackend.avatarCamera()
            switch (step) {
            case 0:
                if (!avatarHost.app.url && ++waited < 30) return
                waited = 0
                log("avatars offered", !!avatarHost.app.url)
                if (!avatarHost.app.url) { end("avatars aren't offered"); return }
                if (!standIn || settingsBackend.setting("cameraDevice") !== standIn) { end("the camera in use isn't the stand-in"); return }
                // (Meet now's answer reaches the pre-join through the calendar,
                // which is made only when it's first needed.)
                needCalendar()
                calendarBackend.calendarAction("meetNow", JSON.stringify({ subject: "OST avatar test" }))
                break
            case 1:
                if (!needPreJoin().visible && ++waited < 15) return
                waited = 0
                if (!needPreJoin().visible) { end("no pre-join"); return }
                // (It opens with your camera as the last meeting left it; the
                // avatar is your video only with the camera off.)
                needPreJoin().cameraOn = false
                needPreJoin().effectsOpen = true; needPreJoin().pickerTab = "avatars"
                break
            case 2:
                if (!avatarHost.listed && ++waited < 60) return
                waited = 0
                log("avatars", avatarHost.avatars.length)
                if (avatarHost.avatars.length === 0) { needPreJoin().cancel(); end("no avatar"); return }
                videoEffects.selectAvatar(avatarHost.avatars[0].id)
                break
            case 3:
                if (!callBackend.avatarDrawing() && ++waited < 90) return
                waited = 0
                log("drawing", callBackend.avatarDrawing(), state())
                if (!callBackend.avatarDrawing()) { needPreJoin().cancel(); end("the avatar isn't drawn"); return }
                needPreJoin().joinNow()
                break
            case 4:
                if (callBackend.callState !== "connected" && ++waited < 45) return
                waited = 0
                log("call", callBackend.callState, state())
                if (callBackend.callState !== "connected") { callBackend.hangUp(); end("not connected"); return }
                break
            // The avatar is your video: from here a round.
            case 5:
                if (!callBackend.callCameraOn) callBackend.toggleCamera()
                break
            case 9: needCallWindow().videoOptionsForTest(); break
            case 11:
                log("round", ++round, "before", state(), "the button shows", needCallWindow().videoFlyoutForTest().avatarOn)
                videoEffects.turnOffAvatar(); needCallWindow().videoFlyoutForTest().close()
                log("round", round, "turned off")
                break
            case 13: case 17: case 22: log("round", round, "after", state()); break
            case 23:
                if (round >= 3) break
                videoEffects.setAvatarCamera(true); step = 5
                return
            case 25: log("control: your camera on"); callBackend.toggleCamera(); break
            case 30: log("control", state()); break
            case 35: callBackend.toggleCamera(); log("control: your camera off"); break
            case 39: log("hanging up"); callBackend.hangUp(); break
            case 42: end("done, call " + callBackend.callState); return
            case 92: Qt.quit(); return
            }
            step++
        }
    }
    ]
}
