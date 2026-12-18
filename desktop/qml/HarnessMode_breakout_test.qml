// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --breakout-test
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

    // --breakout-test (with --join-test, as the organizer): once someone
    // else is in the meeting, walk Teams' Rooms pane — create one room
    // (automatic), the Assign dialog, Settings, open the rooms, an
    // announcement ("OST test 100: …"), Rename, close the rooms, Remove
    // rooms — capturing each step ("-rooms-<n>.png") and logging the rooms.
    Timer {
        running: Qt.application.arguments.indexOf("--breakout-test") >= 0 && (callBackend.callState === "connected" || needCallWindow().retryReason !== "")
        interval: 3000; repeat: true
        property int step: -1
        // --breakout-wait=<s>: stay that long with the rooms open (after
        // "opened") before going on, for the other side to act.
        property real holdUntil: 0
        onTriggered: {
            if (Date.now() < holdUntil) return
            const shot = n => needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-rooms-" + n + ".png")))
            const heldShot = n => { var w = needCallWindow().heldWindowForTest(); if (w) w.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-rooms-" + n + ".png"))) }
            const joinTest = Qt.application.arguments.indexOf("--breakout-join") >= 0
            const log = t => console.warn("BREAKOUTTEST", t, JSON.stringify(needCallWindow().breakoutRooms))
            const lobby = JSON.parse(callBackend.callLobbyJson || "[]")
            if (lobby.length) { console.warn("BREAKOUTTEST admitting", lobby[0].name); callBackend.admitFromLobby(lobby[0].id, lobby[0].name, false); return }
            // --breakout-solo: don't wait for anyone (rooms without people).
            if (step < 0) { if (needCallWindow().people.some(p => !p.you) || Qt.application.arguments.indexOf("--breakout-solo") >= 0) step = 0; return }
            step++
            const t = needCallWindow().roomsForTest
            ;({
                // Rooms an earlier run left behind go first.
                1: () => { if (needCallWindow().breakoutRooms.length) { log("removing earlier rooms"); needCallWindow().breakoutRun("delete_all", {}) } t("pane") },
                2: () => shot("create"),
                // --breakout-late=<mri>: someone not in the meeting yet is
                // assigned to Room 1 too (they join once it's open).
                3: () => needCallWindow().createBreakoutRooms(1, "automatic", (Qt.application.arguments.find(a => a.startsWith("--breakout-late=")) || "").slice(16).split(",").filter(m => m)),
                // --breakout-manual: nobody is moved automatically (people
                // get "Join room") and they may return to the main meeting.
                5: () => { if (Qt.application.arguments.indexOf("--breakout-manual") >= 0) needCallWindow().breakoutRun("settings", { auto_move: false, allow_return: true }) },
                6: () => { log("created"); shot("manage") },
                7: () => t("assign"),
                8: () => shot("assign"),
                9: () => { t("close"); t("settings") },
                10: () => shot("settings"),
                11: () => t("back"),
                12: () => needCallWindow().breakoutRun("open", { threads: needCallWindow().breakoutRooms.map(r => r.thread) }),
                20: () => {
                    log("opened"); shot("open")
                    var wait = parseInt((Qt.application.arguments.find(a => a.startsWith("--breakout-wait=")) || "").slice(16)) || 0
                    if (wait > 0) { console.warn("BREAKOUTTEST waiting", wait); holdUntil = Date.now() + wait * 1000 }
                },
                21: () => t("announce"),
                22: () => shot("announce"),
                23: () => { t("close"); needCallWindow().breakoutRun("announce", { message: "OST test 100: breakout announcement from OST" }) },
                25: () => t("rename"),
                26: () => shot("rename"),
                27: () => { t("close"); t("csv") },
                28: () => shot("csv"),
                29: () => t("close"),
                // --breakout-join: the organizer's Join on the room's menu
                // (the main meeting held), then Leave room.
                30: () => { if (joinTest) { console.warn("BREAKOUTTEST joining"); needCallWindow().joinRoomAsOrganizer(needCallWindow().breakoutRooms[0]) } },
                36: () => { if (joinTest) { console.warn("BREAKOUTTEST in room", callBackend.callHeldMeetingJson, callBackend.callState, JSON.stringify(needCallWindow().leaveItems)); shot("joined"); heldShot("held") } },
                38: () => { if (joinTest) needCallWindow().leaveRoom(true) },
                43: () => { if (joinTest) { console.warn("BREAKOUTTEST resumed", callBackend.callHeldMeetingJson || "none", callBackend.callState, callBackend.callPeer, "role", needCallWindow().myRole, "people", JSON.stringify(needCallWindow().people.map(p => p.name)), "time", needCallWindow().seconds, "bar", JSON.stringify(needCallWindow().ubar.bar)); shot("resumed") } },
                46: () => needCallWindow().breakoutRun("close", { threads: needCallWindow().breakoutRooms.map(r => r.thread) }),
                49: () => { log("closed"); shot("closed") },
                // --breakout-join-unopened: add "Room 2" (never opened) and
                // Join it from its menu: the join fails and the main meeting
                // is back, its window saying why.
                // --breakout-unopened-wait=<s>: add "Room 2" (never opened)
                // and stay that long, for someone else to try it.
                50: () => { if (Qt.application.arguments.indexOf("--breakout-join-unopened") >= 0 || Qt.application.arguments.some(a => a.startsWith("--breakout-unopened-wait="))) needCallWindow().breakoutRun("add", { name: "Room 2" }) },
                52: () => {
                    var wait = parseInt((Qt.application.arguments.find(a => a.startsWith("--breakout-unopened-wait=")) || "").slice(25)) || 0
                    var room = needCallWindow().breakoutRooms.find(r => r.name === "Room 2")
                    if (wait > 0) { console.warn("BREAKOUTTEST unopened room", room ? room.join_url : "none", "waiting", wait); holdUntil = Date.now() + wait * 1000 }
                },
                53: () => {
                    var room = needCallWindow().breakoutRooms.find(r => r.name === "Room 2")
                    if (Qt.application.arguments.indexOf("--breakout-join-unopened") >= 0 && room) { console.warn("BREAKOUTTEST joining the unopened room", room.open); needCallWindow().joinRoomAsOrganizer(room) }
                },
                55: () => { if (Qt.application.arguments.indexOf("--breakout-join-unopened") >= 0) { console.warn("BREAKOUTTEST soon after the unopened room", callBackend.callHeldMeetingJson || "none", callBackend.callState, callBackend.callPeer, "alert", needCallWindow().breakoutAlert ? needCallWindow().breakoutAlert.text : ""); shot("unopened-join-alert") } },
                58: () => { if (Qt.application.arguments.indexOf("--breakout-join-unopened") >= 0) { console.warn("BREAKOUTTEST after the unopened room", callBackend.callHeldMeetingJson || "none", callBackend.callState, callBackend.callPeer, "role", needCallWindow().myRole, "people", JSON.stringify(needCallWindow().people.map(p => p.name)), "alert", needCallWindow().breakoutAlert ? needCallWindow().breakoutAlert.text : "", "status", backend.statusText, "retry", needCallWindow().retryReason, "held window", !!needCallWindow().heldWindowForTest()); shot("unopened-join"); heldShot("unopened-held") } },
                // The room's retry screen: Dismiss, then Resume the held
                // main meeting (as Teams, nothing resumes it by itself).
                59: () => { if (Qt.application.arguments.indexOf("--breakout-join-unopened") >= 0 && needCallWindow().retryReason) { console.warn("BREAKOUTTEST dismissing the retry screen; resuming"); needCallWindow().retryReason = ""; window.resumeHeldMeeting() } },
                60: () => { log("later"); shot("later"); t("remove") },
                61: () => shot("remove"),
                62: () => { t("close"); needCallWindow().breakoutRun("delete_all", {}) },
                65: () => { log("removed"); shot("removed") },
                66: () => console.warn("BREAKOUTTEST done")
            }[step] || (() => {}))()
        }
    },

    Connections {
        target: callBackend
        enabled: Qt.application.arguments.indexOf("--breakout-test") >= 0
        function onBreakoutActionDone(action, error) { console.warn("BREAKOUTTEST action", action, error || "ok") }
    }
    ]
}
