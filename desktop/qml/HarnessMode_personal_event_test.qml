// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --personal-event-test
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

    // --personal-event-test=<subject> <shot.png> (TASK-0387, a personal
    // account): the calendar's card for that meeting (today's week), its
    // event page (read view logged and pictured), Share meeting invite,
    // Cancel meeting's question (dismissed), Edit (the title gets " 2",
    // Save), the page again, and with --personal-event-cancel Cancel
    // meeting; --personal-event-view stops after the page (an invitee's).
    // Logs PEVENT lines.
    Timer {
        property int step: 0
        readonly property string subject: (Qt.application.arguments.find(a => a.startsWith("--personal-event-test=")) || "").slice(22)
        running: subject.length > 0 && backend.signedIn
        interval: 3000; repeat: true
        onTriggered: {
            const shot = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            const log = (...a) => console.warn("PEVENT", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const page = () => needCalendar().personalPageForTest()
            const reload = () => calendarBackend.loadCalendar(needCalendar().iso(needCalendar().start), needCalendar().iso(new Date(needCalendar().start.getTime() + 7 * 86400000)))
            step++
            // (This week from Sunday: a work week starting tomorrow would miss today.)
            if (step === 3) { rail.current = "calendar"; needCalendar().view = "week"; needCalendar().start = needCalendar().startFor(new Date()); reload() }
            else if (step === 5) { const e = needCalendar().eventBySubject(subject); log("event", !!e, e ? e.is_organizer : null); if (e) needCalendar().personalPeekForTest().show(e, null) }
            else if (step === 6) shot("card")
            else if (step === 7) { needCalendar().personalPeekForTest().close(); log("opened", needCalendar().pageForTest(subject)) }
            else if (step === 10) { log("page", page() ? page().stateForTest() : null); shot("page") }
            // (--personal-event-view: the card and page only, e.g. an invitee's.)
            else if (step === 11) { if (Qt.application.arguments.indexOf("--personal-event-view") >= 0) { Qt.quit(); return } page().shareDialogForTest().open() }
            else if (step === 12) { log("share", page().shareDialogForTest().inviteText()); shot("share") }
            else if (step === 13) { page().shareDialogForTest().close(); page().cancelAskForTest().open() }
            else if (step === 14) { shot("cancel-ask"); page().cancelAskForTest().close() }
            else if (step === 15) page().editForTest()
            else if (step === 16) { page().setTitleForTest(subject + " 2"); log("edit", page().stateForTest()); shot("edit") }
            else if (step === 17) page().saveNow()
            else if (step === 22) reload()
            else if (step === 25) { log("renamed", needCalendar().events.some(e => e.subject === subject + " 2")); log("opened again", needCalendar().pageForTest(subject + " 2")) }
            else if (step === 28) { log("page2", page() ? page().stateForTest() : null); shot("page2") }
            else if (step === 29) { if (Qt.application.arguments.indexOf("--personal-event-cancel") < 0) { Qt.quit(); return } page().cancelMeeting() }
            else if (step === 34) reload()
            else if (step === 37) { log("cancelled gone", !needCalendar().events.some(e => (e.subject || "").indexOf(subject) === 0)); Qt.quit() }
        }
    }
    ]
}
