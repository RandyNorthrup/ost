// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// An event's own text comes with its details, a moment after its page opens.
// An update sent before that, with only the title changed, used to empty the
// text of every event but the first one opened, and what was typed into it
// was thrown away when the details came. What CalendarView hands to the
// engine is read here; what the engine makes of it, in
// src/api/calendar_people_net_tests.rs. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 1200
    height: 900

    // What these read from Main.qml's context.
    Backend { id: backend; mockReturns: ({ safeRichHtml: h => h, regionalFormatsJson: "{}" }) }
    ChatBackend { id: chatBackend }
    CalendarBackend { id: calendarBackend }
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend; Backends.calendar = calendarBackend }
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
        name: "CalendarLateText"
        when: windowShown

        readonly property var form: view.pageFormForTest()
        readonly property var box: form.bodyEditorForTest()

        // (The form before closed first: over one with changes a new one
        // asks "Discard event".)
        function open(id) {
            view.closeForm()
            view.openPage({
                id: id, subject: "Plan", event_type: "singleInstance", is_organizer: true, ical_uid: "ABCD",
                organizer_address: "me@example.test", attendees: [{ address: "ann@example.test", name: "Ann", kind: "required", response: "none" }],
                start_utc: "2027-01-11T18:00:00Z", end_utc: "2027-01-11T18:30:00Z", join_url: "https://example.test/j", location: ""
            })
            compare(form.mode, "edit")
            tryVerify(() => view.openPageForTest().open)
            // (The page puts the focus on its title a turn later.)
            wait(0)
        }
        function detail(id, html) {
            view.actionDone("detail", JSON.stringify({ id: id, body_html: html, attendees: [] }), "")
        }
        function type(text) {
            box.forceActiveFocus()
            for (const c of text) keyClick(c)
        }
        /// The text of what Send update hands to the engine: [changed,
        /// known, its words].
        function sent() {
            actions.clear()
            form.submitForTest()
            for (let i = 0; i < actions.count; i++) {
                if (actions.signalArguments[i][0] !== "update") continue
                const f = JSON.parse(actions.signalArguments[i][1]).form
                return [f.bodyChanged, f.detailsKnown, words(f.bodyHtml)]
            }
            return null
        }
        function words(html) { return String(html).replace(/<style[^]*?<\/style>/g, "").split(/<[^>]+>/).map(w => w.trim()).filter(w => w).join("|") }

        function test_the_title_only_before_the_text_came() {
            open("E1")
            detail("E1", "<p>First agenda</p>")
            open("E2")
            form.typeTitleForTest("Plan 2")
            compare(sent(), [false, false, ""], "the second event keeps its text")
        }
        function test_typed_then_the_text_comes() {
            open("E1")
            type("Bring laptops")
            const at = box.cursorPosition
            detail("E1", "<p>Agenda</p>")
            compare(words(form.bodyHtml()), "Bring laptops|Agenda")
            compare(box.cursorPosition, at, "typing goes on where it was")
            type("!")
            compare(sent(), [true, true, "Bring laptops!|Agenda"])
        }
        function test_typed_and_sent_before_the_text_came() {
            open("E1")
            type("Bring laptops")
            compare(sent(), [true, false, "Bring laptops"], "the engine puts it above the event's own")
        }
        function test_the_text_cant_be_read() {
            open("E1")
            view.actionDone("detail", "", "Couldn't open the event")
            form.typeTitleForTest("Plan 2")
            compare(sent(), [false, false, ""])
        }
        function test_the_text_known() {
            open("E1")
            detail("E1", "<p>Agenda</p>")
            form.typeTitleForTest("Plan 2")
            compare(sent(), [false, true, "Agenda"], "as it was")
            open("E1")
            detail("E1", "<p>Agenda</p>")
            box.forceActiveFocus()
            box.selectAll()
            keyClick(Qt.Key_Delete)
            compare(sent(), [true, true, ""], "emptied by you")
        }
        function test_an_event_without_a_text() {
            open("E1")
            detail("E1", "")
            form.typeTitleForTest("Plan 2")
            compare(sent(), [false, true, ""], "left empty")
            open("E1")
            detail("E1", "")
            type("Agenda")
            compare(sent(), [true, true, "Agenda"])
        }
        /// (The engine keeps a whole-day event as it is while the form took
        /// it for a timed one, unless its times were changed.)
        function test_whether_the_times_were_changed() {
            open("E1")
            form.typeTitleForTest("Plan 2")
            compare(form.form(true, 0).timesChanged, false)
            form.setTimes(new Date("2027-01-11T20:00:00Z"), new Date("2027-01-11T20:30:00Z"), true)
            compare(form.form(true, 0).timesChanged, true)
        }
        function test_a_new_event() {
            open("E1")
            detail("E1", "<p>Agenda</p>")
            view.openForm(null, [], null)
            compare(form.form(true, 0).detailsKnown, true)
            compare(form.form(true, 0).bodyChanged, false)
        }
    }
}
