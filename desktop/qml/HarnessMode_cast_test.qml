// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --cast-test --room-remote-test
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

    Timer {
        readonly property bool on: Qt.application.arguments.indexOf("--cast-test") >= 0 || Qt.application.arguments.indexOf("--room-remote-test") >= 0
        running: on && backend.signedIn
        interval: 2000; repeat: true
        property int step: 0
        property int connectedAt: -1
        property string shotStep: ""
        property real rrAt: -1
        property int rrStage: 0
        function arg(k, d) { const a = Qt.application.arguments.find(x => x.startsWith("--" + k + "=")); return a ? a.slice(k.length + 3) : d }
        function shot(n) { castWindow.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-cast-" + n + ".png"))) }
        onTriggered: {
            step++
            const st = castWindow.stateForTest()
            const rrTest = Qt.application.arguments.indexOf("--room-remote-test") >= 0
            if (step === 2 && !rrTest) { castWindow.start(); console.warn("CAST opened"); return }
            if (castWindow.visible && !castWindow.started) {
                console.warn("CAST", step, JSON.stringify(st))
                // Each step is captured, then left on the next tick.
                if (st.step === "rooms" && step === 4) shot("searching")
                if (st.step === "rooms" && st.room && step > 4) { if (shotStep !== "rooms") { shot("rooms"); shotStep = "rooms" } else castWindow.nextForTest() }
                else if (st.step === "meetings") {
                    const m = parseInt(arg("cast-meeting", "-1"))
                    castWindow.pickForTest("meeting", m)
                    if (shotStep !== "meetings") { shot("meetings"); shotStep = "meetings" } else castWindow.nextForTest()
                } else if (st.step === "content" && !st.content) {
                    const ppt = arg("cast-ppt", "")
                    // --cast-ppt-file=<json>: a deck ({name, url, driveId,
                    // itemId}) for an account whose Office recent list is
                    // empty, listed as if it were recent.
                    const pf = arg("cast-ppt-file", "")
                    if (pf && st.pptFiles.length === 0 && step > 10) castWindow.pptFiles = [JSON.parse(pf)]
                    if (ppt !== "") { if (st.pptFiles.length === 0) return; castWindow.pickForTest("ppt", parseInt(ppt)) }
                    else castWindow.pickForTest(arg("cast-content", "screen"), 0)
                } else if (st.step === "content" && st.content) { if (shotStep !== "content") { shot("content"); shotStep = "content" } else castWindow.nextForTest() }
                if (step > 120) { console.warn("CAST gave up"); Qt.quit() }
                return
            }
            if (step < 4) return
            const others = needCallWindow().others ? needCallWindow().others.map(p => p.name) : []
            console.warn("CAST call", step, callBackend.callState, "sharing", callBackend.callSharing, "content", callBackend.callContentJson ? (JSON.parse(callBackend.callContentJson).session || {}).kind || "" : "",
                         "title", needCallWindow().title, "others", JSON.stringify(others))
            if (callBackend.callState === "connected" && connectedAt < 0) connectedAt = step
            if (connectedAt > 0 && (step - connectedAt) * 2 === 20) needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-cast-call.png")))
            // --cast-room-checks (TASK-0270), every 2 s once connected: the
            // Mic without audio, its "Turn audio on?" ask and Turn audio on
            // (muted again after), then Hide Attendees, Pin for me on the
            // room and unpin (CASTCHK lines, -cast-<name>.png).
            if (connectedAt > 0 && connectedAt < 1e9 && Qt.application.arguments.indexOf("--cast-room-checks") >= 0) {
                const k = step - connectedAt
                const grab = n => needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-cast-" + n + ".png")))
                const log = what => console.warn("CASTCHK", what, JSON.stringify(needCallWindow().micForTest()), JSON.stringify(needCallWindow().roomForTest()))
                if (k === 12) { log("mic before"); grab("mic") }
                else if (k === 13) { needCallWindow().runControl("MicrophoneButton"); log("mic pressed") }
                else if (k === 14) { log("asking"); grab("ask") }
                else if (k === 15) needCallWindow().audioAskForTest().confirm()
                else if (k === 17) { log("audio on"); grab("audio-on") }
                else if (k === 18) { if (callBackend.callMuted) log("still muted"); else callBackend.toggleMute() }
                else if (k === 19) { log("muted again"); grab("muted-again") }
                else if (k === 20) { log("room alert"); grab("alert") }
                else if (k === 21) needCallWindow().hideAttendeesForTest()
                else if (k === 22) { log("hidden"); grab("hidden") }
                else if (k === 23) { const r = needCallWindow().myRoom; console.warn("CASTCHK pin", r); needCallWindow().pinPerson(r) }
                else if (k === 25) { log("pinned"); grab("pinned") }
                else if (k === 26) needCallWindow().unpinPerson(needCallWindow().myRoom)
                else if (k === 28) { log("unpinned"); grab("unpinned") }
            }
            // --cast-room-remote (TASK-0273), every 2 s once connected: the
            // room's ··· ▸ Control Room System, then once its remote shows,
            // its buttons one at a time (RRCHK lines with the pane's JSON,
            // -cast-rr-<name>.png): Mic, Video, Captions (each twice),
            // volume down / up, the layouts it offers, then Disconnect room
            // (--cast-rr-leave) or Close.
            if (connectedAt > 0 && connectedAt < 1e9 && (Qt.application.arguments.indexOf("--cast-room-remote") >= 0 || rrTest) && harness.tileTestDone) {
                const k = step - connectedAt
                const grab = n => needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-cast-rr-" + n + ".png")))
                const rr = () => { try { return JSON.parse(callBackend.roomRemoteJson || "{}") } catch (e) { return {} } }
                const room = (needCallWindow().others || []).find(p => !!p.room)
                // --tile-menu-test: from the room's video tile ··· instead
                // of its People row.
                const fromTile = Qt.application.arguments.indexOf("--tile-menu-test") >= 0
                if (k === 8 && !fromTile) { needCallWindow().side = "people"; console.warn("RRCHK room", room ? room.name : "none") }
                else if (k >= 9 && room && rrStage === 0) {
                    if (fromTile) { needCallWindow().side = ""; needCallWindow().tileHoverForTest = room.id; needCallWindow().requestTileMenuForTest(room.id); console.warn("RRCHK tile menu", JSON.stringify(needCallWindow().tileMenuItemsForTest())) }
                    else needCallWindow().participantMenuForTest(room.id)
                    grab("menu"); rrStage = 1
                }
                else if (rrStage === 1) {
                    if (fromTile) { needCallWindow().tileHoverForTest = ""; needCallWindow().tileMenuCloseForTest(); needCallWindow().tileMenuChooseForTest(room.id, "controlRoom") }
                    else { needCallWindow().closeParticipantMenuForTest(); needCallWindow().openRoomRemote(room.id, room.name) }
                    grab("loading"); rrStage = 2
                }
                else if (rrStage === 2 && rrAt < 0) {
                    const v = rr()
                    console.warn("RRCHK", k, JSON.stringify(v))
                    if (v.view === "remote") { rrAt = k; grab("remote") }
                    else if (v.view === "error") { grab("error"); rrAt = 1e9 }
                } else if (rrAt > 0 && rrAt < 1e9) {
                    const v = rr(), s = v.state || {}, media = (v.caps || {}).mediaControls || [], lay = (v.caps || {}).stageLayoutControls || []
                    const plan = []
                    if (media.indexOf("toggleMute") >= 0) plan.push(() => s.toggleMute ? "unmute" : "mute", () => s.toggleMute ? "unmute" : "mute")
                    if (media.indexOf("toggleCamera") >= 0) plan.push(() => s.toggleCamera ? "cameraOff" : "cameraOn", () => s.toggleCamera ? "cameraOff" : "cameraOn")
                    if (media.indexOf("toggleCaptions") >= 0) {
                        plan.push(() => s.toggleCaptions ? "captionsOff" : "captionsOn")
                        // --rr-captions-hold=<s>: leave the room's captions
                        // on that long (4 s a step) before turning them off.
                        for (let h = 0; h < Math.ceil(parseInt(arg("rr-captions-hold", "0")) / 4); h++) plan.push(() => "")
                        plan.push(() => s.toggleCaptions ? "captionsOff" : "captionsOn")
                    }
                    plan.push(() => "volumeDown", () => "volumeUp")
                    lay.forEach(l => plan.push(() => l))
                    const i = Math.floor((k - rrAt - 1) / 2)
                    if ((k - rrAt) % 2 === 0) { console.warn("RRCHK state", JSON.stringify(v)); grab("step" + i) }
                    else if (i < plan.length) { const c = plan[i](); if (c) { console.warn("RRCHK press", c); callBackend.roomRemoteCommand(c) } }
                    else if (i === plan.length) {
                        if (Qt.application.arguments.indexOf("--cast-rr-leave") >= 0) { console.warn("RRCHK press leaveMeeting"); callBackend.roomRemoteCommand("leaveMeeting") }
                        else { console.warn("RRCHK close"); needCallWindow().side = ""; callBackend.roomRemoteClose() }
                    } else if (i === plan.length + 2) { console.warn("RRCHK end", JSON.stringify(v)); grab("end"); rrAt = 1e9 }
                }
            }
            // --cast-end: End meeting for everyone (the room too) instead of
            // leaving.
            if (connectedAt > 0 && (step - connectedAt) * 2 >= parseInt(arg("cast-stay", "60"))) {
                const end = Qt.application.arguments.indexOf("--cast-end") >= 0
                console.warn("CAST leaving", end ? "(ending the meeting)" : "")
                if (end) callBackend.endMeeting(); else callBackend.hangUp()
                connectedAt = 1e9
            }
            if (connectedAt >= 1e9 && (callBackend.callState === "" || callBackend.callState === "ended")) { console.warn("CAST done"); Qt.quit() }
        }
    }
    ]
}
