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

        // The peek card (Teams' card, s0857 2026-12-26): an invitation that
        // asks for no response shows RSVP ▾ in place of the inline answers;
        // its menu opens with the focus on Accept and sends without an email.
        // One that asks for one keeps the inline answers.
        function test_the_peek_card_offers_an_rsvp_menu_when_no_response_is_asked() {
            view.peekEventForTest(invite(false))
            tryVerify(() => view.peekRsvpMenuForTest() !== null, 3000, "RSVP ▾ on the card")
            const b = view.peekRsvpMenuForTest()
            b.forceActiveFocus()
            keyClick(Qt.Key_Space)
            const m = view.rsvpNoResponseMenuForTest()
            tryVerify(() => m.opened, 3000, "the menu opens")
            compare(m.items.map(i => i.label).join(","), "Accept,Decline,Tentative", "Teams' order")
            compare(m.current, 0, "on Accept")
            tryVerify(() => m.keysHere, 3000, "the focus in the menu")
            keyClick(Qt.Key_Return)
            const a = sent()
            verify(a, "an answer went")
            compare(a.response, "Accept")
            compare(a.send, false, "no email")
            // Asked for a response: no RSVP ▾ on the card.
            view.peekEventForTest(invite(true))
            wait(50)
            compare(view.peekRsvpMenuForTest(), null, "the inline answers instead")
        }

        // (A series' meeting from the right-click menu: that meeting only, by
        // the same rule.)
        function test_a_series_meeting_not_requested_no_email() {
            const e = invite(false)
            e.event_type = "occurrence"
            e.series_master_id = "master-1"
            view.tileAct(e, "rsvp:Accept")
            const a = sent()
            compare(a.send, false, "no email")
            compare(a.series, false, "that meeting only")
            compare(a.id, e.id)
        }
    }
}
