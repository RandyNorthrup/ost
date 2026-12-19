// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --preheat-test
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

    // --preheat-test: Teams' pre-join preheat (TASK-0215; docs/spec/
    // call-and-meeting-window.md §1.8k). The meeting is --join-url=<link>
    // (--preheat-subject=<title> names it), else a solo meeting of yours
    // made now for 30 minutes ("OST TEST 215 preheat", deleted at the end).
    // The pre-join window opens (its call is joined hidden); PREHEAT lines
    // log its Phone audio state every 2 s until known (-preheat-prejoin.png,
    // then -preheat-phone.png). Then:
    // --preheat-cancel cancels (the call is left), --preheat-join joins
    // (muted; held in a lobby it waits up to 2 minutes to be let in),
    // --preheat-expire waits 70 s (Teams leaves the preheated call after a
    // minute) and joins afresh; --join-stay=<s> stays, then it leaves
    // (-preheat-call.png). --preheat-host instead joins at once and, for
    // --join-stay, logs who the roster and the lobby show (a preheated
    // pre-join must show in neither) and, with --preheat-host-admit, lets
    // in whoever waits; then it leaves.
    Timer {
        running: Qt.application.arguments.indexOf("--preheat-test") >= 0 && backend.signedIn
        interval: 2000; repeat: true
        property int step: 0
        property var ev: null
        property int doneAt: -1
        property int joinedAt: -1
        property int inCallSteps: 0
        function arg(n) { return Qt.application.arguments.indexOf(n) >= 0 }
        readonly property string given: harness.joinUrl
        readonly property string subject: (Qt.application.arguments.find(a => a.startsWith("--preheat-subject=")) || "").slice(18) || "OST TEST 215 preheat"
        onTriggered: {
            const capPre = tag => needPreJoin().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-preheat-" + tag + ".png")))
            const capCall = tag => needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-preheat-" + tag + ".png")))
            const log = (...a) => console.warn("PREHEAT", "t=" + step * 2, ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const names = () => JSON.parse(callBackend.callRosterJson || "[]").map(p => p.name || p.displayName || p.id)
            const lobby = () => JSON.parse(callBackend.callLobbyJson || "[]").map(p => p.name)
            const host = arg("--preheat-host")
            // --preheat-in-call=<link>: be in that meeting first (muted),
            // then open the pre-join (Teams preheats it there too).
            const inCall = (Qt.application.arguments.find(a => a.startsWith("--preheat-in-call=")) || "").slice(18)
            if (inCall && step === 0) { window.muteOnJoin = true; callBackend.joinMeeting(inCall, "OST in-call meeting") }
            if (inCall && !harness.preheatOpened && callBackend.callState !== "connected") {
                if (step % 3 === 0) log("waiting to be in the first meeting", callBackend.callState)
                if (step > 60) { log("never in the first meeting"); Qt.quit() }
                step++; return
            }
            if (step === 0 || (inCall && !ev && step >= 1 && !harness.preheatEventAsked)) {
                harness.preheatEventAsked = true; harness.preheatEventAt = step
                if (inCall) log("in the first meeting", callBackend.callPeer)
                if (given) ev = { join_url: given, subject: subject, id: "" }
                else {
                    const s = new Date(); s.setSeconds(0, 0); const e = new Date(s.getTime() + 30 * 60000)
                    backend.createEvent(subject, s.toISOString(), e.toISOString(), "", true)
                }
            } else if (!ev && step <= harness.preheatEventAt + 8) {
                const found = (calendarBackend.calendarJson ? JSON.parse(calendarBackend.calendarJson) : []).find(x => x.subject === subject && x.join_url)
                if (found) { ev = found; log("event made", subject) }
                if (step === harness.preheatEventAt + 8 && !ev) { log("no event"); Qt.quit() }
                step++; return
            } else if (ev && step < 100 && !harness.preheatOpened) {
                harness.preheatOpened = true
                log(host ? "host joining" : "opening pre-join", ev.subject)
                needPreJoin().openFor(ev.join_url, ev.subject, ev.start_utc, ev.end_utc)
                harness.preheatOpenedAt = step
                if (host) { needPreJoin().close(); needPreJoin().join(false, true, false); joinedAt = step }
            } else if (host && doneAt < 0) {
                if (step % 2 === 0) log("host", callBackend.callState, "roster", names(), "lobby", lobby())
                if (arg("--preheat-host-admit") && callBackend.callState === "connected") {
                    const l = JSON.parse(callBackend.callLobbyJson || "[]")
                    if (l.length) { log("admitting", l[0].name); callBackend.admitFromLobby(l[0].id, l[0].name, false) }
                }
                if (step === joinedAt + 5 + harness.joinStay) { log("host leaving"); callBackend.hangUp(); doneAt = step }
            } else if (joinedAt < 0 && doneAt < 0) {
                const t = step - harness.preheatOpenedAt
                if (t <= 12 || t % 5 === 0) log("prejoin phone", callBackend.prejoinPhoneJson, "audio", needPreJoin().audio)
                if (t === 2) capPre("prejoin")
                if (t === 9) capPre("phone")
                const joinAt = arg("--preheat-expire") ? 36 : 10
                if (arg("--preheat-cancel") && t === 10) { log("cancelling"); needPreJoin().cancel(); doneAt = step }
                else if ((arg("--preheat-join") || arg("--preheat-expire")) && t === joinAt) {
                    log("joining", arg("--preheat-expire") ? "after the preheat expired" : "the preheated call")
                    needPreJoin().close(); needPreJoin().join(false, true, false); joinedAt = step
                }
            } else if (joinedAt >= 0 && doneAt < 0) {
                const t = step - joinedAt
                if (t % 3 === 0) log("joined", callBackend.callState, "muted", callBackend.callMuted, "roster", names())
                if (t === 4) capCall("call")
                // Held in the lobby: wait to be let in (2 minutes at most).
                if (callBackend.callState === "lobby" && t < 60) { step++; joinedAt++; return }
                if (t === 6 + harness.joinStay) { log("leaving", callBackend.callState); callBackend.hangUp(); doneAt = step }
            } else if (doneAt >= 0) {
                // Never quit while still in a call: leave first.
                if (callBackend.callState !== "" && callBackend.callState !== "ended") {
                    if ((step - doneAt) % 5 === 4) { log("still in the call", callBackend.callState, "- leaving"); callBackend.hangUp() }
                    step++; inCallSteps++; return
                }
                // (Counted from when the call was over, so the test event
                // is still deleted.)
                const t = step - doneAt - inCallSteps
                if (t === 3) log("after", "state", JSON.stringify(callBackend.callState), "prejoin visible", needPreJoin().visible)
                if (t === 4 && ev && ev.id && !given) backend.deleteEvent(ev.id)
                if (t === 6) calendarBackend.loadCalendar(new Date(Date.now() - 86400000).toISOString().slice(0, 19) + "Z", new Date(Date.now() + 86400000).toISOString().slice(0, 19) + "Z")
                if (t === 8) { if (!given) log("event still there", (calendarBackend.calendarJson ? JSON.parse(calendarBackend.calendarJson) : []).some(x => x.subject === subject)); Qt.quit() }
            }
            step++
        }
    }
    ]
}
