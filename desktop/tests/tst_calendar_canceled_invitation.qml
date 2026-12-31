// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import "../qml" as Ost

// An invitation its organizer canceled (TASK-1429): Teams refuses every
// answer to it, so neither the tile's right-click menu nor Outlook's event
// page offers one or a new time; both have Remove event in Delete's place,
// which asks nothing. The conditions are Outlook's own code's.
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 1584
    height: 900

    Ost.Theme { id: theme }

    Ost.CalendarView {
        id: view
        anchors.fill: parent
    }
    Ost.MeetingForm {
        id: form
        anchors.fill: parent
        teamsPage: false
    }

    SignalSpy { id: actions; target: view; signalName: "calendarAction" }
    SignalSpy { id: deletions; target: view; signalName: "deleteEvent" }
    SignalSpy { id: commands; target: form; signalName: "command" }

    TestCase {
        name: "CalendarCanceledInvitation"
        when: windowShown

        readonly property var answers: ["Accept", "Decline", "Tentative", "Propose new time"]

        function invite(canceled, response) {
            const at = new Date(Date.now() + 2 * 86400000)
            at.setHours(10, 0, 0, 0)
            return { id: "canceled-invite", ical_uid: "u", subject: "OST-TEST canceled", event_type: "singleInstance",
                     start_utc: at.toISOString(), end_utc: new Date(at.getTime() + 1800000).toISOString(),
                     is_organizer: false, organizer: "Test 4", organizer_address: "t4@example.com", attendees: [],
                     join_url: "https://teams.microsoft.com/l/meetup-join/x",
                     response: response || "notResponded", response_requested: true, is_cancelled: canceled }
        }
        function menu(e) { return view.tileMenuItemsForTest(e).filter(i => !i.separator) }
        function labels(e) { return menu(e).map(i => i.label) }

        // (The names of the page's bar buttons that show.)
        function bar(e) {
            form.openEvent(e, false)
            wait(100)
            verify(form.outlookRead, "Outlook's page, to read")
            const out = []
            const look = it => {
                if (!it || it.visible === false) return
                if (it.folded !== undefined && it.chevron !== undefined) out.push(it)
                for (let i = 0; i < it.children.length; i++) look(it.children[i])
            }
            look(form)
            return out
        }
        function names(e) { return bar(e).map(b => String(b.Accessible.name)) }

        function init() {
            actions.clear()
            deletions.clear()
            commands.clear()
        }

        function test_the_menu_offers_no_answer() {
            const open = labels(invite(false)), gone = labels(invite(true))
            for (const a of answers) {
                verify(open.includes(a), a + " on a meeting that takes place: " + open)
                verify(!gone.includes(a), "no " + a + " once canceled: " + gone)
            }
            // Nothing else goes or comes but Delete's place.
            compare(gone, open.filter(l => !answers.includes(l)).map(l => l === "Delete" ? "Remove event" : l))
            compare(gone[gone.length - 1], "Remove event")
        }

        function test_your_own_canceled_meeting_keeps_delete() {
            const e = invite(true)
            e.is_organizer = true
            const own = labels(e)
            verify(own.includes("Delete") && !own.includes("Remove event"), "yours: " + own)
        }

        function test_the_menus_remove_event_asks_nothing() {
            const e = invite(true)
            const items = menu(e)
            view.tileAct(e, items[items.length - 1].act)
            compare(deletions.count, 1, "removed at once")
            compare(deletions.signalArguments[0][0], e.id)
            compare(actions.count, 0, "and nothing else sent")
        }

        function test_the_page_offers_no_answer_data() {
            return [{ tag: "not answered", response: "notResponded", there: ["Accept", "Decline", "Follow", "RSVP with note", "Propose new time"] },
                    { tag: "accepted before", response: "accepted", there: ["Accepted"] }]
        }
        function test_the_page_offers_no_answer(row) {
            const open = names(invite(false, row.response))
            for (const n of row.there) verify(open.includes(n), n + " on a meeting that takes place: " + open)
            verify(open.includes("Delete") && !open.includes("Remove event"), "Delete: " + open)
            const gone = names(invite(true, row.response))
            for (const n of row.there) verify(!gone.includes(n), "no " + n + " once canceled: " + gone)
            verify(gone.includes("Remove event") && !gone.includes("Delete"), "Remove event: " + gone)
        }

        function test_the_pages_remove_event() {
            const b = bar(invite(true)).find(x => String(x.Accessible.name) === "Remove event")
            verify(b, "Remove event in the bar")
            mouseClick(b)
            compare(commands.count, 1)
            compare(commands.signalArguments[0][0], "remove")
        }
    }
}
