// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --breakout-watch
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

    // --breakout-watch (with --join-test, as a participant): capture the
    // call window ("-watch-<n>.png") and log whenever the breakout phase
    // changes (the alert, Join room, in a room, Return, closed).
    // --breakout-watch-rejoin: back in the main meeting after a room,
    // join that (closed) room again 15 s later: the move fails and the
    // main meeting goes on.
    Timer {
        running: Qt.application.arguments.indexOf("--breakout-watch") >= 0 && (callBackend.callState !== "" || needCallWindow().retryReason !== "")
        interval: 1500; repeat: true
        property string last: ""
        property int n: 0
        property int backFor: 0
        property int refusedFor: 0
        property int assignedFor: 0
        property bool joinedRoom: false
        property bool rejoined: false
        property bool triedRoom: false
        property int tryFor: 0
        property int inviteFor: 0
        onTriggered: {
            if (Qt.application.arguments.indexOf("--breakout-watch-rejoin") >= 0 && !rejoined && window.lastBreakoutRoom
                    && !window.breakoutMain && callBackend.callState === "connected" && ++backFor === 10) {
                rejoined = true
                console.warn("BREAKOUTWATCH rejoining the closed room", window.lastBreakoutRoom.name, "from", callBackend.callPeer)
                window.goToBreakoutRoom(window.lastBreakoutRoom)
            }
            // --breakout-watch-try=<join link>: once in the main meeting a
            // while, move into that room (one that refuses us, as Teams'
            // own move into a room of your choice): Teams tries once more,
            // then you just stay in the meeting.
            const tryUrl = (Qt.application.arguments.find(a => a.startsWith("--breakout-watch-try=")) || "").slice(21)
            if (tryUrl && !triedRoom && !window.breakoutMain && callBackend.callState === "connected" && ++tryFor === 10) {
                triedRoom = true
                console.warn("BREAKOUTWATCH trying the room", tryUrl.slice(0, 90))
                window.goToBreakoutRoom({ name: "Room 2", join_url: tryUrl, open: true, auto_move: false, move_jitter_ms: 0 })
            }
            // --breakout-watch-join: Join room (the bar's) once a room is
            // assigned to us and open, when nothing moves us there.
            if (Qt.application.arguments.indexOf("--breakout-watch-join") >= 0 && needCallWindow().roomToJoin && !joinedRoom
                    && callBackend.callState === "connected" && window.assignedOpenRoom && ++assignedFor === 8) {
                joinedRoom = true
                console.warn("BREAKOUTWATCH joining the assigned room", window.assignedOpenRoom.name)
                window.goToBreakoutRoom(window.assignedOpenRoom)
            }
            // The room refused us: its retry screen, the main meeting on
            // hold; after a few seconds Dismiss and Resume.
            if (needCallWindow().retryReason === "notAllowedToJoinBreakoutRoom" && ++refusedFor === 5) {
                console.warn("BREAKOUTWATCH dismissing the retry screen; resuming", callBackend.callHeldMeetingJson)
                needCallWindow().retryReason = ""; window.resumeHeldMeeting()
            }
            // --breakout-watch-invite: Join room on Teams' invite once it
            // has shown a while (as its button does).
            if (Qt.application.arguments.indexOf("--breakout-watch-invite") >= 0 && needCallWindow().breakoutInvite && ++inviteFor === 6) {
                console.warn("BREAKOUTWATCH Join room on the invite", needCallWindow().breakoutInvite.name)
                needCallWindow().breakoutInvite = null; window.goToBreakoutRoom(window.assignedOpenRoom)
            }
            const phase = JSON.stringify([needCallWindow().retryReason, needCallWindow().breakoutAlert ? needCallWindow().breakoutAlert.text : (needCallWindow().breakoutInvite ? "invite: " + needCallWindow().breakoutInvite.name : ""), needCallWindow().roomToJoin,
                                          !!window.breakoutMain, needCallWindow().canReturnToMain, callBackend.callState,
                                          window.breakoutRoomState ? window.breakoutRoomState.closed : null, callBackend.callPeer])
            if (phase === last) return
            last = phase; n++
            console.warn("BREAKOUTWATCH", n, phase, "bar", JSON.stringify(needCallWindow().ubar.bar.slice(0, 3)))
            const k = n
            needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-watch-" + k + ".png")))
        }
    }
    ]
}
