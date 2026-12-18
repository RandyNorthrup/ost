// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --call-bar-test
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

    // --call-bar-test[=meetnow]: the call bar's states (TASK-0600,
    // TASK-0602, TASK-0619) in Teams' test call (or a Meet now in "OST
    // group test"): logged every 2 s while it rings, connects and runs,
    // the Mic and Camera tooltips pictured, the mic unmuted for its level
    // glyph, then left: the bar must be gone once the call ends. CALLBAR
    // lines; pictures -bar-*.png.
    // --call-bar-test=watch:<join URL>: join that meeting and log the bar
    // (and picture it) every 10 s until the meeting ends (or an hour), for
    // a side-by-side with Teams desktop (roles changed by the organizer
    // meanwhile; stop OST to end it sooner).
    Timer {
        readonly property string arg: Qt.application.arguments.find(a => a.startsWith("--call-bar-test=watch:")) || ""
        running: arg !== "" && backend.signedIn
        interval: 10000; repeat: true
        property int step: 0
        property bool joined: false
        onTriggered: {
            if (step === 0) callBackend.joinMeeting(arg.slice("--call-bar-test=watch:".length), "")
            const live = callBackend.callState !== ""
            if (live) joined = true
            console.warn("CALLBAR watch", step, JSON.stringify(live ? needCallWindow().barDumpForTest() : { state: "" }))
            if (callBackend.callState === "connected") needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-watch-" + step + ".png")))
            if ((joined && !live) || step > 360) {
                if (live) callBackend.hangUp()
                Qt.quit(); return
            }
            step++
        }
    },

    // --call-bar-test=newcontrols:<join URL>: Teams' New meeting controls
    // on (this profile's setting, put back at the end): join, picture the
    // bar, More's grid and list, Captions on (hoisted), off (stays), Notes
    // clicked (hoisted next), then leave. CALLBAR newcontrols lines;
    // pictures -nmc-*.png.
    Timer {
        readonly property string arg: Qt.application.arguments.find(a => a.startsWith("--call-bar-test=newcontrols:")) || ""
        running: arg !== "" && backend.signedIn
        interval: 4000; repeat: true
        property int step: 0
        property int connectedAt: 0
        property string was: ""
        function cw() { return needCallWindow() }
        function log(t) { console.warn("CALLBAR newcontrols", t, step, JSON.stringify(callBackend.callState ? { dump: cw().barDumpForTest(), bar: cw().ubar.bar, hoisted: cw().hoistedControls, grid: (cw().ubar.more[0] || { items: [] }).items.map(i => i.name) } : { state: "" })) }
        function shot(n) { cw().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-nmc-" + n + ".png"))) }
        onTriggered: {
            if (step === 0) {
                was = settingsBackend.setting("newMeetingControls")
                settingsBackend.setSetting("newMeetingControls", "true")
                callBackend.joinMeeting(arg.slice("--call-bar-test=newcontrols:".length), "")
            }
            else if (!connectedAt && callBackend.callState === "connected") { connectedAt = step; cw().newControls = true; log("connected") }
            // (The invite dialog closed first, as was done in Teams.)
            else if (connectedAt && step === connectedAt + 1) { cw().closeInviteForTest(); log("bar"); shot("bar") }
            // More stays open five steps (20 s) for a screen capture (its
            // popup isn't in the window's own picture).
            else if (connectedAt && step === connectedAt + 2) { cw().runControl("MoreButton"); log("more open") }
            else if (connectedAt && step === connectedAt + 7) { shot("more"); cw().runControl("MoreButton") }
            else if (connectedAt && step === connectedAt + 8) cw().setCaptions(true)
            else if (connectedAt && step === connectedAt + 9) { log("captions on"); shot("captions-on") }
            else if (connectedAt && step === connectedAt + 10) cw().setCaptions(false)
            else if (connectedAt && step === connectedAt + 11) { log("captions off"); shot("captions-off"); cw().runControl("MeetingDetailsButton") }
            else if (connectedAt && step === connectedAt + 13) { log("notes clicked"); shot("notes"); cw().runControl("MoreButton"); log("more open hoisted") }
            else if (connectedAt && step === connectedAt + 18) cw().runControl("MoreButton")
            else if ((connectedAt && step === connectedAt + 19) || step > 60) {
                if (callBackend.callState !== "") callBackend.hangUp()
                settingsBackend.setSetting("newMeetingControls", was === "" ? "false" : was)
                Qt.quit(); return
            }
            step++
        }
    },

    // --call-bar-test=restart:<join URL>: an event's organizer joins its
    // green room, starts it, opens Leave ▾ ▸ Restart event (its dialog
    // pictured) and restarts it; the bar and the event's state logged
    // every 5 s, then left.
    Timer {
        readonly property string arg: Qt.application.arguments.find(a => a.startsWith("--call-bar-test=restart:")) || ""
        running: arg !== "" && backend.signedIn
        interval: 5000; repeat: true
        property int step: 0
        property int connectedAt: 0
        function log(t) { console.warn("CALLBAR restart", t, step, callBackend.callEventJson, JSON.stringify(callBackend.callState ? needCallWindow().barDumpForTest() : { state: "" })) }
        function shot(n) { needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-restart-" + n + ".png"))) }
        onTriggered: {
            if (step === 0) callBackend.joinMeeting(arg.slice("--call-bar-test=restart:".length), "")
            else if (!connectedAt && callBackend.callState === "connected") { connectedAt = step; log("connected"); shot("green-room") }
            else if (connectedAt && step === connectedAt + 2) { needCallWindow().startEventForTest(); log("start asked") }
            else if (connectedAt && step === connectedAt + 6) { log("live?"); console.warn("CALLBAR restart dialog", JSON.stringify(needCallWindow().restartEventForTest())) }
            else if (connectedAt && step === connectedAt + 7) { shot("dialog"); needCallWindow().confirmRestartForTest(); log("restart asked") }
            else if (connectedAt && step > connectedAt + 7 && step <= connectedAt + 16) log("after restart")
            else if (connectedAt && step === connectedAt + 17) { shot("after"); callBackend.hangUp() }
            else if ((connectedAt && step >= connectedAt + 19) || step > 60) { Qt.quit(); return }
            else if (!connectedAt) log("joining")
            step++
        }
    },

    // --call-bar-test=busy: in Teams' test call, the Camera pressed six
    // times 3 s apart (a camera another app holds: OST_CAMERA_DEVICE),
    // the Camera's state logged after each; then left.
    Timer {
        running: Qt.application.arguments.indexOf("--call-bar-test=busy") >= 0 && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        property int connectedAt: 0
        function log(t) { console.warn("CALLBAR busy", t, step, callBackend.callCameraBusy, JSON.stringify(callBackend.callState ? needCallWindow().barDumpForTest() : { state: "" })) }
        onTriggered: {
            if (step === 0) callBackend.makeTestCall()
            else if (!connectedAt && callBackend.callState === "connected") { connectedAt = step; log("connected") }
            else if (connectedAt && step <= connectedAt + 6) { log("before press"); needCallWindow().pressCamera() }
            else if (connectedAt && step === connectedAt + 7) { log("after six presses"); needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-busy.png"))) }
            else if (connectedAt && step === connectedAt + 8) { needCallWindow().tipForTest("VideoButton") }
            else if (connectedAt && step === connectedAt + 9) { needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-busy-tip.png"))); callBackend.hangUp() }
            else if ((connectedAt && step >= connectedAt + 11) || step > 30) { Qt.quit(); return }
            step++
        }
    },

    Timer {
        readonly property string arg: ["--call-bar-test=busy"].indexOf(Qt.application.arguments.find(a => a.startsWith("--call-bar-test")) || "") >= 0 || /^--call-bar-test=(watch|restart|newcontrols):/.test(Qt.application.arguments.find(a => a.startsWith("--call-bar-test")) || "") ? "" : Qt.application.arguments.find(a => a.startsWith("--call-bar-test")) || ""
        readonly property bool meetNow: arg === "--call-bar-test=meetnow"
        running: Qt.application.arguments.some(a => a.startsWith("--call-bar-test")) && arg !== "" && backend.signedIn && (!meetNow || harness.testGroupChat() !== null)
        interval: 2000; repeat: true
        property int step: 0
        property int connectedAt: 0
        function shot(n) { needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-bar-" + n + ".png"))) }
        function log(t) { console.warn("CALLBAR", t, step, JSON.stringify(callBackend.callState ? needCallWindow().barDumpForTest() : { state: "" })) }
        onTriggered: {
            if (step === 0) {
                if (meetNow) { const c = harness.testGroupChat(); if (!c) { harness.stopNoTestChat(); return } chatBackend.selectChat(c.id, c.name) }
            } else if (step === 1) { if (meetNow) callBackend.meetNow(); else callBackend.makeTestCall() }
            // (The test call's bot hangs up after about 25 s: the checks
            // come first, every 2 s.)
            else if (step >= 2 && callBackend.callState !== "connected" && step < 15 && !connectedAt) log("joining")
            else if (!connectedAt && callBackend.callState === "connected") { connectedAt = step; log("connected"); shot("connected") }
            else if (connectedAt && step === connectedAt + 1) { needCallWindow().tipForTest("MicrophoneButton") }
            else if (connectedAt && step === connectedAt + 2) { shot("mic-tip"); needCallWindow().tipForTest("VideoButton") }
            else if (connectedAt && step === connectedAt + 3) { shot("camera-tip"); if (callBackend.callMuted) needCallWindow().pressMic(false) }
            else if (connectedAt && step === connectedAt + 4) { log("unmuted"); shot("unmuted") }
            else if (connectedAt && step === connectedAt + 5) { needCallWindow().pressMic(false); needCallWindow().pressMic(false) }
            else if (connectedAt && step === connectedAt + 6) { log("after a double press (debounced)"); needCallWindow().toggleSpeaker(); log("speaker toggled") }
            else if (connectedAt && step === connectedAt + 7) { needCallWindow().toggleSpeaker(); log("speaker back"); callBackend.hangUp() }
            else if (connectedAt && step >= connectedAt + 8 && step <= connectedAt + 10) log("left")
            else if ((connectedAt && step === connectedAt + 11) || step > 40) { Qt.quit(); return }
            step++
        }
    }
    ]
}
