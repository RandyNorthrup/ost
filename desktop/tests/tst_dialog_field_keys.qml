// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import "../qml" as Ost

// The RSVP note dialog and Set recurrence by keyboard as by mouse
// (TASK-0857.01 #2): the note box, Response, Repeat every, Repeat unit, the
// weekday dots (one, arrows inside it) and End date are Tab stops; Enter, Return, Space or Alt+Down
// open Response's and Repeat unit's lists and the End date picker with the
// keyboard in them; Space switches a day; Esc in a list or the picker
// closes only that, the focus back where it was. Offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 1200
    height: 900

    Ost.Theme { id: theme }

    Ost.MeetingForm {
        id: form
        anchors.fill: parent
        teamsPage: true
    }

    SignalSpy {
        id: answers
        target: form
        signalName: "respond"
    }

    TestCase {
        name: "DialogFieldKeys"
        when: windowShown

        function invite() {
            const at = new Date(Date.now() + 2 * 86400000)
            at.setHours(10, 0, 0, 0)
            return {
                id: "dialog-keys", subject: "OST-TEST dialog keys", event_type: "singleInstance",
                start_utc: at.toISOString(), end_utc: new Date(at.getTime() + 1800000).toISOString(),
                is_organizer: false, organizer: "Test 4", organizer_address: "t4@example.com",
                response: "notResponded", response_requested: true, is_cancelled: false, attendees: []
            }
        }

        function find(item, test) {
            if (!item || item.visible === false)
                return null
            if (test(item))
                return item
            for (let i = 0; i < item.children.length; i++) {
                const found = find(item.children[i], test)
                if (found)
                    return found
            }
            return null
        }

        // (A shown item by its accessible name, or one whose name starts so;
        // in `scope`, a dialog's content: the form behind has an End date
        // too.)
        function named(name, prefix, scope) {
            return find(scope || root.Window.contentItem, it => it.width > 0 && it.Accessible
                        && (prefix ? String(it.Accessible.name).indexOf(name) === 0 : String(it.Accessible.name) === name))
        }

        function focused() {
            return root.Window.activeFocusItem
        }

        // (The focused item's name: its own, or the nearest named parent's.)
        function label(it) {
            for (let p = it; p; p = p.parent)
                if (p.Accessible && String(p.Accessible.name))
                    return String(p.Accessible.name)
            return "(none)"
        }

        function within(it, o) {
            for (let p = it; p; p = p.parent)
                if (p === o)
                    return true
            return false
        }

        // (Set recurrence: the form's popup with openWith and draft.)
        function recDialog() {
            const look = item => {
                const all = item.data || []
                for (let i = 0; i < all.length; i++) {
                    if (all[i].openWith !== undefined && all[i].draft !== undefined)
                        return all[i]
                    const f = all[i].data !== undefined ? look(all[i]) : null
                    if (f)
                        return f
                }
                return null
            }
            return look(form)
        }

        function openRecurrence() {
            form.openNew(new Date(2026, 11, 31, 10, 0), [], null)
            wait(100)
            form.pickRepeatForTest(6)
            const d = recDialog()
            verify(d, "Set recurrence is there")
            tryVerify(() => d.opened, 2000, "Custom opens Set recurrence")
            if (d.unit !== "week")
                d.unit = "week"
            return d
        }

        // (Tab from `from` until the focus comes back to it, at most n times.)
        function tabRound(from, n) {
            from.forceActiveFocus(Qt.TabFocusReason)
            const order = []
            for (let i = 0; i < n; i++) {
                keyClick(Qt.Key_Tab)
                if (focused() === from)
                    break
                order.push(label(focused()))
            }
            return order
        }

        function inOrder(order, names, what) {
            let at = -1
            for (let i = 0; i < names.length; i++) {
                const k = order.indexOf(names[i], at + 1)
                verify(k > at, what + ": " + names[i] + " after " + (at >= 0 ? order[at] : "the start") + " in " + JSON.stringify(order))
                at = k
            }
        }

        function init() {
            answers.clear()
        }

        function cleanup() {
            const d = recDialog()
            if (d && d.opened)
                d.close()
            form.closeRsvpNoteForTest()
            wait(50)
        }

        function test_recurrence_tab_reaches_every_field() {
            const d = openRecurrence()
            const first = named("Repeat every", false, recDialog().contentItem)
            const order = tabRound(first, 20)
            compare(focused(), first, "Tab comes round to Repeat every: " + JSON.stringify(order))
            inOrder(order, ["Repeat unit", "Sunday"], "Tab order")
            compare(order.filter(n => /^(Sun|Mon|Tues|Wednes|Thurs|Fri|Satur)day$/.test(n)), ["Sunday"], "the weekdays are one stop")
            verify(order.some(n => n.indexOf("End date") === 0), "End date is a stop: " + JSON.stringify(order))
            inOrder(order, ["Remove", "Cancel", "Save"], "then Remove, Cancel and Save")
            verify(d.opened, "Tab stays in the dialog")
        }

        function test_repeat_unit_by_keyboard() {
            const d = openRecurrence()
            const unit = named("Repeat unit", false, recDialog().contentItem)
            unit.forceActiveFocus(Qt.TabFocusReason)
            keyClick(Qt.Key_Return)
            tryVerify(() => !within(focused(), unit) || label(focused()) !== "Repeat unit", 2000, "Enter opens the list with the keyboard in it")
            compare(label(focused()), "Week", "the list starts on the unit chosen, as Fluent's dropdown")
            for (let i = 0; i < 4 && label(focused()) !== "Month"; i++)
                keyClick(Qt.Key_Down)
            compare(label(focused()), "Month", "Down walks the list")
            keyClick(Qt.Key_Return)
            tryCompare(d, "unit", "month", 2000, "Enter takes Month")
            tryVerify(() => focused() === unit, 2000, "the focus is back on Repeat unit")
            verify(d.opened, "Set recurrence stays open")
            keyClick(Qt.Key_Down, Qt.AltModifier)
            tryVerify(() => focused() !== unit, 2000, "Alt+Down opens it")
            compare(label(focused()), "Month", "now on Month, the unit chosen")
            keyClick(Qt.Key_Escape)
            tryVerify(() => focused() === unit, 2000, "Esc closes the list only, the focus back on Repeat unit")
            verify(d.opened, "Esc in the list leaves the dialog open")
            compare(d.unit, "month", "nothing picked")
        }

        function test_weekday_dots_by_keyboard() {
            const d = openRecurrence()
            d.days = [4]
            const mon = named("Monday", false, recDialog().contentItem)
            mon.forceActiveFocus(Qt.TabFocusReason)
            verify(!mon.Accessible.checked, "Monday off to start with")
            keyClick(Qt.Key_Space)
            compare(d.days, [1, 4], "Space turns Monday on")
            verify(mon.Accessible.checked, "and says so")
            keyClick(Qt.Key_Return)
            compare(d.days, [4], "Enter turns it off again")
            const thu = named("Thursday", false, recDialog().contentItem)
            for (let i = 0; i < 3; i++)
                keyClick(Qt.Key_Right)
            compare(focused(), thu, "Right goes from day to day")
            compare(d.days, [4], "and switches none")
            keyClick(Qt.Key_Space)
            compare(d.days, [4], "the last day on stays on, as by mouse")
            verify(d.opened, "Space and Enter don't close the dialog")
        }

        function test_end_date_by_keyboard() {
            const d = openRecurrence()
            const box = named("End date", true, recDialog().contentItem)
            verify(box, "End date is shown")
            const from = d.end || d.start
            box.forceActiveFocus(Qt.TabFocusReason)
            compare(focused(), box, "End date takes the focus")
            keyClick(Qt.Key_Return)
            tryVerify(() => focused() !== box, 2000, "Enter opens the picker with the keyboard in it")
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Return)
            const want = new Date(from.getFullYear(), from.getMonth(), from.getDate() + 7)
            tryVerify(() => d.end && d.end.getTime() === want.getTime(), 2000, "Down then Enter picks a week later: " + d.end + " for " + want)
            tryVerify(() => focused() === box, 2000, "the focus is back on End date")
            keyClick(Qt.Key_Space)
            tryVerify(() => focused() !== box, 2000, "Space opens it too")
            keyClick(Qt.Key_Escape)
            tryVerify(() => focused() === box, 2000, "Esc closes the picker only")
            verify(d.opened, "Set recurrence stays open")
            compare(d.end.getTime(), want.getTime(), "nothing picked")
        }

        function test_rsvp_note_by_keyboard() {
            form.openEvent(invite(), false)
            wait(200)
            form.openRsvpNoteForTest()
            tryVerify(() => form.rsvpNoteOpen, 2000, "RSVP with note opens")
            const note = named("Add a note")
            verify(note, "the note box is shown")
            note.forceActiveFocus(Qt.TabFocusReason)
            keyClick(Qt.Key_N)
            keyClick(Qt.Key_Tab)
            compare(note.text, "n", "Tab types no tab in the note")
            compare(label(focused()), "Response", "Tab goes on to Response")
            keyClick(Qt.Key_Backtab)
            compare(focused(), note, "Shift+Tab goes back to the note")
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_Return)
            tryVerify(() => label(focused()) !== "Response", 2000, "Enter opens Response's list with the keyboard in it")
            compare(label(focused()), "Accept", "nothing chosen yet: the first row")
            for (let i = 0; i < 4 && label(focused()) !== "Tentative"; i++)
                keyClick(Qt.Key_Down)
            compare(label(focused()), "Tentative", "Down walks the list")
            keyClick(Qt.Key_Return)
            tryVerify(() => label(focused()) === "Response", 2000, "Enter takes it, the focus back on Response")
            verify(form.rsvpNoteOpen, "the dialog stays open")
            keyClick(Qt.Key_Down, Qt.AltModifier)
            tryVerify(() => label(focused()) !== "Response", 2000, "Alt+Down opens it")
            compare(label(focused()), "Tentative", "it starts on the answer chosen")
            keyClick(Qt.Key_Escape)
            tryVerify(() => label(focused()) === "Response", 2000, "Esc closes the list only")
            verify(form.rsvpNoteOpen, "Esc in the list leaves the dialog open")
            compare(answers.count, 0, "nothing sent yet")
            keyClick(Qt.Key_Tab)
            compare(label(focused()), "Confirm", "Tab goes on to Confirm")
            keyClick(Qt.Key_Return)
            compare(answers.count, 1, "Enter on Confirm answers")
            compare(Array.prototype.slice.call(answers.signalArguments[0], 0, 4), ["Tentative", true, "n", false], "Tentative, with the note")
            tryVerify(() => !form.rsvpNoteOpen, 2000, "and closes the dialog")
        }
    }
}
