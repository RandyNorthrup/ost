// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import "../qml" as Ost

// A new series' end in the event form (TASK-1147), by mouse: Outlook's form
// in Teams 26334 ends a new series three months on for daily, 25 weeks for
// weekly and twelve months for monthly, from the Start date as it is when
// the repeat is picked; Teams' own New meeting window (a channel meeting's)
// gives none. An endless series stays endless on every edit but a new unit.
// The end shows before saving: in the sentence, the Until field and its
// name, or "Choose an end date" without one. Offscreen (tools/ci/qml-tests.sh).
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
        name: "CalendarDefaultEnd"
        when: windowShown

        // (Through `data`, so a menu, a Popup, is found too, and into a
        // Popup's own content.)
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
        // (Items only: a handler has no Accessible.)
        function isItem(it) { return it.width !== undefined && it.visible !== undefined }
        function named(item, name) {
            return find(item, it => isItem(it) && it.visible && it.Accessible.name === name)
        }
        // A menu's row by its words, once the menu is open.
        function pickRow(menu, label) {
            tryVerify(() => menu.opened, 2000, "the menu opens")
            let row = null
            tryVerify(() => (row = find(menu.contentItem, it => isItem(it) && it.visible && it.Accessible.role === Accessible.MenuItem && it.Accessible.name === label)) !== null, 2000, label)
            // (Once the menu has laid its rows out: it measures them as it opens.)
            tryVerify(() => menu.height > 2 * row.height, 2000, "the rows laid out")
            mouseClick(row)
            tryVerify(() => !menu.opened, 2000, "the menu closes")
        }
        function menuOf(item) {
            return find(item, it => it.picked !== undefined && it.opened !== undefined && it.items !== undefined)
        }
        // A click once the item's row or column has placed it (a positioner
        // lays its items out as it polishes: before, two bar buttons share a
        // place).
        function click(item) {
            for (let p = item.parent; p; p = p.parent)
                if (p.spacing !== undefined) { waitForItemPolished(p); break }
            mouseClick(item)
        }
        // Set recurrence (the form's dialog).
        function dialogOf(form) {
            return find(form, it => typeof it.openWith === "function" && typeof it.kept === "function")
        }
        function day(d) { return d ? [d.getFullYear(), d.getMonth() + 1, d.getDate()].join("-") : null }

        function cleanup() {
            const form = view.needForm()
            const dlg = dialogOf(form)
            if (dlg && dlg.opened) dlg.close()
            form.timeOpen = false
            view.formOpen = false
        }

        // The repeat list of a new meeting: Daily on Thursday Dec 31 opens
        // Set recurrence until Mar 31 (T1 leg A); the series saved ends then.
        function test_a_new_daily_meeting_ends_three_months_on() {
            view.formOpen = true
            const form = view.needForm()
            form.openNew(new Date(2026, 11, 31, 10, 0), [], null)
            compare(form.defaultEnds, true, "your own calendar: Outlook's form")
            const box = named(form, "Recurrence")
            verify(box, "the repeat list")
            click(box)
            pickRow(menuOf(box), "Daily")
            const dlg = dialogOf(form)
            tryVerify(() => dlg.opened, 2000, "Set recurrence")
            compare(day(dlg.end), "2027-3-31", "until Mar 31, 2027")
            verify(form.summary(dlg.kept()).indexOf("until") > 0, form.summary(dlg.kept()))
            // Week instead: 25 weeks from the Start date (Jun 24).
            const unit = named(dlg.contentItem, "Repeat unit")
            click(unit)
            pickRow(menuOf(unit), "Week")
            compare(day(dlg.end), "2027-6-24", "a new unit's own end")
            form.saveDialogRepeat()
            compare(day(form.recurrence.end), "2027-6-24")
            const sent = form.sentRecurrence(form.recurrence)
            compare(day(sent.range.endDate), "2027-6-24", "sent with that end")
        }

        // Teams' New meeting window (a channel meeting's) sends no end.
        function test_a_channel_meeting_gets_no_end() {
            view.formOpen = true
            const form = view.needForm()
            form.openNew(new Date(2026, 11, 31, 10, 0), [], { teamId: "t", teamName: "Team", channelId: "c", channelName: "General" })
            compare(form.defaultEnds, false)
            const box = named(form, "Recurrence")
            click(box)
            pickRow(menuOf(box), "Daily")
            const dlg = dialogOf(form)
            tryVerify(() => dlg.opened, 2000)
            compare(dlg.end, null, "no end")
        }

        // An existing one-off event made a Series on Fri Dec 25: weekly
        // until Jun 18 (T1 leg B), shown in the Until field and its name;
        // Remove end date leaves "Choose an end date".
        function test_series_on_an_event_ends_25_weeks_on_and_shows_it() {
            view.formOpen = true
            const form = view.needForm()
            form.openEvent({ id: "AAMkOneOff=", subject: "Plan", event_type: "singleInstance", is_organizer: true,
                             start_utc: "2026-12-25T12:00:00Z", end_utc: "2026-12-25T12:30:00Z" }, true)
            verify(form.outlookEdit, "Outlook's form")
            const series = find(form, it => it.label === "Series" && it.radio === true && it.visible)
            verify(series, "the Series button")
            click(series)
            compare(day(form.recurrence.end), "2027-6-18", "Jun 18, 2027")
            tryVerify(() => named(form, "Occurs every Friday until Jun 18, 2027") !== null, 2000, "the Until field, named for the repeat")
            const remove = named(form, "Remove end date")
            verify(remove)
            click(remove)
            compare(form.recurrence.end, null, "no end")
            tryVerify(() => named(form, "Occurs every Friday. Choose an end date.") !== null, 2000, "Choose an end date")
            compare(named(form, "Occurs every Friday until Jun 18, 2027"), null)
        }

        // The end from the keyboard: the Until field and "Choose an end
        // date" are Tab stops, outlined, and Space or Enter opens the
        // calendar.
        function test_the_end_opens_from_the_keyboard() {
            view.formOpen = true
            const form = view.needForm()
            form.openEvent({ id: "AAMkOneOff=", subject: "Plan", event_type: "singleInstance", is_organizer: true,
                             start_utc: "2026-12-25T12:00:00Z", end_utc: "2026-12-25T12:30:00Z" }, true)
            click(find(form, it => it.label === "Series" && it.radio === true && it.visible))
            let until = null
            tryVerify(() => (until = named(form, "Occurs every Friday until Jun 18, 2027")) !== null, 2000, "the Until field")
            const picker = find(form, it => typeof it.openPicker === "function" && it.bare === true && it.x === until.x && it.y === until.y)
            verify(picker, "Until's calendar")
            const pop = find(picker, it => it.opened !== undefined && it.year !== undefined && it.month !== undefined)
            verify(pop, "its popup")
            // Tab from the item before it lands on it.
            until.nextItemInFocusChain(false).forceActiveFocus()
            keyClick(Qt.Key_Tab)
            verify(until.activeFocus, "a Tab stop")
            verify(find(until, it => isItem(it) && it.visible && it.border !== undefined && it.border.width === 2) !== null, "outlined")
            keyClick(Qt.Key_Space)
            tryVerify(() => pop.opened, 2000, "Space opens the calendar")
            pop.close()
            tryVerify(() => !pop.opened, 2000)
            click(named(form, "Remove end date"))
            let choose = null
            tryVerify(() => (choose = named(form, "Occurs every Friday. Choose an end date.")) !== null, 2000, "Choose an end date")
            choose.nextItemInFocusChain(false).forceActiveFocus()
            keyClick(Qt.Key_Tab)
            verify(choose.activeFocus, "a Tab stop")
            keyClick(Qt.Key_Return)
            tryVerify(() => pop.opened, 2000, "Enter opens the calendar")
            pop.close()
        }

        // A series with no end, as read: moving its Start, a new interval
        // and another weekday keep it endless; a new unit gives it the
        // unit's end, as Outlook's form does (T1 leg C kept noEnd).
        function test_an_endless_series_stays_endless_but_for_a_new_unit() {
            view.formOpen = true
            const form = view.needForm()
            form.openEvent({ id: "AAMkSeriesMaster=", subject: "Plan", event_type: "seriesMaster", is_organizer: true,
                             start_utc: "2026-12-24T18:00:00Z", end_utc: "2026-12-24T18:30:00Z",
                             recurrence: { pattern: { type: "weekly", interval: 1, daysOfWeek: ["thursday"] }, range: { type: "noEnd", startDate: "2026-12-24" } } }, true, "series")
            form.timeOpen = true
            compare(form.recurrence.end, null, "read without an end")
            tryVerify(() => named(form, "Occurs every Thursday. Choose an end date.") !== null, 2000, "Choose an end date")
            const s = new Date(form.startAt); s.setDate(s.getDate() + 7)
            form.setStart(s)
            compare(form.recurrence.end, null, "Start moved: still no end")
            // Repeat every 2 (the number's menu).
            const every = find(form, it => it.picked !== undefined && it.opened !== undefined && it.items && it.items.length === 10 && it.items[0].label === "1")
            verify(every, "the interval menu")
            click(every.parent)
            pickRow(every, "2")
            compare(form.recurrence.interval, 2)
            compare(form.recurrence.end, null, "a new interval: still no end")
            const fri = named(form, "Friday")
            verify(fri, "Friday's circle")
            click(fri)
            compare(form.recurrence.end, null, "another weekday: still no end")
            const unit = find(form, it => it.picked !== undefined && it.opened !== undefined && it.items && it.items.length === 4 && it.items[0].label === "day")
            verify(unit, "the unit menu")
            click(unit.parent)
            pickRow(unit, "day")
            compare(form.recurrence.unit, "day")
            compare(day(form.recurrence.end), "2027-3-31", "a new unit: its end, from the Start date")
            // (Every 2 days: Teams' words for it aren't read, so the summary's,
            // which name the count and the end.)
            const said = form.summary(form.recurrence)
            verify(said.indexOf("every 2 days") >= 0 && said.indexOf("until") >= 0, said)
            tryVerify(() => named(form, said) !== null, 2000, "shown before saving")
        }
    }
}
