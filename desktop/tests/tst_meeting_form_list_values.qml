// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost
import "bare_picker.mjs" as BarePicker

// The event form's lists give a screen reader their chosen value apart
// from their name (TASK-1161), as Teams 26334's Outlook form does
// (combobox "Interval" with "1", "Unit of time" with "week"): every
// Accessible.ComboBox in the form, the new meeting's and Outlook's with its
// time panel, with the options pane open and closed, has its value as its
// description (the calendar picker keeps it in its name), and the value
// follows a change made with the keyboard. Offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 1584
    height: 900

    Ost.Theme { id: theme }

    Backend { id: backend; mockReturns: ({ safeRichHtml: h => h, regionalFormatsJson: "{}" }) }
    ChatBackend { id: chatBackend }
    SettingsBackend { id: settingsBackend }
    FilesBackend { id: filesBackend }
    AppHostBackend { id: appHostBackend }

    Ost.CalendarView {
        id: view
        anchors.fill: parent
    }

    TestCase {
        name: "MeetingFormListValues"
        when: windowShown

        function find(item, test, seen, out) {
            seen = seen || []
            if (!item || seen.indexOf(item) >= 0) return out
            seen.push(item)
            if (test(item)) out.push(item)
            const kids = item.data || item.children || []
            for (let i = 0; i < kids.length; i++) find(kids[i], test, seen, out)
            if (item.contentItem) find(item.contentItem, test, seen, out)
            return out
        }
        function isItem(it) { return it.width !== undefined && it.visible !== undefined }
        function shown(it) {
            for (let p = it; p; p = p.parent) if (!p.visible) return false
            return it.width > 0
        }
        // (Not a date picker without a field: its box is the control.)
        function lists(form) {
            const all = find(form, it => isItem(it) && shown(it) && it.Accessible.role === Accessible.ComboBox, [], [])
            for (const it of all.filter(BarePicker.isBare)) compare(BarePicker.faults(it, x => x.Accessible), [])
            return all.filter(it => !BarePicker.isBare(it))
        }
        // A list without its value: none as its description, and none in
        // its name either (the calendar picker's "Calendar (mailbox)").
        function valueless(form) {
            return lists(form).filter(it => !it.Accessible.description && it.Accessible.name.indexOf("(") < 0
                                             && it.Accessible.name.indexOf("Date, ") !== 0
                                             // (A place box with nothing typed: Teams' has none either.)
                                             && it.Accessible.name !== "Add a room or location")
                              .map(it => it.Accessible.name)
        }
        function named(form, name) {
            const l = lists(form).filter(it => it.Accessible.name === name)
            return l.length ? l[0] : null
        }

        function cleanup() {
            const form = view.needForm()
            // (A failed test's dialog, modal, would block the next one.)
            find(form, it => it.opened === true && typeof it.close === "function" && it.modal === true, [], []).forEach(p => p.close())
            form.timeOpen = false
            form.paneOpen = true
            view.closeForm()
        }

        function series(form) {
            view.formOpen = true
            form.openEvent({ id: "AAMkOneOff=", subject: "Plan", event_type: "singleInstance", is_organizer: true,
                             start_utc: "2026-12-25T12:00:00Z", end_utc: "2026-12-25T12:30:00Z" }, true)
            verify(form.outlookEdit, "Outlook's form")
            const radio = find(form, it => it.label === "Series" && it.radio === true && shown(it), [], [])[0]
            verify(radio, "Series")
            for (let p = radio.parent; p; p = p.parent)
                if (p.spacing !== undefined) { waitForItemPolished(p); break }
            mouseClick(radio)
            tryVerify(() => !!form.recurrence, 2000, "a series")
        }

        function test_every_list_says_its_value_data() {
            return [{ tag: "options pane open", pane: true }, { tag: "options pane closed", pane: false }]
        }
        function test_every_list_says_its_value(d) {
            // The new meeting's form.
            view.newAgentMeeting(null, "Plan", "2027-01-11T09:00:00", 30, "")
            let form = view.form
            form.paneOpen = d.pane
            waitForRendering(form)
            verify(lists(form).length >= 3, "its lists: " + lists(form).map(it => it.Accessible.name))
            compare(valueless(form), [], "the new meeting's lists")
            view.formOpen = false
            // Outlook's form, a series, its time panel open.
            form = view.needForm()
            series(form)
            form.paneOpen = d.pane
            form.timeOpen = true
            waitForRendering(form)
            tryVerify(() => named(form, "Interval") !== null, 2000, "the time panel's Interval")
            compare(valueless(form), [], "Outlook's form's lists")
            compare(named(form, "Interval").Accessible.description, String(form.recurrence.interval))
            compare(named(form, "Unit of time").Accessible.description, form.recurrence.unit)
        }

        // The form's dialogs: Set recurrence's unit, and RSVP with note's
        // response (none chosen: no value, its hint isn't one).
        function test_the_dialogs_lists_say_their_value() {
            let form = view.needForm()
            series(form)
            const rec = find(form, it => typeof it.openWith === "function" && typeof it.kept === "function", [], [])[0]
            verify(rec, "Set recurrence")
            rec.openWith("month", 1, [], form.startAt, null, null)
            tryVerify(() => rec.opened, 2000, "it opens")
            let unit = null
            tryVerify(() => (unit = named(rec.contentItem, "Repeat unit")) !== null, 2000, "Repeat unit")
            compare(unit.Accessible.description, "Month")
            rec.unit = "year"
            compare(unit.Accessible.description, "Year")
            rec.close()
            view.formOpen = false
            form = view.needForm()
            view.formOpen = true
            form.openEvent({ id: "AAMkInvite=", subject: "Plan", event_type: "singleInstance", is_organizer: false,
                             start_utc: "2026-12-25T12:00:00Z", end_utc: "2026-12-25T12:30:00Z" }, false)
            // (The dialog, not the RSVP button's own popup: the modal one.)
            const rsvp = find(form, it => typeof it.openFor === "function" && it.response !== undefined && it.modal === true, [], [])[0]
            verify(rsvp, "RSVP with note")
            rsvp.openFor()
            tryVerify(() => rsvp.opened, 2000, "it opens")
            let resp = null
            tryVerify(() => (resp = named(rsvp.contentItem, "Response")) !== null, 2000, "Response")
            compare(resp.Accessible.description, "", "none chosen")
            rsvp.response = "Tentative"
            compare(resp.Accessible.description, "Tentative")
            rsvp.close()
        }

        // The value follows a change made with the keyboard: Interval 1 to
        // 2, the unit week to month.
        function test_the_value_follows_the_keyboard() {
            const form = view.needForm()
            series(form)
            form.timeOpen = true
            waitForRendering(form)
            let every = null
            tryVerify(() => (every = named(form, "Interval")) !== null, 2000, "Interval")
            compare(every.Accessible.description, "1")
            every.forceActiveFocus()
            keyClick(Qt.Key_Space)
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Return)
            tryCompare(form.recurrence, "interval", 2)
            tryCompare(every.Accessible, "description", "2")
            const unit = named(form, "Unit of time")
            compare(unit.Accessible.description, "week")
            unit.forceActiveFocus()
            verify(unit.activeFocus, "the unit has the focus")
            keyClick(Qt.Key_Space)
            const menu = find(unit, it => it.picked !== undefined && it.opened !== undefined && it.items !== undefined, [], [])[0]
            tryVerify(() => menu.opened, 2000, "its list opens")
            // (It opens on its first row, day: down twice to month.)
            compare(menu.current, 0)
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Return)
            tryCompare(form.recurrence, "unit", "month")
            tryCompare(unit.Accessible, "description", form.recurrence.unit)
        }
    }
}
