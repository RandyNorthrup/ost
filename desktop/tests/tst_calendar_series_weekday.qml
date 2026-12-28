// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import "../qml" as Ost

// Which weekdays a new weekly series has after its Start date moves
// (TASK-1260), as read in Outlook's form in Teams 26334 (testpc2,
// 2026-12-28; what Graph read back after each Save): one weekday goes with
// the Start date, the form's own as well as one picked by hand; several stay;
// a monthly one's day goes with it. A series that was there before, and a
// channel meeting's repeat, aren't measured and stay as they were. Offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 1584
    height: 900

    Ost.Theme { id: theme }

    Ost.CalendarView {
        id: view
        anchors.fill: parent
    }

    TestCase {
        name: "CalendarSeriesWeekday"
        when: windowShown

        function find(item, test, seen) {
            seen = seen || []
            if (!item || seen.indexOf(item) >= 0)
                return null
            seen.push(item)
            if (test(item))
                return item
            const kids = item.data || item.children || []
            for (let i = 0; i < kids.length; i++) {
                const found = find(kids[i], test, seen)
                if (found)
                    return found
            }
            return item.contentItem ? find(item.contentItem, test, seen) : null
        }
        function isItem(it) { return it.width !== undefined && it.visible !== undefined }
        function named(item, name) {
            return find(item, it => isItem(it) && it.visible && it.Accessible.name === name)
        }
        function click(item) {
            for (let p = item.parent; p; p = p.parent)
                if (p.spacing !== undefined) { waitForItemPolished(p); break }
            mouseClick(item)
        }
        // A weekday's circle in the time panel.
        function clickDay(form, name) {
            let circle = null
            tryVerify(() => (circle = named(form, name)) !== null, 2000, name + "'s circle")
            click(circle)
        }
        function day(d) { return d ? [d.getFullYear(), d.getMonth() + 1, d.getDate()].join("-") : null }
        // The series as it is sent: its weekdays, first and last day.
        function sent(form) {
            const r = form.sentRecurrence(form.recurrence)
            return [r.weekly ? r.weekly.daysOfTheWeek.join(",") : "", day(r.range.startDate), day(r.range.endDate)].join(" ")
        }

        function cleanup() {
            const form = view.needForm()
            form.timeOpen = false
            view.formOpen = false
        }

        // Your own one-off event on Mon Dec 28, made a Series: weekly on
        // Mondays until Jun 21, its time panel open.
        function mondays() {
            view.formOpen = true
            const form = view.needForm()
            form.openEvent({ id: "AAMkOneOff=", subject: "Plan", event_type: "singleInstance", is_organizer: true,
                             start_utc: "2026-12-28T12:00:00Z", end_utc: "2026-12-28T12:30:00Z" }, true)
            verify(form.outlookEdit, "Outlook's form")
            click(find(form, it => it.label === "Series" && it.radio === true && it.visible))
            tryVerify(() => named(form, "Occurs every Monday until Jun 21, 2027") !== null, 2000, "as Teams opens it")
            return form
        }
        // The Start date moved to `d` of January 2027, the time kept.
        function startOn(form, d) { form.setStart(new Date(2027, 0, d, form.startAt.getHours(), form.startAt.getMinutes())) }

        // Leg a: Fri Jan 8, then Thu Jan 14.
        function test_the_forms_own_day_goes_with_the_start() {
            const form = mondays()
            startOn(form, 8)
            tryVerify(() => named(form, "Occurs every Friday until Jun 21, 2027") !== null, 2000, "Fridays")
            compare(sent(form), "5 2027-1-8 2027-6-21")
            startOn(form, 14)
            tryVerify(() => named(form, "Occurs every Thursday until Jun 21, 2027") !== null, 2000, "Thursdays")
            compare(sent(form), "4 2027-1-14 2027-6-21")
        }

        // Leg b: Tuesday picked and Monday taken off, then Fri Jan 8.
        function test_a_day_picked_by_hand_goes_with_the_start_too() {
            const form = mondays()
            clickDay(form, "Tuesday")
            clickDay(form, "Monday")
            compare(form.recurrence.days, [2], "Tuesdays")
            startOn(form, 8)
            compare(sent(form), "5 2027-1-8 2027-6-21")
        }

        // Leg c: the only day can't be clicked off; taken off by way of
        // Tuesday and set back, it goes with the Start date.
        function test_the_day_set_back_goes_with_the_start() {
            const form = mondays()
            clickDay(form, "Monday")
            compare(form.recurrence.days, [1], "the only day stays on")
            clickDay(form, "Tuesday")
            clickDay(form, "Monday")
            clickDay(form, "Monday")
            clickDay(form, "Tuesday")
            compare(form.recurrence.days, [1], "Mondays again")
            startOn(form, 8)
            compare(sent(form), "5 2027-1-8 2027-6-21")
        }

        // Leg d: Monday to Wednesday stay.
        function test_several_days_stay() {
            const form = mondays()
            clickDay(form, "Tuesday")
            clickDay(form, "Wednesday")
            startOn(form, 8)
            compare(form.recurrence.days, [1, 2, 3])
            compare(sent(form).split(" ")[0], "1,2,3")
            compare(sent(form).split(" ")[2], "2027-6-21", "its end stays")
        }

        // Leg e: a monthly series is on the new Start's day of the month.
        function test_a_monthly_series_day_goes_with_the_start() {
            const form = mondays()
            const unit = find(form, it => it.picked !== undefined && it.opened !== undefined && it.items && it.items.length === 4 && it.items[0].label === "day")
            unit.picked(2)
            compare(form.recurrence.unit, "month")
            startOn(form, 8)
            compare(form.recurrence.monthly.dayOfMonth, 8)
            compare(day(form.recurrence.end), "2027-12-28", "its end stays")
        }

        // Only the time moved: the day picked stays.
        function test_a_new_time_changes_no_day() {
            const form = mondays()
            clickDay(form, "Tuesday")
            clickDay(form, "Monday")
            const s = new Date(form.startAt); s.setMinutes(s.getMinutes() + 30)
            form.setStart(s)
            compare(form.recurrence.days, [2])
        }

        // A new meeting's repeat, Weekly, from the calendar's New.
        function test_a_new_meetings_weekly_repeat_goes_with_the_start() {
            view.formOpen = true
            const form = view.needForm()
            form.openNew(new Date(2026, 11, 28, 10, 0), [], null)
            compare(form.defaultEnds, true, "your own calendar: Outlook's form")
            form.recurrence = form.defaultSeries()
            compare(form.recurrence.days, [1])
            startOn(form, 8)
            compare(form.recurrence.days, [5])
        }

        // Not measured, so as before: a series that was there, also once its
        // unit was changed and back, and a channel meeting's repeat.
        function test_a_series_that_was_there_keeps_its_day_data() {
            return [{ tag: "as read", change: false }, { tag: "another unit and back", change: true }]
        }
        function test_a_series_that_was_there_keeps_its_day(d) {
            view.formOpen = true
            const form = view.needForm()
            form.openEvent({ id: "AAMkSeriesMaster=", subject: "Plan", event_type: "seriesMaster", is_organizer: true,
                             start_utc: "2026-12-28T12:00:00Z", end_utc: "2026-12-28T12:30:00Z",
                             recurrence: { pattern: { type: "weekly", interval: 1, daysOfWeek: ["monday"] }, range: { type: "noEnd", startDate: "2026-12-28" } } }, true)
            if (d.change) {
                form.recurrence = form.repeatTo("day", 1, [1], form.recurrence.start, null)
                form.recurrence = form.repeatTo("week", 1, [1], form.recurrence.start, null)
                verify(!form.recurrence.read, "a new rule")
            }
            startOn(form, 8)
            compare(form.recurrence.days, [1])
        }
        function test_a_channel_meetings_repeat_keeps_its_day() {
            view.formOpen = true
            const form = view.needForm()
            form.openNew(new Date(2026, 11, 28, 10, 0), [], { teamId: "t", teamName: "Team", channelId: "c", channelName: "General" })
            compare(form.defaultEnds, false)
            form.recurrence = form.defaultSeries()
            startOn(form, 8)
            compare(form.recurrence.days, [1])
        }
    }
}
