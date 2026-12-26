// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import "../qml" as Ost

// The calendar's right-click Accept, Tentative and Decline (TASK-0857.01 #5):
// the answer goes with an email to the organizer only when the organizer
// requested responses, as Teams' every answer (notifyOrganizer:
// isResponseRequested). What is sent: calendarAction("respond")'s `send`.
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 1200
    height: 900

    Ost.Theme { id: theme }

    Ost.CalendarView {
        id: view
        anchors.fill: parent
    }

    SignalSpy {
        id: actions
        target: view
        signalName: "calendarAction"
    }

    TestCase {
        name: "CalendarAnswerSend"
        when: windowShown

        function invite(requested) {
            return { id: "answer-send-" + requested, ical_uid: "u", event_type: "singleInstance", start_utc: "2027-01-21T18:00:00Z",
                     is_organizer: false, response: "notResponded", response_requested: requested }
        }

        function sent() {
            const all = actions.signalArguments.filter(a => a[0] === "respond")
            return all.length ? JSON.parse(all[all.length - 1][1]) : null
        }

        function init() {
            actions.clear()
        }

        function test_not_requested_no_email() {
            view.tileAct(invite(false), "rsvp:Accept")
            const a = sent()
            verify(a, "an answer went")
            compare(a.response, "Accept")
            compare(a.send, false, "no email: the organizer didn't request responses")
        }

        function test_requested_an_email() {
            view.tileAct(invite(true), "rsvp:Decline")
            const a = sent()
            verify(a, "an answer went")
            compare(a.response, "Decline")
            compare(a.send, true, "an email: responses requested")
        }

        function test_unknown_counts_as_requested() {
            const e = invite(true)
            delete e.response_requested
            view.tileAct(e, "rsvp:Tentative")
            compare(sent().send, true, "no flag read: as before")
        }
    }
}
