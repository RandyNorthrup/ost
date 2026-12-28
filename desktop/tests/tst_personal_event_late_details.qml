// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// TASK-1256: Edit on a personal account's event card starts the form before
// the event's details arrive, and the listing carries no invitees. Those that
// come with the details belong in the form, and until they are in, its save
// says that it doesn't hold them: with one of them added by hand, it took the
// others off the event.
import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

Item {
    id: top
    width: 1300
    height: 900

    Backend { id: backend; userMri: "8:live:me"; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP" }) }) }
    CalendarBackend { id: calendarBackend }
    // (The theme reads the regional formats once: after the backend.)
    property Ost.Theme theme: null
    Component { id: themeC; Ost.Theme {} }
    Component.onCompleted: { Backends.core = backend; Backends.calendar = calendarBackend; theme = themeC.createObject(top) }

    Loader { id: made; active: false; width: 1200; height: 800; sourceComponent: Ost.PersonalEventPage {} }

    TestCase {
        name: "PersonalEventLateDetails"
        when: windowShown && top.theme !== null
        readonly property var v: made.item

        /// The page as Edit on the card opens it: no details yet.
        function editFromTheCard() {
            made.active = false
            made.active = true
            v.detail = {}
            v.event = { id: "e1", subject: "Plan", is_organizer: true, organizer: "Ola", start_utc: "2026-12-28T10:00:00Z", end_utc: "2026-12-28T11:00:00Z", attendees: [] }
            v.startEdit()
        }
        function detailsArrive() {
            v.detail = { body_html: "<p>Notes</p>", attendees: [
                { name: "Ola", address: "ola@example.com", kind: "organizer" },
                { name: "Ann", address: "ann@example.com", kind: "required" },
                { name: "Bob", address: "bob@example.com", kind: "optional" }] }
        }
        function saved() { return v.formForSave().attendees.map(p => p.name + " " + p.type) }
        /// [the form holds the event's people, you took the last one off]
        function says() { const f = v.formForSave(); return [f.attendeesKnown, f.attendeesCleared] }

        function test_the_title_first_then_the_people() {
            editFromTheCard()
            compare([saved(), says()], [[], [false, false]])
            v.setTitleForTest("Plan 2")
            detailsArrive()
            compare(saved(), ["Ann Required", "Bob Optional"])
            compare(says(), [true, false])
            compare(v.formForSave().subject, "Plan 2")
        }

        function test_saved_before_the_people_came_or_unread() {
            editFromTheCard()
            v.setTitleForTest("Plan 2")
            compare([saved(), says()], [[], [false, false]], "before")
            v.detail = { body_html: "<p>Notes</p>", attendees: null }
            compare([saved(), says()], [[], [false, false]], "the answer names nobody")
        }

        function test_added_before_the_people_came() {
            editFromTheCard()
            v.addPerson({ name: "Bob again", address: "BOB@example.com" })
            v.addPerson({ name: "Cat", address: "cat@example.com" })
            compare(says(), [false, false])
            detailsArrive()
            compare(saved(), ["Ann Required", "Bob Optional", "Cat Required"], "once each, as invited")
            compare(says(), [true, false])
        }

        function test_taken_off_stays_off() {
            editFromTheCard()
            detailsArrive()
            v.fPeople = v.fPeople.slice(1)
            v.peopleTouched = true
            detailsArrive()
            compare([saved(), says()], [["Bob Optional"], [true, false]])
            v.fPeople = []
            compare([saved(), says()], [[], [true, true]], "the last one, by you")
        }

        function test_an_event_with_nobody() {
            editFromTheCard()
            v.detail = { body_html: "", attendees: [] }
            compare([saved(), says()], [[], [true, false]])
        }
    }
}
