// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import "../qml" as Ost

// The event form's repeat row (TASK-1154). With the options pane open the
// time panel is too narrow for the row on one line, and Remove end date lay
// outside it: Teams 26334 puts the row on two lines there (T1, testpc2,
// 2026-12-25), and so does OST, every control inside the panel and clicked
// with the mouse. Interval, the unit, the weekdays (one stop, arrows inside
// it) and Remove end date are Tab stops with Fluent's outline; Space or
// Enter act on them. Offscreen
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

    // The words for a series' rule kept as read (CalendarView's part, from
    // the backend's kept_repeat_text): here the rule a save keeps, named.
    QtObject {
        id: savedWords
        function keptRepeatText(kept, r, start) {
            const p = kept.read.pattern
            return "the saved rule: " + p.type + " on day " + p.dayOfMonth + (p.month ? " of month " + p.month : "")
        }
    }

    TestCase {
        name: "CalendarRepeatRow"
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
            form.keptRepeatSource = view
            const dlg = dialogOf(form)
            if (dlg && dlg.opened) dlg.close()
            form.timeOpen = false
            view.formOpen = false
        }

        function weekly(form) {
            view.formOpen = true
            form.openEvent({ id: "AAMkOneOff=", subject: "Plan", event_type: "singleInstance", is_organizer: true,
                             start_utc: "2026-12-25T12:00:00Z", end_utc: "2026-12-25T12:30:00Z" }, true)
            verify(form.outlookEdit, "Outlook's form")
            click(find(form, it => it.label === "Series" && it.radio === true && it.visible))
            tryVerify(() => named(form, "Occurs every Friday until Jun 18, 2027") !== null, 2000, "a weekly series with an end")
        }
        // The panel's visible area (its Flickable), in the form's terms.
        function panelOf(item) {
            for (let p = item.parent; p; p = p.parent)
                if (p.contentHeight !== undefined && p.flicking !== undefined) return p
            return null
        }
        function inside(item, area) {
            const a = area.mapToItem(null, 0, 0), b = item.mapToItem(null, 0, 0)
            return b.x >= a.x && b.y >= a.y && b.x + item.width <= a.x + area.width + 0.5 && b.y + item.height <= a.y + area.height + 0.5
        }

        // A count other than 1 (every 2 months, every 3 weeks on two days,
        // every 2 years): Teams' own words for it aren't read, so the row
        // and the time line say the summary's words, which name the count,
        // not "Occurs on day 25 of every month" (TASK-1159's words are proven
        // for every 1 only).
        function test_the_row_and_the_time_line_name_a_count_other_than_one_data() {
            return [
                { tag: "every 2 months", unit: "month", interval: 2, days: [5], words: "every 2 months" },
                { tag: "every 3 weeks on two days", unit: "week", interval: 3, days: [1, 4], words: "every 3 weeks" },
                { tag: "every 2 years", unit: "year", interval: 2, days: [5], words: "every 2 years" }
            ]
        }
        function test_the_row_and_the_time_line_name_a_count_other_than_one(d) {
            const form = view.needForm()
            weekly(form)
            let r = form.recurrence
            if (r.unit !== d.unit) { form.recurrence = form.repeatTo(d.unit, 1, d.days, r.start, r.end); r = form.recurrence }
            form.recurrence = form.repeatTo(d.unit, d.interval, d.days, r.start, r.end)
            compare(form.recurrence.interval, d.interval)
            const line = form.timeLine()
            verify(line.indexOf(d.words) >= 0, line)
            tryVerify(() => named(form, line) !== null, 2000, "the row says the time line's words: " + line)
            verify(named(form, line).Accessible.role === Accessible.Button, "the end date's box")
        }

        // A series' rule kept as read that the form can't show (no day
        // choice): day 31 opened from its April 30 meeting, February 29 from
        // February 28. Until's name and the time line say the rule a save
        // keeps, not the form's "day 30" or "day 28".
        function test_a_kept_rule_the_form_cant_show_is_said_as_saved_data() {
            return [
                { tag: "day 31 from April 30", at: new Date(2027, 3, 30, 12, 0), wrong: "day 30",
                  graph: { pattern: { type: "absoluteMonthly", interval: 1, dayOfMonth: 31 },
                           range: { type: "endDate", startDate: "2027-01-31", endDate: "2027-12-31" } },
                  saved: "the saved rule: absoluteMonthly on day 31" },
                { tag: "February 29 from February 28", at: new Date(2027, 1, 28, 12, 0), wrong: "28",
                  graph: { pattern: { type: "absoluteYearly", interval: 1, dayOfMonth: 29, month: 2 },
                           range: { type: "endDate", startDate: "2024-02-29", endDate: "2032-02-29" } },
                  saved: "the saved rule: absoluteYearly on day 29 of month 2" }
            ]
        }
        function test_a_kept_rule_the_form_cant_show_is_said_as_saved(d) {
            const form = view.needForm()
            weekly(form)
            form.keptRepeatSource = savedWords
            form.startAt = d.at
            form.recurrence = form.fromGraph(d.graph, d.at)
            compare(form.recurrence.choice, null, "a rule the form can't show")
            verify(!!form.recurrence.end, "with an end, so Until shows")
            let until = null
            tryVerify(() => (until = named(form, d.saved)) !== null, 2000, "Until is named for the rule as saved")
            compare(until.Accessible.role, Accessible.Button, "the end date's box")
            verify(form.repeatPhrase(form.recurrence).indexOf(d.wrong) < 0, form.repeatPhrase(form.recurrence))
            const line = form.timeLine()
            verify(line.indexOf(d.saved) === 0, line)
        }

        // The pane open: the row on two lines, every control inside the
        // panel; Remove end date clicked with the mouse.
        function test_remove_end_date_is_inside_the_panel_with_the_pane_open() {
            const form = view.needForm()
            weekly(form)
            verify(form.paneShown, "the options pane open")
            const remove = named(form, "Remove end date")
            const area = panelOf(remove)
            verify(area, "the time panel's Flickable")
            verify(area.width < 715.71, "a panel too narrow for one line: " + area.width)
            const names = ["Interval", "Unit of time", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday",
                           "Occurs every Friday until Jun 18, 2027", "Remove end date"]
            for (const n of names) {
                const it = named(form, n)
                verify(it, n)
                verify(inside(it, area), n + " inside the panel (" + it.mapToItem(area, 0, 0).x + " + " + it.width + " of " + area.width + ")")
            }
            // Teams' second line: the circles from 18.67, the date at 352.67.
            compare(Math.round(named(form, "Monday").mapToItem(area, 0, 0).x * 100) / 100, 18.67)
            compare(Math.round(named(form, "Occurs every Friday until Jun 18, 2027").mapToItem(area, 0, 0).x * 100) / 100, 352.67)
            click(remove)
            compare(form.recurrence.end, null, "no end")
            tryVerify(() => named(form, "Occurs every Friday. Choose an end date.") !== null, 2000, "Choose an end date")
        }

        // The row from the keyboard: Interval, the unit, the weekdays and
        // Remove end date in turn, each outlined; Space or Enter acts.
        function test_the_repeat_row_works_from_the_keyboard() {
            const form = view.needForm()
            weekly(form)
            const outlined = it => find(it, x => isItem(x) && x.visible && x.border !== undefined && x.border.width === 2) !== null
            const interval = named(form, "Interval")
            interval.nextItemInFocusChain(false).forceActiveFocus()
            keyClick(Qt.Key_Tab)
            verify(interval.activeFocus, "Interval is a Tab stop")
            verify(outlined(interval), "outlined")
            const everyMenu = menuOf(interval)
            keyClick(Qt.Key_Space)
            tryVerify(() => everyMenu.opened, 2000, "Space opens Interval's menu")
            keyClick(Qt.Key_Escape)
            tryVerify(() => !everyMenu.opened, 2000, "Escape closes it")
            tryVerify(() => interval.activeFocus, 2000, "the focus back on Interval")
            keyClick(Qt.Key_Tab)
            const unit = named(form, "Unit of time")
            verify(unit.activeFocus, "the unit next")
            verify(outlined(unit), "outlined")
            keyClick(Qt.Key_Return)
            const unitMenu = menuOf(unit)
            tryVerify(() => unitMenu.opened, 2000, "Enter opens the unit's menu")
            keyClick(Qt.Key_Escape)
            tryVerify(() => !unitMenu.opened, 2000, "Escape closes it")
            tryVerify(() => unit.activeFocus, 2000, "the focus back on the unit")
            keyClick(Qt.Key_Tab)
            const monday = named(form, "Monday")
            verify(monday.activeFocus, "Monday next")
            verify(outlined(monday), "outlined")
            compare(form.recurrence.days.indexOf(1), -1, "Monday off")
            keyClick(Qt.Key_Space)
            verify(form.recurrence.days.indexOf(1) >= 0, "Space puts Monday on")
            keyClick(Qt.Key_Return)
            compare(form.recurrence.days.indexOf(1), -1, "Enter takes it off again")
            verify(named(form, "Monday").activeFocus, "the focus still on Monday")
            // One stop, as Teams' (read 2026-12-27): Right and Left go from
            // day to day and switch none, Tab leaves the row, and Shift+Tab
            // comes back to the day it left.
            const days = form.recurrence.days.join()
            for (const d of ["Tuesday", "Wednesday", "Thursday", "Friday"]) {
                keyClick(Qt.Key_Right)
                verify(named(form, d).activeFocus, d + " by Right")
                verify(outlined(named(form, d)), d + " outlined")
            }
            keyClick(Qt.Key_Left)
            verify(named(form, "Thursday").activeFocus, "Thursday by Left")
            compare(form.recurrence.days.join(), days, "the arrows switch no day")
            keyClick(Qt.Key_Tab)
            verify(named(form, "Occurs every Friday until Jun 18, 2027").activeFocus, "then Until")
            keyClick(Qt.Key_Tab, Qt.ShiftModifier)
            verify(named(form, "Thursday").activeFocus, "Shift+Tab: back on Thursday")
            keyClick(Qt.Key_Tab, Qt.ShiftModifier)
            verify(unit.activeFocus, "Shift+Tab again leaves the row for the unit")
            keyClick(Qt.Key_Tab)
            verify(named(form, "Thursday").activeFocus, "Tab: on Thursday, the day left")
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_Tab)
            const remove = named(form, "Remove end date")
            verify(remove.activeFocus, "then Remove end date")
            verify(outlined(remove), "outlined")
            keyClick(Qt.Key_Enter)
            compare(form.recurrence.end, null, "Enter removes the end")
            // The focus on what takes its place, and on from there.
            let choose = null
            tryVerify(() => (choose = named(form, "Occurs every Friday. Choose an end date.")) !== null, 2000, "Choose an end date")
            verify(choose.activeFocus, "the focus on Choose an end date")
            verify(outlined(choose), "outlined")
            // Enter opens the calendar; a day picked there puts the focus
            // on Until's field, which takes Choose an end date's place.
            keyClick(Qt.Key_Return)
            // (Until's calendar: the row's own picker.)
            const picker = find(choose.parent, it => typeof it.openPicker === "function" && it.bare === true && it.parent === choose.parent)
            const pop = find(picker, it => it.opened !== undefined && it.year !== undefined && it.month !== undefined)
            tryVerify(() => pop.opened, 2000, "Enter opens the calendar")
            // (It opens on the Start's month, December 2026.)
            let cell = null
            tryVerify(() => (cell = named(pop.contentItem, "30, December, 2026")) !== null, 2000, "Dec 30 in the calendar")
            mouseClick(cell)
            tryVerify(() => !pop.opened, 2000, "the calendar closes")
            compare(day(form.recurrence.end), "2026-12-30")
            let until = null
            tryVerify(() => (until = named(form, "Occurs every Friday until Dec 30, 2026")) !== null, 2000, "the Until field")
            verify(until.activeFocus, "the focus on Until's field")
            verify(outlined(until), "outlined")
        }

        // By mouse neither takes the focus: no outline after a click.
        function test_a_click_moves_no_focus() {
            const form = view.needForm()
            weekly(form)
            click(named(form, "Remove end date"))
            let choose = null
            tryVerify(() => (choose = named(form, "Occurs every Friday. Choose an end date.")) !== null, 2000, "Choose an end date")
            verify(!choose.activeFocus, "no focus by a click")
        }
    }
}
