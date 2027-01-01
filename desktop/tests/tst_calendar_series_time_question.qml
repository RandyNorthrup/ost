// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import "../qml" as Ost

// Outlook's "Edit series" question (Save, Cancel) before a whole series is
// saved with another time, as Teams 26334 asks (slot tl2, TASK-1201): its
// changed meetings match the series again. A new title, one occurrence, and
// this and all following events ask nothing. Offscreen (tools/ci/qml-tests.sh).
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
        name: "CalendarSeriesTimeQuestion"
        when: windowShown

        /// Weekly on Monday, 4 times from 2027-02-01.
        readonly property var weekly: ({
            pattern: { type: "weekly", interval: 1, daysOfWeek: ["monday"], firstDayOfWeek: "sunday" },
            range: { type: "numbered", startDate: "2027-02-01", numberOfOccurrences: 4 }
        })
        /// The series opened from its second meeting, then its scope picked.
        function open(scope) {
            const form = view.needForm()
            form.openEvent({ id: "AAMkOcc=", subject: "Weekly", event_type: "occurrence", series_master_id: "AAMkSeries=", is_organizer: true,
                             start_utc: "2027-02-08T19:00:00Z", end_utc: "2027-02-08T19:30:00Z", recurrence: weekly }, true)
            if (scope !== "occurrence") form.setScopeForTest(scope)
            verify(form.outlookPage, "Outlook's page")
            actions.clear()
            return form
        }
        function anHourLater(form) { form.startAt = new Date(form.startAt.getTime() + 3600000); form.endAt = new Date(form.endAt.getTime() + 3600000); form.markDirty() }
        function sent() {
            const out = []
            for (let k = 0; k < actions.count; k++) if (actions.signalArguments[k][0] === "update") out.push(JSON.parse(actions.signalArguments[k][1]))
            return out
        }
        function button(item, label) {
            if (item.visible && item.label === label) return item
            for (const k of item.children) { const b = button(k, label); if (b) return b }
            return null
        }
        function press(dialog, label) {
            tryVerify(() => dialog.opened)
            const b = button(dialog.contentItem, label)
            verify(b, label)
            mouseClick(b)
            tryVerify(() => !dialog.visible)
        }
        function cleanup() {
            view.needForm().dialogForTest("editSeriesDialog").close()
            view.formOpen = false
        }

        function test_another_time_for_the_series_asks_first() {
            const form = open("series"), ask = form.dialogForTest("editSeriesDialog")
            anHourLater(form)
            compare(form.recurrenceEdited, false, "the repeat is as it was")
            form.primaryAction()
            tryVerify(() => ask.opened)
            compare(sent().length, 0, "nothing goes before the answer")
            press(ask, "Cancel")
            compare(sent().length, 0, "nor after Cancel")
            compare(form.startAt.toISOString(), "2027-02-08T20:00:00.000Z", "the form stays with the new time")
            form.primaryAction()
            press(ask, "Save")
            const s = sent()
            compare(s.length, 1)
            compare(s[0].form.scope, "series")
            compare(s[0].form.timesChanged, true)
            compare(s[0].form.recurrenceChanged, false)
        }

        function test_only_its_end_asks_too() {
            const form = open("series")
            form.endAt = new Date(form.endAt.getTime() + 1800000); form.markDirty()
            form.primaryAction()
            tryVerify(() => form.dialogForTest("editSeriesDialog").opened)
            compare(sent().length, 0)
        }

        function test_what_asks_nothing_data() {
            return [
                { tag: "a new title of the series", scope: "series", change: f => f.setSubject("Weekly, renamed") },
                { tag: "another time of one meeting", scope: "occurrence", change: anHourLater },
                { tag: "another time of this and all following events", scope: "following", change: anHourLater }
            ]
        }
        function test_what_asks_nothing(d) {
            const form = open(d.scope), ask = form.dialogForTest("editSeriesDialog")
            d.change(form)
            form.primaryAction()
            verify(!ask.visible, "no question")
            compare(sent().length, 1)
            compare(sent()[0].form.scope, d.scope)
        }

        function test_a_time_put_back_asks_nothing() {
            const form = open("series")
            anHourLater(form)
            form.startAt = new Date("2027-02-08T19:00:00Z"); form.endAt = new Date("2027-02-08T19:30:00Z")
            form.primaryAction()
            verify(!form.dialogForTest("editSeriesDialog").visible)
        }
    }
}
