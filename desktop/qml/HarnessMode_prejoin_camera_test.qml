// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --prejoin-camera-test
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

    // --prejoin-camera-test (TASK-0305): the camera handed from the
    // pre-join preview to the call. The meeting is --join-url=<link>, else
    // a solo meeting of yours made now ("OST TEST 305 camera", deleted at
    // the end). Twice (join, leave, join again): the pre-join opens, the
    // camera goes on, off and straight on again, Join now (muted); in the
    // call the camera must be on with no "Your camera failed", then off,
    // on, off with that bar shown and on again (the bar must go); leave.
    // PJCAM lines log each check (with the time, to match the device's
    // open handles sampled from outside).
    Timer {
        running: Qt.application.arguments.indexOf("--prejoin-camera-test") >= 0 && backend.signedIn
        interval: 1000; repeat: true
        property int step: 0
        property var ev: null
        property string phase: "event"
        property int at: 0
        property int round: 1
        readonly property string given: harness.joinUrl
        readonly property string subject: "OST TEST 305 camera"
        // (The next tick is t=0 of phase p.)
        function go(p) { phase = p; at = step + 1 }
        onTriggered: {
            const log = (...a) => console.warn("PJCAM", "round=" + round, "t=" + step, new Date().toISOString().slice(11, 23), ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const cap = tag => { if (window.shotPath) needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-pjcam-" + round + "-" + tag + ".png"))) }
            const t = step - at
            const failed = backend.statusText === qsTr("Your camera failed")
            const mine = () => (calendarBackend.calendarJson ? JSON.parse(calendarBackend.calendarJson) : []).filter(x => x.subject === subject && x.join_url)
            if (phase === "event") {
                if (t === 0) {
                    if (given) { ev = { join_url: given, subject: subject, id: "" }; go("open") }
                    // One left by an earlier run.
                    else if (mine().length) { ev = mine()[0]; log("event found"); go("open") }
                    else {
                        const s = new Date(); s.setSeconds(0, 0); const e = new Date(s.getTime() + 30 * 60000)
                        backend.createEvent(subject, s.toISOString(), e.toISOString(), "", true)
                    }
                } else {
                    const found = (calendarBackend.calendarJson ? JSON.parse(calendarBackend.calendarJson) : []).find(x => x.subject === subject && x.join_url)
                    if (found) { ev = found; log("event made"); go("open") }
                    else if (t > 20) { log("no event"); Qt.quit() }
                }
            } else if (phase === "open") {
                // A short link (teams.microsoft.com/meet/<ID>?p=<passcode>)
                // is joined with its ID, as Teams resolves it.
                const shortLink = /\/meet\/(\d+)\?p=([^&]+)/.exec(ev.join_url)
                if (t === 0) {
                    log("opening pre-join", shortLink ? "(short link)" : ev.join_url.replace(/[0-9a-f]{8,}|meeting_[^/%@]+/gi, "…").slice(0, 70))
                    if (shortLink) needCalendar().joinWithId(shortLink[1], decodeURIComponent(shortLink[2]))
                    else needPreJoin().openFor(ev.join_url, ev.subject, ev.start_utc, ev.end_utc)
                } else if (needPreJoin().visible) go("prejoin")
                else if (t > 20) { log("the pre-join never opened"); go("cleanup") }
            } else if (phase === "prejoin") {
                if (t === 3) { needPreJoin().cameraOn = true; log("pre-join camera on:", needPreJoin().cameraOn) }
                else if (t === 6) { needPreJoin().cameraOn = false; needPreJoin().cameraOn = true; log("pre-join camera off and straight on:", needPreJoin().cameraOn) }
                else if (t === 9) {
                    needPreJoin().micOn = false
                    log("join now with camera", needPreJoin().cameraOn)
                    needPreJoin().joinNow()
                    log("pre-join visible", needPreJoin().visible, "state", JSON.stringify(callBackend.callState))
                    go("joining")
                }
            } else if (phase === "joining") {
                if (callBackend.callState === "connected" && callBackend.callCameraOn) { log("in the call: camera on", callBackend.callCameraOn, "camera failed", failed, "status", backend.statusText); go("incall") }
                else if (callBackend.callState === "connected" && t > 15) { log("in the call but camera off; camera failed", failed, "status", backend.statusText); go("incall") }
                else if (t > 90) { log("never connected", callBackend.callState); callBackend.hangUp(); go("leaving") }
                else if (t % 5 === 0) log("waiting", JSON.stringify(callBackend.callState), "status", backend.statusText)
            } else if (phase === "incall") {
                if (t === 2) cap("on")
                else if (t === 4) callBackend.toggleCamera()
                else if (t === 6) { log("camera off:", !callBackend.callCameraOn, "camera failed", failed); callBackend.toggleCamera() }
                else if (t === 9) { log("camera on again:", callBackend.callCameraOn, "camera failed", failed); callBackend.toggleCamera() }
                else if (t === 11) { backend.statusText = qsTr("Your camera failed"); log("camera off:", !callBackend.callCameraOn, "bar shown:", backend.statusText); callBackend.toggleCamera() }
                else if (t === 14) { log("camera on after the bar:", callBackend.callCameraOn, "bar gone:", backend.statusText !== qsTr("Your camera failed")); cap("cleared") }
                else if (t === 16) { log("leaving"); callBackend.hangUp(); go("leaving") }
            } else if (phase === "leaving") {
                if (callBackend.callState === "" || callBackend.callState === "ended") {
                    if (t >= 3) {
                        log("left; camera on", callBackend.callCameraOn, "status", backend.statusText)
                        if (round === 1) { round = 2; go("open") } else go("cleanup")
                    }
                } else if (t % 5 === 4) { log("still in the call", callBackend.callState, "- leaving"); callBackend.hangUp() }
            } else if (phase === "cleanup") {
                if (t === 1 && !given) { for (const e of mine()) { if (e.id) backend.deleteEvent(e.id) } }
                else if (t === 3) calendarBackend.loadCalendar(new Date(Date.now() - 86400000).toISOString().slice(0, 19) + "Z", new Date(Date.now() + 86400000).toISOString().slice(0, 19) + "Z")
                else if (t === 6) { if (!given) log("event still there", mine().length > 0); log("done"); Qt.quit() }
            }
            step++
        }
    }
    ]
}
