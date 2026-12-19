// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --group-call-nmc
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

    // --group-call-nmc=<chat name> ("~" for spaces): TASK-0208's group call
    // check. Joins the chat's ongoing group call (--group-call-start calls
    // the chat instead), then logs and captures the bar and More with New
    // meeting controls off and on, at 1280 and 856 (the setting is put
    // back), and hangs up. GCNMC lines; pictures -gc-*.png.
    Timer {
        readonly property string chat: (Qt.application.arguments.find(a => a.startsWith("--group-call-nmc=")) || "").slice(17).replace(/~/g, " ")
        running: chat.length > 0 && backend.signedIn && chatList.chats.some(c => c.name === chat)
        interval: 2500; repeat: true
        property int step: 0
        property string was: ""
        // --group-call-stay=<s>: stay that much longer before hanging up.
        readonly property int stay: Math.round(Number((Qt.application.arguments.find(a => a.startsWith("--group-call-stay=")) || "=0").split("=")[1]) / 2.5)
        onTriggered: {
            const shot = n => needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-gc-" + n + ".png")))
            const log = t => console.warn("GCNMC", t, needCallWindow().width, callBackend.callState, "scheduled", needCallWindow().scheduled, "adhoc", needCallWindow().adhocMeeting,
                                          "organizer", needCallWindow().organizer, "role", needCallWindow().myRole, JSON.stringify(needCallWindow().ubar))
            const setNmc = on => { settingsBackend.setSetting("newMeetingControls", on ? "true" : "false"); needCallWindow().newControls = on }
            const answer = Qt.application.arguments.indexOf("--group-call-answer") >= 0
            if (step === 0) { const c = chatList.chats.find(c => c.name === chat); chatBackend.selectChat(c.id, c.name) }
            else if (step === 1) {
                // --group-call-answer: wait for the chat's call to ring here, then answer it (audio only).
                if (answer && callBackend.callState !== "ringing") return
                if (answer) callBackend.acceptCall(false)
                else if (Qt.application.arguments.indexOf("--group-call-start") >= 0) callBackend.startCall()
                // --group-call-huddle: the chat's Meet now (nobody rung).
                else if (Qt.application.arguments.indexOf("--group-call-huddle") >= 0) callBackend.meetNow()
                else callBackend.joinGroupCall()
            }
            else if (step === 4 && !callBackend.callMuted) callBackend.toggleMute()
            else if (step === 8) { was = settingsBackend.setting("newMeetingControls"); setNmc(false); needCallWindow().side = ""; needCallWindow().width = 1280 }
            else if (step === 9) { log("off-1280"); shot("off-1280") }
            else if (step === 10) needCallWindow().width = 856
            else if (step === 11) { log("off-856"); shot("off-856") }
            else if (step === 12) { setNmc(true); needCallWindow().width = 1280 }
            else if (step === 13) { log("on-1280"); shot("on-1280") }
            else if (step === 14) needCallWindow().newMoreForTest()
            else if (step === 15) {
                shot("on-more")
                console.warn("GCNMC grid", JSON.stringify(needCallWindow().newGridItems.map(e => e.label)), "list",
                             JSON.stringify(needCallWindow().newListItems.map(e => (e.label || "|") + (e.submenu ? " [" + e.submenu.map(s => s.label || "|").join(", ") + "]" : ""))))
            }
            else if (step === 16) { needCallWindow().closeMenusForTest(); setNmc(was === "true") }
            else if (step === 17 + stay) { console.warn("GCNMC leaving", callBackend.callState); callBackend.hangUp() }
            else if (step === 20 + stay) { console.warn("GCNMC after", callBackend.callState); Qt.quit() }
            else if (step > 17 && step < 17 + stay && step % 8 === 0) console.warn("GCNMC staying", callBackend.callState, "roster", callBackend.callRosterJson.length)
            step++
        }
    }
    ]
}
