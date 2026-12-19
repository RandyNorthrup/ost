// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --personal-meet2-test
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

    // --personal-meet2-test <shot.png> (TASK-0298/0299): Meet ▸ Calls,
    // a link card's Share link and Join (then Leave), and the calendar's
    // New meeting ▸ Meeting options (Who can bypass the lobby ▸ Everyone,
    // Apply), Save, the saved event's page (title edited, Save) and Cancel
    // meeting.
    Timer {
        property int step: 0
        property string subject: ""
        running: Qt.application.arguments.indexOf("--personal-meet2-test") >= 0 && backend.signedIn
        interval: 3000; repeat: true
        onTriggered: {
            const shot = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            const log = (...a) => console.warn("PMEET2", ...a)
            const f = needCalendar().pageFormForTest()
            step++
            if (step === 3) { rail.current = "meet"; needMeet().page = "calls"; needMeet().loadCalls() }
            else if (step === 6) { log("calls", needMeet().recentCalls.length, JSON.stringify(needMeet().recentCalls.slice(0, 4).map(c => [c.peer_name, c.direction, c.state, needMeet().callLength(c), needMeet().callWhen(c)]))); shot("calls") }
            else if (step === 7) needMeet().page = "links"
            else if (step === 9) { log("links", needMeet().links.length); needMeet().shareCard(0); log("share copied", needMeet().lastCopied === (needMeet().links[0] || {}).join_url, needMeet().lastCopied.slice(0, 40)); shot("share") }
            else if (step === 10) { log("join", (needMeet().links[0] || {}).title); needMeet().joinCard(0) }
            else if (step === 13) { log("prejoin", needPreJoin().visible, needPreJoin().title || ""); if (needPreJoin().visible) needPreJoin().join(false, true, false) }
            else if (step === 16) { log("call state", callBackend.callState); needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-callbar.png"))) }
            else if (step === 17) callBackend.hangUp()
            else if (step === 19) { log("after leave", callBackend.callState); rail.current = "calendar" }
            else if (step === 21) { needCalendar().newMeeting(); subject = "OST TEST 299 options " + new Date().toISOString().slice(11, 16); f.prefill(subject, "") }
            else if (step === 22) f.openPersonalOptions()
            else if (step === 25) { const o = f.meetingOptionsForTest; log("options open", o.opened, JSON.stringify(Object.keys(o.options).map(k => [k, o.options[k].currentValue, !!o.options[k].isDisabled]))); log("meeting", JSON.stringify((f.personalMeeting || {}).links || {}).slice(0, 80)); shot("options") }
            else if (step === 26) { const o = f.meetingOptionsForTest; o.change("AutoAdmittedUsers", "Everyone"); o.tryApply() }
            else if (step === 29) { const o = f.meetingOptionsForTest; log("applied", (o.options.AutoAdmittedUsers || {}).currentValue); o.close() }
            else if (step === 30) { shot("form"); f.primaryAction() }
            else if (step === 35) { log("saved, form open", needCalendar().formOpen); calendarBackend.loadCalendar(needCalendar().iso(needCalendar().start), needCalendar().iso(new Date(needCalendar().start.getTime() + 7 * 86400000))) }
            else if (step === 38) { log("page", needCalendar().pageForTest(subject)) }
            else if (step === 41) { shot("page"); f.prefill(subject + " edited", ""); f.primaryAction() }
            else if (step === 46) { calendarBackend.loadCalendar(needCalendar().iso(needCalendar().start), needCalendar().iso(new Date(needCalendar().start.getTime() + 7 * 86400000))) }
            else if (step === 49) { log("edited found", needCalendar().events.some(e => e.subject === subject + " edited")); log("page2", needCalendar().pageForTest(subject + " edited")) }
            else if (step === 52) { f.openCancelForTest(""); shot("cancel") }
            else if (step === 53) f.confirmCancelForTest("")
            else if (step === 58) { calendarBackend.loadCalendar(needCalendar().iso(needCalendar().start), needCalendar().iso(new Date(needCalendar().start.getTime() + 7 * 86400000))) }
            else if (step === 61) { log("cancelled gone", !needCalendar().events.some(e => (e.subject || "").indexOf(subject) === 0)); Qt.quit() }
        }
    }
    ]
}
