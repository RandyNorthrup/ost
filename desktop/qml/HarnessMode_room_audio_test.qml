// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --room-audio-test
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

    // --room-audio-test: the pre-join screen with a connected room device
    // (Teams' BYOD Room audio): what it found and picked, the Room audio
    // card's geometry, then its room picker open; screenshots in /tmp/act.
    Timer {
        running: Qt.application.arguments.indexOf("--room-audio-test") >= 0 && backend.signedIn
        interval: 2500; repeat: true
        property int step: 0
        property bool roomShot: false
        onTriggered: {
            const st = step++
            const card = () => {
                var col = needPreJoin().contentItem.children
                var out = []
                var walk = it => { for (var i = 0; i < it.children.length; i++) { var c = it.children[i]; if (c.Accessible && (c.Accessible.role === Accessible.RadioButton) && c.visible) { var p = c.mapToItem(null, 0, 0); out.push([c.Accessible.name, Math.round(p.y * 10) / 10, Math.round(c.height * 10) / 10]) } walk(c) } }
                walk(needPreJoin().contentItem)
                return out
            }
            // --room-audio-test --manage-devices: Settings ▸ Devices ▸ Manage devices.
            if (Qt.application.arguments.indexOf("--manage-devices") >= 0) {
                if (st === 0) { rail.current = "settings"; needSettings().pageForTest("devices", "connected") }
                else if (st === 1) window.contentItem.grabToImage(r => r.saveToFile("/tmp/act/manage-devices.png"))
                else Qt.quit()
                return
            }
            if (st === 0) { const a = Qt.application.arguments.find(x => x.startsWith("--room-audio-join=")); needPreJoin().openMeetNow(a ? a.split("=")[1] : "", "OST room audio test") }
            else if (st === 1) { console.warn("ROOMS", callBackend.roomDevices(), "audio", needPreJoin().audio, "room", JSON.stringify(needPreJoin().room), "canJoin", needPreJoin().canJoin, "mic", settingsBackend.setting("micDevice"), "speaker", settingsBackend.setting("speakerDevice")); console.warn("CARDS", JSON.stringify(card())); needPreJoin().contentItem.grabToImage(r => r.saveToFile("/tmp/act/room-prejoin.png")) }
            else if (st === 2) { needPreJoin().roomPickerForTest() }
            else if (st === 3) needPreJoin().contentItem.grabToImage(r => r.saveToFile("/tmp/act/room-picker.png"))
            else if (st === 4) { needPreJoin().room = null; console.warn("CLEARED canJoin", needPreJoin().canJoin); needPreJoin().contentItem.grabToImage(r => r.saveToFile("/tmp/act/room-none.png")) }
            else if (st === 5) { needPreJoin().audio = "computer"; console.warn("CARDS-COMPUTER", JSON.stringify(card())) }
            // --room-audio-test=join: join with the room device (muted), the
            // call's notice, then leave.
            else if (st === 6 && Qt.application.arguments.some(x => x.startsWith("--room-audio-join="))) { needPreJoin().pickRoom(needPreJoin().rooms.select); needPreJoin().close(); needPreJoin().join(false, true, false); interval = 4000 }
            else if (st >= 7 && st < 20 && Qt.application.arguments.some(x => x.startsWith("--room-audio-join="))) {
                console.warn("CALL", callBackend.callState, "roomJoined", needCallWindow().roomDeviceJoined, "notice body", needCallWindow().roomNoticeBody, "dismissed", needCallWindow().roomNoticeDismissed, "count", settingsBackend.setting("byodSdmUfdTriggerCount"), "screens", Qt.application.screens.length, "roomMode", needCallWindow().roomMode)
                if (callBackend.callState === "connected" && !roomShot) { roomShot = true; needCallWindow().contentItem.grabToImage(r => r.saveToFile("/tmp/act/room-call.png")) }
                else if (roomShot && callBackend.callState === "connected") callBackend.hangUp()
                else if (roomShot && callBackend.callState !== "connected") { console.warn("LEFT", callBackend.callState); step = 30 }
            }
            else if (st > 6) Qt.quit()
        }
    }
    ]
}
