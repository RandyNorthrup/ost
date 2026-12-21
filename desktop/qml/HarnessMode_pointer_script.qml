// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --pointer-script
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
        id: pointerScript
        readonly property var cmds: ((Qt.application.arguments.find(a => a.startsWith("--pointer-script=")) || "").slice(17)).split(";").filter(c => c)
        running: cmds.length > 0 && backend.signedIn && step < cmds.length
        interval: 400; repeat: true
        property int step: 0
        property real until: 0
        onTriggered: {
            if (Date.now() < until) return
            const c = cmds[step], i = c.indexOf(":")
            const op = c.slice(0, i), arg = c.slice(i + 1)
            const xy = arg.split(",").map(Number)
            const dir = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=.").slice(8) + "/"
            if (op === "hover") pointerTyper.hover(xy[0], xy[1], 0)
            else if (op === "click") { pointerTyper.hover(xy[0], xy[1], 0); pointerTyper.hover(xy[0], xy[1], 1); pointerTyper.hover(xy[0], xy[1], 2) }
            else if (op === "wait") until = Date.now() + Number(arg)
            else if (op === "shot") window.contentItem.grabToImage(r => r.saveToFile(dir + arg + ".png"))
            else if (op === "open") chatBackend.selectChat(arg, (chatList.chats.find(ch => ch.id === arg) || { name: "" }).name)
            console.warn("POINTER", c)
            step++
        }
    }
    ]
}
