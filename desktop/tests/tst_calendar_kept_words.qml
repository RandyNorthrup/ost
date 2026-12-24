// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import "../qml" as Ost

// CalendarView's part of the event form's words for a series' kept repeat
// (TASK-1065): it asks its keptRepeatSource (Main's calendarBackend) with
// the rule as read, what changed, the rule a save sends (as onSubmit sends
// it: Graph's pattern and range, the range from the series' start day) and
// the start; without a source the form keeps its own words. Offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 1200
    height: 900

    Ost.Theme { id: theme }

    // The calendar backend's part: what it was asked.
    QtObject {
        id: backend
        readonly property var log: ({ args: "" })
        function keptRepeatText(argsJson) {
            log.args = argsJson
            return "Occurs on the second Monday of every month"
        }
    }

    Ost.CalendarView {
        id: view
        anchors.fill: parent
    }

    TestCase {
        name: "CalendarKeptWords"
        when: windowShown

        readonly property var graph: ({
            pattern: { type: "relativeMonthly", interval: 1, daysOfWeek: ["monday"], index: "second" },
            range: { type: "numbered", startDate: "2027-01-11", numberOfOccurrences: 12 }
        })

        function test_the_backend_is_asked_with_the_rule_a_save_sends() {
            view.keptRepeatSource = backend
            const start = new Date(2027, 0, 11, 9, 0)
            const sent = { patternType: 3, monthly: { interval: 2, dayOfMonth: 11 }, range: { startDate: start, endDate: null } }
            compare(view.keptRepeatText({ read: graph, marks: [true, false, false] }, sent, start),
                    "Occurs on the second Monday of every month")
            const a = JSON.parse(backend.log.args)
            compare(a.read, graph)
            compare(a.marks, [true, false, false])
            compare(a.recurrence, view.sentRecurrence(sent, start), "as onSubmit sends it")
            compare(a.recurrence.pattern.monthly.interval, 2)
            compare(a.recurrence.range.startDate, view.isoLocal(new Date(2027, 0, 11)))
            compare(a.start, start.toISOString())
        }

        function test_the_form_is_given_the_view_as_its_source() {
            view.keptRepeatSource = backend
            backend.log.args = ""
            const form = view.needForm()
            verify(form, "the form")
            compare(form.keptRepeatSource, view)
            // The form's repeat box, a series' rule as read: the backend's words.
            form.startAt = new Date(2027, 0, 11, 9, 0)
            form.recurrence = form.fromGraph(graph, form.startAt)
            compare(form.summary(form.recurrence), "Occurs on the second Monday of every month")
            compare(JSON.parse(backend.log.args).read, graph)
        }

        function test_without_a_source_there_are_no_words() {
            view.keptRepeatSource = null
            backend.log.args = ""
            const start = new Date(2027, 0, 11, 9, 0)
            compare(view.keptRepeatText({ read: graph, marks: [false, false, false] }, { patternType: 3, monthly: { interval: 1, dayOfMonth: 11 } }, start), "")
            compare(backend.log.args, "")
        }
    }
}
