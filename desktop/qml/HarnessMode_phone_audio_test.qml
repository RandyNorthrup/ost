// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --phone-audio-test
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

    // --phone-audio-test: Teams' phone audio in a solo meeting of your own
    // (a calendar event "OST TEST 187 phone OST" with nobody invited, now
    // for 30 minutes): the pre-join window's Phone audio (PHONE prejoin
    // lines, phone-prejoin{,-selected}.png), joining with it (camera and
    // computer audio off), "Use phone for audio" as it opens by itself
    // (phone-dialog.png), a number typed and left (phone-number.png; Call
    // me is never pressed), Dial in manually (phone-dialin.png), More with
    // Call me and Facilitator ▸ (phone-more.png) and Meeting info's dial-in
    // block (phone-info.png); then it leaves, logs the call state and
    // deletes the event. --phone-audio-invalid-call also has the meeting
    // call +1 000 000 0000 (a number no phone has; area code 000 doesn't
    // exist) and logs the meeting's answer. --phone-audio-facilitator turns
    // Facilitator on (Teams' alert, then the transcript), captures More ▸
    // Facilitator ▸ and turns it off again.
    Timer {
        running: Qt.application.arguments.indexOf("--phone-audio-test") >= 0 && backend.signedIn
        interval: 5000; repeat: true
        property int step: 0
        property var ev: null
        // --phone-audio-subject=<title>: an existing meeting of yours
        // instead (kept afterwards).
        readonly property string given: (Qt.application.arguments.find(a => a.startsWith("--phone-audio-subject=")) || "").slice(22)
        readonly property string subject: given || "OST TEST 187 phone OST"
        readonly property bool invalidCall: Qt.application.arguments.indexOf("--phone-audio-invalid-call") >= 0
        readonly property bool facilitator: Qt.application.arguments.indexOf("--phone-audio-facilitator") >= 0
        onTriggered: {
            const capCall = tag => needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-phone-" + tag + ".png")))
            const capPre = tag => needPreJoin().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-phone-" + tag + ".png")))
            const dlg = () => needCallWindow().phoneDialogForTest()
            const log = tag => console.warn("PHONE", tag, callBackend.callState, callBackend.callPhoneJson, dlg().showing ? dlg().stateForTest() : "")
            if (step === 0) {
                const old = (calendarBackend.calendarJson ? JSON.parse(calendarBackend.calendarJson) : []).find(x => x.subject === subject && x.join_url)
                const s = new Date(); s.setSeconds(0, 0); const e = new Date(s.getTime() + 30 * 60000)
                if (!old && !given) backend.createEvent(subject, s.toISOString(), e.toISOString(), "", true)
                if (given) calendarBackend.loadCalendar(new Date(Date.now() - 86400000).toISOString().slice(0, 19) + "Z", new Date(Date.now() + 86400000).toISOString().slice(0, 19) + "Z")
            } else if (step >= 1 && step <= 8 && !ev) {
                ev = (calendarBackend.calendarJson ? JSON.parse(calendarBackend.calendarJson) : []).find(x => x.subject === subject && x.join_url) || null
                if (!ev) { step++; return }
                console.warn("PHONE event", subject, given ? "(kept)" : "(made)")
                needPreJoin().openFor(ev.join_url, subject, ev.start_utc, ev.end_utc)
                step = 9; return
            } else if (step === 9 && !ev) { console.warn("PHONE no event"); Qt.quit() }
            else if (step === 11) { console.warn("PHONE prejoin", callBackend.prejoinPhoneJson, needPreJoin().audio); capPre("prejoin") }
            else if (step === 12) { needPreJoin().audio = "phone"; console.warn("PHONE prejoin selected", needPreJoin().audio) }
            else if (step === 13) capPre("prejoin-selected")
            else if (step === 14) { window.cameraOnJoin = false; needPreJoin().close(); needPreJoin().join(false, false, false) }
            else if (step === 18) { log("joined"); capCall("dialog") }
            else if (step === 19) { dlg().typeForTest("4255550100"); log("typed") }
            else if (step === 20) { dlg().blurForTest(); log("left the box"); capCall("number") }
            else if (step === 21) { dlg().view = "dialIn"; log("dial in") }
            else if (step === 22) capCall("dialin")
            else if (step === 23) { dlg().close(); needCallWindow().moreSubmenuForTest("FacilitatorButton") }
            else if (step === 24) { capCall("more"); console.warn("PHONE more", JSON.stringify(needCallWindow().barMoreItems.map(i => i.label || "|"))) }
            else if (step === 25) { needCallWindow().closeMoreForTest(); needCallWindow().runControl("MeetingInfoButton") }
            else if (step === 27) { capCall("info"); console.warn("PHONE info", callBackend.callMeetingInfoJson.length > 0 ? JSON.stringify(JSON.parse(callBackend.callMeetingInfoJson).dial) : "") }
            else if (step === 28 && invalidCall) { needCallWindow().runControl("MeetingInfoButton"); needCallWindow().openPhoneAudio(); dlg().typeForTest("+1 000 000 0000"); log("invalid typed"); dlg().callMe() }
            else if (step > 28 && step < 37 && invalidCall) { log("invalid t" + step); if (step === 30) capCall("calling"); if (step === 36) capCall("call-result") }
            else if (step === 37 && facilitator) { dlg().close(); needCallWindow().facilitatorAction("FacilitatorToggle"); console.warn("PHONE facilitator on asked", needCallWindow().aiFacilitator) }
            else if (step === 38 && facilitator) { capCall("facilitator-ask"); needCallWindow().copilotAskForTest().visible = false; needCallWindow().recordStartForTest("transcription") }
            else if (step === 39 && facilitator) needCallWindow().confirmRecordDialogForTest()
            else if (step === 44 && facilitator) { console.warn("PHONE facilitator", needCallWindow().aiFacilitator, callBackend.callAiFacilitatorVoice, callBackend.callRecordingState); needCallWindow().moreSubmenuForTest("FacilitatorButton") }
            else if (step === 45 && facilitator) { capCall("facilitator-on"); needCallWindow().closeMoreForTest(); needCallWindow().facilitatorAction("FacilitatorToggle") }
            else if (step === 48 && facilitator) { console.warn("PHONE facilitator after off", needCallWindow().aiFacilitator); needCallWindow().moreSubmenuForTest("FacilitatorButton") }
            else if (step === 49 && facilitator) { capCall("facilitator-off"); needCallWindow().closeMoreForTest() }
            else if (step === 50) { log("leaving"); dlg().close(); callBackend.hangUp() }
            else if (step === 52) { console.warn("PHONE after", callBackend.callState); if (ev && ev.id && !given) backend.deleteEvent(ev.id) }
            else if (step === 53) calendarBackend.loadCalendar(new Date(Date.now() - 86400000).toISOString().slice(0, 19) + "Z", new Date(Date.now() + 86400000).toISOString().slice(0, 19) + "Z")
            else if (step === 55) { console.warn("PHONE event still there", (calendarBackend.calendarJson ? JSON.parse(calendarBackend.calendarJson) : []).some(x => x.subject === subject)); Qt.quit() }
            step++
        }
    }
    ]
}
