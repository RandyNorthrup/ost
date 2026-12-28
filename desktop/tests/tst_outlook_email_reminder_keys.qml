// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtQuick.Controls.Basic
import com.ost.desktop
import "../qml" as Ost

// The event form's Email reminder dialog by keyboard (OutlookEmailReminder.qml,
// TASK-0857): the reminders are one Tab stop, Edit and Remove along each; the
// lists open on what is chosen, their arrows only move, Enter or Space picks
// and Esc is back on the field; edited, saved, discarded or removed, the
// keyboard is where the reminder was, never on another one's Remove, which is
// saved at once. Real key events, offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 800
    height: 700

    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }) }) }
    Component.onCompleted: { Backends.core = backend; made.active = true }

    Rectangle { id: before; objectName: "before"; width: 20; height: 20; activeFocusOnTab: true }
    Loader {
        id: made
        active: false
        sourceComponent: Item {
            property alias dialog: dialog
            Ost.OutlookEmailReminder {
                id: dialog
                meeting: true
                eventStart: t.start
                onSaved: list => t.saves.push(list.map(r => r.offset + " " + r.message))
            }
        }
    }

    KeyTestCase {
        id: t
        name: "OutlookEmailReminderKeys"
        scene: top
        readonly property var v: made.item ? made.item.dialog : null
        property var saves: []
        /// Tuesday or so, 10 March of next year, 10 AM: no day gone by near it.
        readonly property date start: new Date(new Date().getFullYear() + 1, 2, 10, 10, 0)

        function init() {
            guard()
            // (Closed first: one left open keeps the keyboard till it's gone.)
            if (v) v.close()
            made.active = false
            made.active = true
            before.forceActiveFocus()
            saves = []
        }
        function openWith(offsets) {
            v.openFor(offsets.map((o, i) => ({ id: "", offset: o, message: "m" + o, sendOption: "User" })))
            tryVerify(() => v.opened)
            waitForRendering(v.contentItem)
        }
        /// On `name` of the reminder of `offset` minutes.
        function onRow(name, offset, why) {
            on(name, why)
            let p = focused().parent
            while (p && !(p.modelData && p.modelData.offset !== undefined)) p = p.parent
            compare(p ? p.modelData.offset : -1, offset, why)
            compare(focused().Accessible.description, "Remind me: " + v.offsetLabel(offset), "which one, for a screen reader")
        }
        readonly property string edit: "Edit email reminder"
        readonly property string remove: "Remove email reminder"
        function isDate(y, m, d) { compare([v.customAt.getFullYear(), v.customAt.getMonth(), v.customAt.getDate()], [y, m, d]) }
        function day(m, d) { return d + ", " + theme.fmtDate(new Date(start.getFullYear(), m, d), "MMMM, yyyy") }

        function test_tab_order_and_esc() {
            openWith([5, 60])
            verify(focused().Accessible.role !== Accessible.Button, "Enter would press nothing")
            tabs(["Close", edit, "Add email reminder", "Close"])
            keyClick(Qt.Key_Backtab)
            on("Add email reminder")
            keyClick(Qt.Key_Escape)
            verify(!v.visible)
            onStop("before")
            openWith([])
            tabs(["Close", "Add email reminder"])
            keyClick(Qt.Key_Tab)
            on("Close", "no reminders, no stop")
            keyClick(Qt.Key_Return)
            verify(!v.visible)
            compare(saves, [])
        }

        function test_along_the_reminders() {
            openWith([5, 60, 120])
            tabs(["Close", edit])
            onRow(edit, 5)
            keyClick(Qt.Key_Down)
            onRow(edit, 60)
            keyClick(Qt.Key_Right)
            onRow(remove, 60)
            keyClick(Qt.Key_Down)
            onRow(remove, 120)
            keyClick(Qt.Key_Home)
            onRow(remove, 5)
            keyClick(Qt.Key_Return)
            compare(saves, [["60 m60", "120 m120"]])
            onRow(edit, 60, "removed: the next one's Edit")
            keyClick(Qt.Key_End)
            keyClick(Qt.Key_Right)
            keyClick(Qt.Key_Space)
            compare(saves.length, 2)
            onRow(edit, 60, "the last removed: the one before")
            keyClick(Qt.Key_Right)
            keyClick(Qt.Key_Return)
            compare(saves[2], [])
            on("Add email reminder", "none left")
        }

        function test_adding() {
            openWith([])
            tabs(["Close", "Add email reminder"])
            keyClick(Qt.Key_Return)
            on("Remind me: 15 minutes before")
            keyClick(Qt.Key_Tab)
            onStop("Enter a reminder message here (optional)")
            keyClick("h"); keyClick("i")
            tabs(["Send to attendees"])
            keyClick(Qt.Key_Space)
            compare(v.toAll, true)
            keyClick(Qt.Key_Return)
            compare(v.toAll, false)
            tabs(["Save", "Discard", "Close"])
            keyClick(Qt.Key_Backtab); keyClick(Qt.Key_Backtab)
            on("Save")
            keyClick(Qt.Key_Return)
            compare(saves, [["15 hi"]], "once, no tab typed")
            on("Add email reminder")
            keyClick(Qt.Key_Space)
            on("Remind me: 15 minutes before")
        }

        function test_shift_tab_out_of_the_message() {
            openWith([])
            tabs(["Close", "Add email reminder"])
            keyClick(Qt.Key_Return)
            keyClick(Qt.Key_Tab)
            onStop("Enter a reminder message here (optional)")
            keyClick("h")
            // (Shift+Tab comes as either, by the keyboard's layout.)
            for (const back of [[Qt.Key_Backtab, Qt.ShiftModifier], [Qt.Key_Backtab, Qt.NoModifier], [Qt.Key_Tab, Qt.ShiftModifier]]) {
                keyClick(back[0], back[1])
                on("Remind me: 15 minutes before")
                keyClick(Qt.Key_Tab)
                onStop("Enter a reminder message here (optional)")
                compare(focused().text, "h", "no tab typed")
            }
        }

        function test_editing() {
            openWith([5, 60, 120])
            tabs(["Close", edit])
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Return)
            on("Remind me: 1 hour before")
            keyClick(Qt.Key_Backtab)
            onRow(edit, 120, "the others are there still")
            keyClick(Qt.Key_Up)
            onRow(edit, 5, "past the one being edited")
            keyClick(Qt.Key_End)
            onRow(edit, 120)
            tabs(["Remind me: 1 hour before"])
            keyClick(Qt.Key_Tab)
            tabs(["Send to attendees", "Save", "Discard"])
            keyClick(Qt.Key_Space)
            compare(saves, [])
            onRow(edit, 60, "discarded")
            keyClick(Qt.Key_Space)
            on("Remind me: 1 hour before")
            keyClick(Qt.Key_Tab)
            tabs(["Send to attendees", "Save"])
            keyClick(Qt.Key_Space)
            compare(saves.length, 1)
            onRow(edit, 60, "saved")
        }

        function test_removing_one_above_the_one_edited_saves_the_one_edited() {
            openWith([5, 60, 120])
            v.edit(1)
            v.removeRow(0)
            compare(saves[saves.length - 1], ["60 m60", "120 m120"], "5 removed")
            v.saveRow()
            compare(saves[saves.length - 1], ["60 m60", "120 m120"], "the one edited is saved over itself, 120 kept")
        }

        // Removed by keyboard while another is edited: never on the edited
        // one's hidden row, never on another Remove.
        function test_removing_while_another_is_edited() {
            openWith([5, 60, 120])
            v.edit(1)
            tabs(["Close", edit])
            keyClick(Qt.Key_Right)
            onRow(remove, 5)
            keyClick(Qt.Key_Return)
            onRow(edit, 120, "the one that shows")
            keyClick(Qt.Key_Right)
            keyClick(Qt.Key_Return)
            on("Remind me: 1 hour before", "only the edited one left: its first field")
            v.saveRow()
            compare(saves[saves.length - 1], ["60 m60"])
        }

        // A screen reader's press is no mouse: the list has the keyboard.
        function test_a_screen_readers_press_opens_the_list() {
            openWith([])
            v.add()
            const box = named(v.contentItem, "Remind me: 15 minutes before")[0]
            box.Accessible.pressAction()
            tryVerify(() => focusName() === "15 minutes before", 1000, "on the one chosen")
            keyClick(Qt.Key_Escape)
        }

        function test_the_list_of_times_before() {
            openWith([])
            tabs(["Close", "Add email reminder"])
            keyClick(Qt.Key_Return)
            keyClick(Qt.Key_Return)
            on("15 minutes before", "on the one chosen")
            keyClick(Qt.Key_Down)
            on("30 minutes before")
            compare(v.offset, 15, "the arrows only move")
            keyClick(Qt.Key_Escape)
            on("Remind me: 15 minutes before", "Esc closes the list alone")
            compare(v.offset, 15)
            keyClick(Qt.Key_Down, Qt.AltModifier)
            on("15 minutes before")
            keyClick(Qt.Key_Up)
            keyClick(Qt.Key_Space)
            compare(v.offset, 5)
            on("Remind me: 5 minutes before")
            keyClick(Qt.Key_Space)
            keyClick(Qt.Key_End)
            on("Custom", "past the divider")
            keyClick(Qt.Key_Up)
            on("1 week before")
            keyClick(Qt.Key_Tab)
            on("Remind me: 5 minutes before", "Tab closes it")
        }

        function custom() {
            openWith([])
            tabs(["Close", "Add email reminder"])
            keyClick(Qt.Key_Return)
            keyClick(Qt.Key_Return)
            keyClick(Qt.Key_End)
            keyClick(Qt.Key_Return)
            on("Remind me: Custom")
            compare(v.custom, true)
            tabs(["Select a date"])
        }

        function test_custom_date() {
            custom()
            keyClick(Qt.Key_Return)
            on(day(2, 10), "on the day chosen")
            keyClick(Qt.Key_Left)
            on(day(2, 9))
            keyClick(Qt.Key_Up)
            on(day(2, 2))
            keyClick(Qt.Key_Up)
            on(day(1, new Date(start.getFullYear(), 2, 0).getDate() - 5), "into the month before")
            keyClick(Qt.Key_PageDown)
            keyClick(Qt.Key_PageDown)
            tabs(["Go to today", "Go to previous month"])
            keyClick(Qt.Key_Return)
            on("Go to previous month")
            tabs(["Go to next month"])
            keyClick(Qt.Key_Space); keyClick(Qt.Key_Space)
            isDate(start.getFullYear(), 2, 10)
            const d = new Date(start.getFullYear(), 1, new Date(start.getFullYear(), 2, 0).getDate() - 5).getDate()
            tabs([day(4, d)])
            keyClick(Qt.Key_Return)
            isDate(start.getFullYear(), 4, d)
            compare(focused().Accessible.description, theme.fmtDate(v.customAt, "M/d/yyyy"), "told to a screen reader")
            compare(v.customAt.getHours(), 10, "its time stays")
            on("Select a date")
            keyClick(Qt.Key_Space)
            on(day(4, d))
            keyClick(Qt.Key_Escape)
            on("Select a date", "Esc closes the month alone")
        }

        function test_no_day_gone_by() {
            custom()
            keyClick(Qt.Key_Return)
            tabs(["Go to today"])
            keyClick(Qt.Key_Return)
            on("Go to today", "off now, it keeps the keyboard")
            const now = new Date(), name = d => theme.fmtDate(d, "d, MMMM, yyyy")
            // (Not a stop once left; this month is the first there is.)
            tabs(["Go to next month", name(now)])
            keyClick(Qt.Key_Left)
            on(name(now), "no further back")
            keyClick(Qt.Key_Right)
            on(name(new Date(now.getFullYear(), now.getMonth(), now.getDate() + 1)))
        }

        function test_months() {
            custom()
            keyClick(Qt.Key_Return)
            tabs(["Go to today"])
            keyClick(Qt.Key_Return)
            tabs(["Go to next month"])
            keyClick(Qt.Key_Return)
            const now = new Date(), name = d => theme.fmtDate(d, "d, MMMM, yyyy")
            const next = n => new Date(now.getFullYear(), now.getMonth() + 1, n)
            keyClick(Qt.Key_Tab)
            // (To the next month's first day, however late it is in this one.)
            for (let i = 0; i < 31 && focusName() !== name(next(1)); i++) keyClick(Qt.Key_Left)
            on(name(next(1)))
            keyClick(Qt.Key_Backtab)
            on("Go to next month")
            keyClick(Qt.Key_Backtab)
            on("Go to previous month")
            keyClick(Qt.Key_Return)
            on("Go to previous month", "off now, it keeps the keyboard")
            keyClick(Qt.Key_Return)
            tabs(["Go to next month", name(now)])
            const was = focused()
            mouseClick(named(was.Overlay.overlay, "Go to next month")[0])
            tryVerify(() => focused() && focused() !== was && focused().day.getMonth() === next(1).getMonth(), 1000, "changed by the mouse: a day of the month shown")
        }

        function test_custom_time() {
            custom()
            keyClick(Qt.Key_Tab)
            onStop("Select a time")
            focused().Accessible.pressAction()
            on("10:00 AM", "a screen reader's press opens the list too")
            keyClick(Qt.Key_Escape)
            onStop("Select a time")
            keyClick(Qt.Key_Down)
            on("10:00 AM", "on the time chosen")
            keyClick(Qt.Key_Down)
            on("10:30 AM")
            keyClick(Qt.Key_End)
            on("11:30 PM")
            const list = focused().parent.parent, y = focused().mapToItem(list, 0, 0).y
            verify(y >= 0 && y + focused().height <= list.height, "in sight")
            keyClick(Qt.Key_Escape)
            onStop("Select a time")
            compare(v.customAt.getHours(), 10)
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Up)
            keyClick(Qt.Key_Return)
            compare([v.customAt.getHours(), v.customAt.getMinutes()], [9, 30])
            onStop("Select a time")
            compare(focused().text, "9:30 AM")
            keyClick(Qt.Key_Tab)
            onStop("Enter a reminder message here (optional)", "its chevron is no stop")
        }

        function test_the_mouse_takes_no_focus() {
            openWith([5])
            const was = focused(), inside = v.contentItem
            mouseClick(named(inside, edit)[0])
            compare(v.editing, 0)
            waitForRendering(inside)
            mouseClick(named(inside, "Remind me: 5 minutes before")[0])
            const option = () => named(inside.Overlay.overlay, "30 minutes before")
            tryVerify(() => option().length === 1, 1000, "the list is open")
            compare(focused(), was)
            mouseClick(option()[0])
            compare(v.offset, 30)
            tryVerify(() => option().length === 0)
            compare(focused(), was)
            mouseClick(named(inside, "Discard")[0])
            compare(v.editing, -2)
            waitForRendering(inside)
            mouseClick(named(inside, remove)[0])
            compare(saves, [[]])
            compare(focused(), was)
        }
    }
}
