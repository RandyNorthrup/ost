// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --personal-rsvp-test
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

    // --personal-rsvp-test=<subject> --personal-rsvp-steps=<a,b,...> <shot.png>
    // (TASK-0397, a personal account's invitation, live): the meeting's
    // event page (this week), then each step in turn: Accept, Tentative or
    // Decline as the page's RSVP menu sends it ("card:Accept" … from the
    // event's card), or "remove" (Remove from calendar, a cancelled
    // meeting's); after each the calendar is read
    // again and the event's answer (or that it is gone) logged and
    // pictured. Logs PRSVP lines.
    Timer {
        readonly property var args: Qt.application.arguments
        readonly property string subject: (args.find(a => a.startsWith("--personal-rsvp-test=")) || "").slice(21)
        readonly property var steps: (args.find(a => a.startsWith("--personal-rsvp-steps=")) || "--personal-rsvp-steps=").slice(22).split(",").filter(x => x)
        running: subject.length > 0 && backend.signedIn
        interval: 2000; repeat: true
        property int tick: 0
        property int done: 0
        onTriggered: {
            const shot = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            const log = (...a) => console.warn("PRSVP", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const page = () => needCalendar().personalPageForTest()
            const reload = () => calendarBackend.loadCalendar(needCalendar().iso(needCalendar().start), needCalendar().iso(new Date(needCalendar().start.getTime() + 7 * 86400000)))
            const ev = () => needCalendar().eventBySubject(subject) || needCalendar().events.find(e => (e.subject || "").endsWith(subject))
            tick++
            if (tick === 2) { rail.current = "calendar"; needCalendar().view = "week"; needCalendar().start = needCalendar().startFor(new Date()); reload(); return }
            if (tick < 4) return
            // Each step: open the page (t 0), log it (t 2), answer (t 3),
            // log the page (t 6), read the calendar (t 7), log the event (t 9).
            const t = (tick - 4) % 10
            if (done >= steps.length) { if (t === 0) Qt.quit(); return }
            const step = steps[done], e = ev()
            // ("card:<answer>": the same from the event's card.)
            const card = step.startsWith("card:"), answer = card ? step.slice(5) : step, peek = needCalendar().personalPeekForTest()
            const view = () => card ? peek.stateForTest() : (page() ? page().stateForTest() : "closed")
            if (t === 0) { log("event", step, e ? { subject: e.subject, response: e.response, cancelled: e.is_cancelled, organizer: e.is_organizer } : null); if (!e) done = steps.length; else if (card) peek.show(e, null); else needCalendar().openPage(e) }
            else if (t === 2) { log(card ? "card before" : "page before", step, view()); shot((done + 1) + "-" + step.replace(":", "-") + "-before") }
            else if (t === 3) { if (card && answer === "remove") peek.removeForTest(); else if (card) peek.pickForTest(["Accept", "Tentative", "Decline"].indexOf(answer)); else if (!page()) return; else if (answer === "remove") page().removeFromCalendar(); else page().respond(answer) }
            else if (t === 6) { log(card ? "card after" : "page after", step, view()); shot((done + 1) + "-" + step.replace(":", "-") + "-after") }
            else if (t === 7) { if (card) peek.close(); else if (page()) page().back(); reload() }
            else if (t === 9) { const x = ev(); log("calendar after", step, x ? { subject: x.subject, response: x.response, cancelled: x.is_cancelled } : "gone"); shot((done + 1) + "-" + step.replace(":", "-") + "-calendar"); done++ }
        }
    }
    ]
}
