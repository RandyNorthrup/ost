// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --join-interpreter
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

    // --join-interpreter=<language> (with --join-test --join-stay=<s>,
    // TASK-0225): once in the meeting, INTERP lines every 5 s with the
    // Interpreter state (call_interpreter_json) and the More menu's
    // Interpreter row; 10 s in, Turn on for me in that language (the
    // settings dialog's choice, the voice from --join-interpreter-voice,
    // default "1"); --join-interpreter-off=<s> turns it off for me that
    // many seconds in (--join-interpreter-off-all: for everyone, as the
    // organizer). Pictures -interp-<s>.png every 20 s.
    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--join-interpreter=")) && callBackend.callState === "connected"
        interval: 5000; repeat: true
        property int t: 0
        onTriggered: {
            const arg = k => (Qt.application.arguments.find(a => a.startsWith(k + "=")) || "").slice(k.length + 1)
            const has = k => Qt.application.arguments.indexOf(k) >= 0
            t += 5
            // --join-interpreter-admit: let in whoever waits in the lobby
            // (the test speaker).
            if (has("--join-interpreter-admit")) {
                const lobby = JSON.parse(callBackend.callLobbyJson || "[]")
                lobby.forEach(p => { console.warn("INTERP admitting", p.name); callBackend.admitFromLobby(p.id, p.name, true) })
            }
            const row =(needCallWindow().barMoreItems || []).reduce((a, it) => a.concat(it.submenu || []), []).find(x => x.name === "AiInterpretationButtonForAll")
            console.warn("INTERP", t, callBackend.callInterpreterJson.replace(/"languages":\[[^\]]*\],?/, ""), "row", JSON.stringify(row || null))
            if (t === 10) callBackend.interpreterAction("turnOn", JSON.stringify({ language: arg("--join-interpreter"), voice: arg("--join-interpreter-voice") || "1", balance: 0.8 }))
            const off = parseInt(arg("--join-interpreter-off")) || 0
            if (off > 0 && t === off) callBackend.interpreterAction(has("--join-interpreter-off-all") ? "offForAll" : "offForMe", "{}")
            if (t % 20 === 0) needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-interp-" + t + ".png")))
        }
    }
    ]
}
