// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --camera-blocked-test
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

    // --camera-blocked-test (TASK-0825; run with OST_CAMERA_PORTAL=1 and
    // the desktop's permission store saying no to OST's camera): Settings ▸
    // Devices' video card, the pre-join camera turned on (Teams' permission
    // coachmark) and the test call's Camera pressed must say the camera is
    // blocked and where to allow it, not "No camera is connected" or "Your
    // camera failed". Then "CAMBLK allow now", away from Settings: the
    // camera is allowed from outside (flatpak permission-set) and the camera
    // list Settings' card reads (videoDevices, looked at each second as the
    // card does) must get the cameras back without a restart. Once a camera
    // can open, nothing opens it (Settings' card, which would preview it,
    // isn't showing) and no picture is taken. CAMBLK lines; -camblk-*.png.
    Timer {
        running: Qt.application.arguments.indexOf("--camera-blocked-test") >= 0 && backend.signedIn
        interval: 1000; repeat: true
        property int step: 0
        property string phase: "settings"
        property int at: 0
        property var ev: null
        property int pressedAt: -1
        readonly property string subject: "OST TEST 825 camera blocked"
        function go(p) { phase = p; at = step + 1 }
        function shot(item, n) { if (window.shotPath) item.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-camblk-" + n + ".png"))) }
        function log(...a) { console.warn("CAMBLK", phase, "t=" + (step - at), ...a.map(x => typeof x === "string" ? x : JSON.stringify(x))) }
        function mine() { return (calendarBackend.calendarJson ? JSON.parse(calendarBackend.calendarJson) : []).filter(x => x.subject === subject && x.join_url) }
        onTriggered: {
            const t = step - at
            if (phase === "settings") {
                if (t === 0) { rail.current = "settings"; needSettings().pageForTest("devices") }
                else if (t === 2) needSettings().scrollToCardForTest("video")
                else if (t === 4) {
                    const c = needSettings().cameraForTest()
                    log("video card", { cameras: c.cameras.length, blocked: c.blocked }, "open privacy settings", settingsBackend.hasOsSettings("camera"))
                    if (!c.cameras.length) shot(window.contentItem, "settings")
                    go("event")
                }
            } else if (phase === "event") {
                if (t === 0) {
                    if (mine().length) { ev = mine()[0]; go("open") }
                    else {
                        const s = new Date(); s.setSeconds(0, 0); const e = new Date(s.getTime() + 30 * 60000)
                        backend.createEvent(subject, s.toISOString(), e.toISOString(), "", true)
                    }
                } else if (mine().length) { ev = mine()[0]; log("event made"); go("open") }
                else if (t > 20) { log("no event"); go("call") }
            } else if (phase === "open") {
                if (t === 0) needPreJoin().openFor(ev.join_url, ev.subject, ev.start_utc, ev.end_utc)
                else if (needPreJoin().visible && t >= 3) go("prejoin")
                else if (t > 20) { log("the pre-join never opened"); go("call") }
            } else if (phase === "prejoin") {
                if (t === 0) needPreJoin().cameraOn = true
                else if (t === 2) {
                    log("pre-join camera on", needPreJoin().cameraOn, "coachmark", needPreJoin().cameraCoachmarkForTest())
                    if (!needPreJoin().cameraOn) shot(needPreJoin().contentItem, "prejoin")
                } else if (t === 4) { needPreJoin().close(); go("call") }
            } else if (phase === "call") {
                if (t === 0) callBackend.makeTestCall()
                else if (callBackend.callState === "connected" && pressedAt < 0) { pressedAt = step; needCallWindow().pressCamera() }
                else if (pressedAt >= 0 && step === pressedAt + 3) {
                    log("call camera on", callBackend.callCameraOn, "status", backend.statusText, "camera failed", backend.statusText === qsTr("Your camera failed"))
                    if (!callBackend.callCameraOn) shot(needCallWindow().contentItem, "call")
                    callBackend.hangUp()
                } else if ((pressedAt >= 0 && step > pressedAt + 5) || t >= 40) {
                    if (callBackend.callState === "connected") callBackend.hangUp()
                    go("allow")
                }
            } else if (phase === "allow") {
                // (Settings' card would open the camera for its preview as
                // soon as it's back: the chat list instead.)
                if (t === 0) rail.current = "chat"
                else if (t === 2) log("allow now", JSON.parse(callBackend.videoDevices()).blocked !== "")
                else if (t > 2) {
                    const d = JSON.parse(callBackend.videoDevices())
                    if ((d.devices || []).length) { log("cameras back", { cameras: d.devices.length, blocked: d.blocked }); go("cleanup") }
                    else if (t > 45) { log("the cameras never came back", d); go("cleanup") }
                }
            } else if (phase === "cleanup") {
                if (t === 1) { for (const e of mine()) { if (e.id) backend.deleteEvent(e.id) } }
                else if (t === 3) { log("done"); Qt.quit() }
            }
            step++
        }
    }
    ]
}
