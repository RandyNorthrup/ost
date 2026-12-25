// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import "../qml" as Ost

// A monthly or yearly series' day choices in the event form (TASK-1098,
// TASK-1096), through CalendarView's update: a series opened and saved with
// its repeat untouched sends no new rule, also one the form can't show
// ("the first weekday"); "On the last Thursday" picked on December 24 is a
// new rule from December 31, the Start date moved there; a yearly one is said
// in Teams' words; a new meeting offers no relative choice yet. Offscreen
// (tools/ci/qml-tests.sh).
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
        name: "CalendarRepeatChoices"
        when: windowShown

        // Teams' "fourth Thursday" series from Thursday December 24, 2026
        // (not the month's last), as Graph reads it.
        readonly property var fourthThursday: ({
            pattern: { type: "relativeMonthly", interval: 1, daysOfWeek: ["thursday"], index: "fourth" },
            range: { type: "noEnd", startDate: "2026-12-24" }
        })
        // A rule the form can't show: the first weekday of every month.
        readonly property var firstWeekday: ({
            pattern: { type: "relativeMonthly", interval: 1, daysOfWeek: ["monday", "tuesday", "wednesday", "thursday", "friday"], index: "first" },
            range: { type: "numbered", startDate: "2027-02-01", numberOfOccurrences: 6 }
        })
        // The fourth Thursday of December, every year.
        readonly property var fourthThursdayOfDecember: ({
            pattern: { type: "relativeYearly", interval: 1, daysOfWeek: ["thursday"], index: "fourth", month: 12 },
            range: { type: "noEnd", startDate: "2026-12-24" }
        })

        function find(item, test) {
            if (test(item))
                return item
            for (let i = 0; i < item.children.length; i++) {
                const found = find(item.children[i], test)
                if (found)
                    return found
            }
            return null
        }
        // A day choice's radio in the time panel, by its words (offscreen,
        // the form itself isn't shown: the radios are there, not visible).
        function radio(form, words) {
            return find(form, it => it.text === words && it.on !== undefined && it.picked !== undefined)
        }

        function open(recurrence, startUtc) {
            const form = view.needForm()
            form.openEvent({
                id: "AAMkSeriesMaster=", subject: "Plan", event_type: "seriesMaster", is_organizer: true,
                start_utc: startUtc, end_utc: startUtc.replace(":00:00Z", ":30:00Z"), recurrence: recurrence
            }, true, "series")
            form.timeOpen = true
            return form
        }
        // The update a save sends. A new repeat asks first (Outlook's "Edit
        // series"), and its Save sends; anything else is sent at once.
        function save(form) {
            form.markDirty()
            actions.clear()
            form.primaryAction()
            if (actions.count === 0)
                form.sendNow()
            const sent = []
            for (let i = 0; i < actions.count; i++)
                if (actions.signalArguments[i][0] === "update")
                    sent.push(JSON.parse(actions.signalArguments[i][1]))
            compare(sent.length, 1, "one update")
            return sent[0].form
        }

        function cleanup() {
            const form = view.needForm()
            form.timeOpen = false
        }

        function test_an_untouched_fourth_thursday_sends_no_new_rule() {
            const form = open(fourthThursday, "2026-12-24T18:00:00Z")
            compare(json(form.recurrence.choice), json({ by: "relative", place: 3 }), "read as the fourth Thursday")
            const fourth = radio(form, "On the fourth Thursday")
            verify(fourth, "the panel offers the fourth Thursday")
            verify(fourth.on, "and has it picked")
            verify(radio(form, "On day 24"), "by date")
            verify(radio(form, "On the last Thursday"), "and the last Thursday")
            compare(form.summary(form.recurrence).indexOf("fourth Thursday") >= 0, true, form.summary(form.recurrence))
            form.setSubject("Plan, moved")
            const f = save(form)
            compare(f.recurrenceChanged, false, "no new rule: the series' own stays")
            // A new count keeps the fourth Thursday: the rule as read goes,
            // with the count (TASK-1065), not the form's "day 24".
            const again = open(fourthThursday, "2026-12-24T18:00:00Z")
            const r = again.recurrence
            again.recurrence = again.repeatTo(r.unit, 2, r.days, r.start, r.end)
            compare(json(again.recurrence.choice), json({ by: "relative", place: 3 }), "still the fourth Thursday")
            const k = save(again)
            compare(k.recurrenceKept, true, "the rule as read")
            compare(k.recurrenceIntervalSet, true)
            compare(k.recurrence.pattern.relativeMonthly.interval, 2)
        }

        function test_an_unshowable_rule_stays_as_read() {
            const form = open(firstWeekday, "2027-02-01T18:00:00Z")
            compare(form.recurrence.choice, null, "no choice of the form's")
            const shown = ["On day 1", "On the first Monday"].map(w => radio(form, w))
            verify(shown.every(r => r && !r.on), "the choices are offered, none picked")
            form.setSubject("Plan, moved")
            compare(save(form).recurrenceChanged, false, "untouched: no new rule")
            // A new count: the rule as read, with the count (TASK-1065).
            const again = open(firstWeekday, "2027-02-01T18:00:00Z")
            const r = again.recurrence
            again.recurrence = again.repeatTo(r.unit, 2, r.days, r.start, r.end)
            const f = save(again)
            compare(f.recurrenceChanged, true)
            compare(f.recurrenceKept, true, "the first weekday kept")
            compare(f.recurrenceIntervalSet, true)
        }

        function test_last_on_a_fourth_week_day_is_a_new_rule_from_the_last() {
            const form = open(fourthThursday, "2026-12-24T18:00:00Z")
            form.pickChoice({ by: "relative", place: 4 })
            compare(form.startAt.getDate(), 31, "the Start date moved to the first last Thursday")
            compare(form.startAt.getMonth(), 11)
            compare(form.recurrence.start.getDate(), 31, "and the series with it")
            verify(radio(form, "On the last Thursday").on, "last picked")
            const f = save(form)
            compare(f.recurrenceChanged, true)
            compare(f.recurrenceKept, false, "a new rule, the form's")
            compare(f.recurrence.pattern.patternType, 4)
            compare(json(f.recurrence.pattern.relativeMonthly), json({ interval: 1, dayOfTheWeek: 4, dayOfTheWeekIndex: 4 }))
        }

        function test_a_yearly_series_has_no_count_and_stays_untouched() {
            const form = open(fourthThursdayOfDecember, "2026-12-24T18:00:00Z")
            compare(json(form.recurrence.choice), json({ by: "relative", place: 3 }))
            verify(radio(form, "On the fourth Thursday of December").on, "the fourth Thursday of December")
            verify(radio(form, "On December 24"), "by date")
            compare(form.summary(form.recurrence).indexOf("Occurs every year on the fourth Thursday of December"), 0, form.summary(form.recurrence))
            form.setSubject("Plan, moved")
            compare(save(form).recurrenceChanged, false)
        }

        // By keyboard the choices are one group, as a radio group is: the
        // picked one is its Tab stop, Down goes to the next, Space picks it
        // and the focus stays on it, though the pick makes the rows anew
        // ("last" from Dec 24 starts Dec 31, where "fourth" isn't offered).
        function test_the_choices_are_one_keyboard_group_that_keeps_the_focus() {
            view.formOpen = true
            const form = open(fourthThursday, "2026-12-24T18:00:00Z")
            const fourth = radio(form, "On the fourth Thursday")
            verify(fourth && fourth.visible, "shown")
            // (The time panel's list; Set recurrence has its own.)
            const list = fourth.parent
            compare(fourth.activeFocusOnTab, false, "not a Tab stop of its own")
            compare(list.activeFocusOnTab, true, "the group is")
            // (Once the form has put the focus on its title, as it opens.)
            wait(0)
            fourth.forceActiveFocus()
            verify(fourth.activeFocus)
            keyClick(Qt.Key_Down)
            const last = radio(list, "On the last Thursday")
            verify(last.activeFocus, "Down: the last Thursday")
            verify(!last.on, "not picked yet")
            keyClick(Qt.Key_Space)
            tryVerify(() => { const r = radio(list, "On the last Thursday"); return r && r.on && r.activeFocus }, 1000, "the focus is on the picked one")
            compare(form.startAt.getDate(), 31, "the series' first day")
            verify(!radio(list, "On the fourth Thursday"), "fourth no longer offered")
            view.formOpen = false
        }

        function test_a_new_meeting_offers_no_relative_choice() {
            const form = view.needForm()
            form.openNew(new Date(2026, 11, 24, 10, 0), [], null)
            compare(form.relativeOffered, false, "off until measured")
            form.recurrence = form.makeRecurrence("month", 1, [4], new Date(2026, 11, 24), null)
            compare(form.recurrence.patternType, 3, "by date")
            compare(json(form.recurrence.monthly), json({ interval: 1, dayOfMonth: 24 }))
        }

        function json(x) { return JSON.stringify(x) }
    }
}
