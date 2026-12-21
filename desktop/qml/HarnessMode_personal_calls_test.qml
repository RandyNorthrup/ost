// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --personal-calls-test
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

    // --personal-calls-test (TASK-0299): a 1:1 video call to "OST Personal
    // 2", then the "OST TEST 299 personal group" chat's Audio call and its
    // Meet now; each waits up to 60 s to connect, stays 20 s (the call
    // window pictured) and hangs up.
    Timer {
        property int stage: 0
        property int ticks: 0
        property bool placed: false
        running: Qt.application.arguments.indexOf("--personal-calls-test") >= 0 && backend.signedIn
        interval: 1000; repeat: true
        onTriggered: {
            const log = (...a) => console.warn("PCALLS", ...a)
            // (--personal-calls-chat=<name>: that group chat's Audio call only.)
            const only = (Qt.application.arguments.find(a => a.startsWith("--personal-calls-chat=")) || "").slice(22)
            const plan = only ? [[only, "audio"]] : [["OST Personal 2", "video"], ["OST TEST 299 personal group", "audio"], ["OST TEST 299 personal group", "meetnow"]]
            ticks++
            if (stage >= plan.length) { if (ticks > 5) Qt.quit(); return }
            const [name, how] = plan[stage]
            if (!placed) {
                if (ticks < 8) return
                const c = chatList.chats.find(c => c.name === name)
                if (!c) { log("no chat", name); stage++; ticks = 0; return }
                if (chatBackend.currentChatId !== c.id) { rail.current = "chat"; chatBackend.selectChat(c.id, c.name); return }
                if (ticks < 12) return
                log("placing", how, "in", name)
                if (how === "video") callBackend.startVideoCall(); else if (how === "audio") callBackend.startCall(); else callBackend.meetNow()
                placed = true; ticks = 0
                return
            }
            if (ticks % 5 === 0) log(how, "state", callBackend.callState, "t", ticks, "failed pane", callFailedPane.visible)
            if (ticks === 6 && callFailedPane.visible) window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + how + "-failed.png")))
            if (ticks === 80 && callBackend.callState === "connected") needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + how + ".png")))
            if (ticks === 82 || (ticks > 60 && callBackend.callState !== "connected" && callBackend.callState !== "")) { log(how, "hang up at", ticks, callBackend.callState); callBackend.hangUp() }
            if (ticks >= 90 || (ticks > 60 && callBackend.callState === "")) { stage++; placed = false; ticks = 0 }
        }
    }
    ]
}
