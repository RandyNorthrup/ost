// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Who an update of your own channel meeting names (TASK-1256). Its team's
// calendar lists it without its people; they come with its detail, a moment
// after the page opens. A title changed, or its tile dragged, before that
// used to send an empty list, which takes everybody off the meeting. What
// CalendarView hands to the engine is read here; what the engine makes of
// it, in src/api/calendar_people_net_tests.rs. Offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 1200
    height: 900

    // What these read from Main.qml's context.
    Backend { id: backend }
    ChatBackend { id: chatBackend }
    CalendarBackend { id: calendarBackend }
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
        name: "CalendarLatePeople"
        when: windowShown

        readonly property var listed: ({
            id: "E1", subject: "Plan", event_type: "singleInstance", is_organizer: true, calendar_id: "group:g1", ical_uid: "ABCD",
            organizer_address: "me@example.test", group_address: "team@example.test", team_id: "t1", channel_id: "19:c@thread.tacv2",
            start_utc: "2027-01-11T18:00:00Z", end_utc: "2027-01-11T18:30:00Z", join_url: "https://example.test/j", location: "Microsoft Teams Meeting"
        })
        readonly property var people: [
            { address: "team@example.test", name: "Team", kind: "required", response: "none" },
            { address: "ann@example.test", name: "Ann", kind: "required", response: "accepted" },
            { address: "bob@example.test", name: "Bob", kind: "optional", response: "none" },
            { address: "room1@example.test", name: "Room 1", kind: "resource", response: "accepted" }
        ]
        readonly property var form: view.pageFormForTest()

        function open(event) {
            // (The form of the test before, still with its changes: over it
            // a page would ask "Discard event" first.)
            view.formOpen = false
            view.openPage(event || listed)
            compare(form.mode, "edit")
            tryVerify(() => view.openPageForTest().open)
        }
        /// The detail's answer; `list`: its people, or null for none named.
        function detail(list) {
            view.actionDone("detail", JSON.stringify({ id: "E1", body_html: "<p>Agenda</p>", attendees: list }), "")
        }
        /// What Send update hands to the engine.
        function sent() {
            actions.clear()
            form.submitForTest()
            // (Only the people changed: Outlook's "Send update" asks who gets it.)
            form.chooseAudienceForTest(2)
            compare(updates().length, 1, "one update")
            const f = updates()[0].form
            return { people: f.attendees.map(a => a.name + " " + a.type), known: f.attendeesKnown, cleared: f.attendeesCleared, title: f.subject, rooms: f.rooms }
        }
        function updates() {
            const out = []
            for (let i = 0; i < actions.count; i++)
                if (actions.signalArguments[i][0] === "update") out.push(JSON.parse(actions.signalArguments[i][1]))
            return out
        }

        function test_the_title_first_then_the_people() {
            open()
            form.typeTitleForTest("Plan 2")
            detail(people)
            const f = sent()
            compare(f.people, ["Ann Required", "Bob Optional"])
            compare([f.known, f.cleared, f.title], [true, false, "Plan 2"])
        }

        function test_sent_before_the_people_came() {
            open()
            form.typeTitleForTest("Plan 2")
            const f = sent()
            compare(f.people, [])
            compare([f.known, f.cleared, f.title], [false, false, "Plan 2"], "the engine keeps the event's own")
            compare(f.rooms, undefined, "and its rooms")
        }

        function test_the_people_cant_be_read_data() {
            return [{ tag: "the detail failed", fail: true }, { tag: "it names nobody", fail: false }]
        }
        function test_the_people_cant_be_read(d) {
            open()
            form.typeTitleForTest("Plan 2")
            if (d.fail) view.actionDone("detail", "", "Couldn't open the event")
            else detail(null)
            const f = sent()
            compare([f.people, f.known, f.cleared], [[], false, false])
        }

        // The drag's "Event time has changed", Edit: the form's time is
        // changed one turn after the page opens (the calendar agent's find).
        function test_the_tile_dragged() {
            // (Not over the page of the test before, whose save had no answer.)
            view.formOpen = false
            view.moveEvent(listed, new Date("2027-01-11T20:00:00Z"), new Date("2027-01-11T20:30:00Z"))
            tryVerify(() => root.Window.activeFocusItem && root.Window.activeFocusItem.Accessible.name.startsWith("Edit, "))
            keyClick(Qt.Key_Return)
            tryVerify(() => view.openPageForTest().open && form.dirty)
            compare(form.startAt.toISOString(), "2027-01-11T20:00:00.000Z")
            compare(sent().known, false, "sent at once")
            open()
            form.setTimes(new Date("2027-01-11T20:00:00Z"), new Date("2027-01-11T20:30:00Z"), true)
            detail(people)
            compare(sent().people, ["Ann Required", "Bob Optional"])
        }

        function test_added_before_the_people_came() {
            open()
            form.addPerson({ address: "BOB@example.test", name: "Bob again" }, false)
            form.addPerson({ address: "new@example.test", name: "New" }, false)
            let f = sent()
            compare([f.people, f.known], [["Bob again Required", "New Required"], false])
            open()
            form.addPerson({ address: "BOB@example.test", name: "Bob again" }, false)
            form.addPerson({ address: "new@example.test", name: "New" }, false)
            detail(people)
            f = sent()
            compare([f.people, f.known], [["Ann Required", "New Required", "Bob Optional"], true], "once each, as invited")
        }

        function test_taken_off_stays_off() {
            open()
            detail(people)
            form.optional = form.optional.slice(1)
            detail(people)
            let f = sent()
            compare([f.people, f.known, f.cleared], [["Ann Required"], true, false])
            open()
            detail(people)
            form.optional = form.optional.slice(1)
            form.required = form.required.slice(1)
            f = sent()
            compare([f.people, f.known, f.cleared], [[], true, true], "the last one, by you")
        }

        function test_a_meeting_with_nobody() {
            open()
            form.typeTitleForTest("Plan 2")
            detail([])
            const f = sent()
            compare([f.people, f.known, f.cleared], [[], true, false])
        }

        // Your own calendar's events are listed with their people.
        function test_listed_with_its_people() {
            const own = Object.assign({}, listed, { attendees: people.slice(1) })
            open(own)
            form.typeTitleForTest("Plan 2")
            const f = sent()
            compare([f.people, f.known], [["Ann Required", "Bob Optional"], true])
        }

        // Teams for personal use's page: its words go through as they are.
        function test_the_personal_page() {
            backend.personalAccount = true
            view.openPage({ id: "O1", subject: "Call", is_organizer: true, start_utc: "2027-01-11T18:00:00Z", end_utc: "2027-01-11T18:30:00Z" })
            const page = view.personalPage
            verify(page, "the page")
            for (const w of [[true, false], [false, false], [true, true]]) {
                actions.clear()
                page.save({ editingId: "O1", subject: "Call", start: new Date(), end: new Date(), attendees: [], attendeesKnown: w[0], attendeesCleared: w[1] })
                const f = updates()[0].form
                compare([f.attendeesKnown, f.attendeesCleared], w)
            }
            backend.personalAccount = false
        }
    }
}
