// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import "../qml" as Ost
import "bare_picker.mjs" as BarePicker
import "meeting_form_dialogs.mjs" as Table

// Every dialog of the meeting form by keyboard (TASK-0857.03), from one
// table (meeting_form_dialogs.mjs, which meeting_form_dialogs.test.mjs
// counts against MeetingForm.qml's popups): each dialog opens; Tab and
// Shift+Tab go round every visible, enabled button and stay inside it;
// Enter and Space press each button once; a danger button ("Cancel
// meeting", "Discard") doesn't get the first focus. It finds the controls
// by their role: one for the mouse only without a role isn't seen here, but
// by tools/lint/qml_keyboard.py. Offscreen (tools/ci/qml-tests.sh).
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

    // (The button pressed: its clicked() signal, counted.)
    SignalSpy { id: pressed; signalName: "clicked" }

    TestCase {
        name: "MeetingFormDialogs"
        when: windowShown

        function at(daysOn, hour) {
            const d = new Date(Date.now() + daysOn * 86400000)
            d.setHours(hour, 0, 0, 0)
            return d
        }

        // An invitation (responses requested) or your own meeting.
        function event(own) {
            const s = at(2, 10)
            return {
                id: own ? "dialogs-own" : "dialogs-invite", subject: "OST-TEST dialogs", event_type: "singleInstance",
                start_utc: s.toISOString(), end_utc: new Date(s.getTime() + 1800000).toISOString(),
                is_organizer: own, organizer: "Test 4", organizer_address: "t4@example.com",
                response: own ? "organizer" : "notResponded", response_requested: true, is_cancelled: false, attendees: []
            }
        }

        // How each dialog of the table opens, as a person gets it.
        readonly property var openers: ({
            recDialog: () => { form.openNew(at(3, 10), [], null); wait(100); form.pickRepeatForTest(6) },
            cancelDialog: () => {
                form.openEvent(event(true), true)
                form.channel = { teamId: "t", teamName: "OST-TEST team", channelId: "c", channelName: "General" }
                wait(100)
                form.openCancelForTest("")
            },
            forwardDialog: () => { form.openEvent(event(false), false); wait(100); form.openForwardForTest() },
            outlookCancel: () => { form.openEvent(event(true), true); wait(100); form.openCancelForTest("") },
            audienceDialog: () => { form.openEvent(event(true), true); wait(100); form.dialogForTest("audienceDialog").open() },
            editSeriesDialog: () => { form.openEvent(event(true), true); wait(100); form.dialogForTest("editSeriesDialog").open() },
            rsvpDialog: () => { form.openEvent(event(false), false); wait(100); form.openRsvpNoteForTest() },
            rsvpPop: () => { form.openEvent(event(false), false); wait(100); form.rsvpForTest(true) },
            discardDialog: () => { form.openNew(at(3, 10), [], null); wait(100); form.dialogForTest("discardDialog").open() },
            meetingTabDialog: () => form.dialogForTest("meetingTabDialog").start("rename", tab, "dialogs-home", ["Wiki"]),
            // (start() loads the app's About from the backend, which isn't
            // here offscreen: its tab, then open.)
            meetingTabAbout: () => { const a = form.dialogForTest("meetingTabAbout"); a.tab = tab; a.open() },
            newCategoryDialog: () => form.dialogForTest("newCategoryDialog").openNew(),
            emailReminderDialog: () => form.dialogForTest("emailReminderDialog").openFor([{ id: "r", offset: 15, message: "", sendOption: "User" }]),
            uploadTo: () => form.dialogForTest("uploadTo").openFor("/nowhere/OST-TEST.txt")
        })

        // A second row for a dialog that shows more in another state: the
        // repeat dialog monthly, where the day choices (a radio group) show.
        readonly property var tab: ({ id: "dialogs-tab", name: "OST-TEST notes", app_id: "dialogs-app" })

        readonly property var variants: ({
            "emailReminderDialog, a custom time": { id: "emailReminderDialog", open: () => {
                const d = form.dialogForTest("emailReminderDialog")
                d.meeting = true
                d.openFor([])
                d.add()
                d.pickCustom()
            } },
            "uploadTo, change location": { id: "uploadTo", open: () => {
                const d = form.dialogForTest("uploadTo")
                d.openFor("/nowhere/OST-TEST.txt")
                d.changeLocation()
                d.answer("driveFolders", { folderId: "root", folders: [{ id: "a", name: "OST-TEST folder A" }, { id: "b", name: "OST-TEST folder B" }] }, "")
            } },
            "meetingTabDialog, remove": { id: "meetingTabDialog", open: () => form.dialogForTest("meetingTabDialog").start("remove", tab, "dialogs-home", []) },
            // (Your own monthly series: a new meeting offers no day choice,
            // relativeOffered.)
            "recDialog, monthly": { id: "recDialog", group: true, open: () => {
                const s = at(3, 10)
                form.openEvent({
                    id: "dialogs-series", subject: "OST-TEST dialogs", event_type: "seriesMaster", is_organizer: true,
                    start_utc: s.toISOString(), end_utc: new Date(s.getTime() + 1800000).toISOString(),
                    recurrence: { pattern: { type: "absoluteMonthly", interval: 1, dayOfMonth: s.getDate() },
                                  range: { type: "noEnd", startDate: Qt.formatDate(s, "yyyy-MM-dd") } }
                }, true, "series")
                wait(100)
                form.pickRepeatForTest(6)
            } }
        })

        // Your own event on Outlook's page, its options shown.

        function rows() {
            return Table.dialogs.map(id => ({ tag: id, id: id, open: openers[id] }))
                .concat(Object.keys(variants).map(t => ({ tag: t, id: variants[t].id, open: variants[t].open, group: !!variants[t].group })))
        }

        // (Each danger button as "dialog: name".)
        readonly property var danger: Table.danger.map(x => x.dialog + ": " + x.name)
        // (The danger buttons found, test_dialogs on.)
        property var dangerSeen: []

        function focused() {
            return root.Window.activeFocusItem
        }

        function name(it) {
            for (let p = it; p; p = p.parent)
                if (p.Accessible && String(p.Accessible.name))
                    return String(p.Accessible.name)
            return String(it)
        }

        function within(it, o) {
            for (let p = it; p; p = p.parent)
                if (p === o)
                    return true
            return false
        }

        readonly property var stopRoles: [Accessible.Button, Accessible.Link, Accessible.ComboBox, Accessible.CheckBox,
                                          Accessible.RadioButton, Accessible.EditableText]

        // The dialog's visible, enabled controls (a role a person acts
        // on), in tree order; a disabled FormButton isn't one.
        function stops(d) {
            const out = []
            const walk = it => {
                if (!it || it.visible === false || it.enabled === false)
                    return
                // (A date picker without a field is no stop: its box is.)
                if (BarePicker.isBare(it)) {
                    compare(BarePicker.faults(it, x => x.Accessible), [])
                    return
                }
                const role = it.Accessible ? it.Accessible.role : -1
                if (stopRoles.indexOf(role) >= 0 && it.width > 0 && it.height > 0 && it.enabledState !== false && it.disabled !== true)
                    out.push(it)
                for (let i = 0; i < it.children.length; i++)
                    walk(it.children[i])
            }
            walk(d.contentItem)
            return out
        }

        // The ones pressed here: those with clicked().
        function buttons(d) {
            return stops(d).filter(it => typeof it.clicked === "function")
        }

        function elsewhere(id, it) {
            return Table.pressedElsewhere.find(e => e.dialog === id && new RegExp(e.name).test(name(it)))
        }

        function open(id, how) {
            const d = form.dialogForTest(id)
            verify(d, id + ": the form has it")
            const opener = how || openers[id]
            verify(typeof opener === "function", id + ": the table test has an opener for it")
            opener()
            tryVerify(() => d.opened, 2000, id + " opens")
            wait(50)
            return d
        }

        function shut(d) {
            // (And any other the press opened: About's own dialog.)
            for (const other of Table.dialogs.map(id => form.dialogForTest(id)).concat([d]))
                for (let i = 0; i < 3 && other && other.opened; i++) {
                    other.close()
                    wait(50)
                }
            form.channel = null
            form.teamsPage = true
        }

        // (Tab or Shift+Tab from the first button until it comes back.)
        function round(d, first, key) {
            first.forceActiveFocus(key === Qt.Key_Tab ? Qt.TabFocusReason : Qt.BacktabFocusReason)
            const seen = [first]
            for (let i = 0; i < 40; i++) {
                keyClick(key)
                const f = focused()
                verify(within(f, d.contentItem.parent), d + ": " + (key === Qt.Key_Tab ? "Tab" : "Shift+Tab") + " left the dialog for " + name(f))
                if (f === first)
                    return seen
                if (seen.indexOf(f) < 0)
                    seen.push(f)
            }
            fail("Tab doesn't come round to " + name(first) + ": " + seen.map(name).join(" > "))
        }

        // A button turned off while it has the focus is no stop once the
        // focus has moved on (Qt keeps the active focus item a stop, and a
        // plain `enabledState` binding would stay stale).
        function test_a_button_turned_off_with_the_focus_is_no_stop_after() {
            const d = open("rsvpDialog")
            try {
                d.response = "accept"
                const confirm = buttons(d).find(b => name(b) === "Confirm")
                verify(confirm, "Confirm, on once an answer is picked")
                confirm.forceActiveFocus(Qt.TabFocusReason)
                verify(confirm.activeFocus)
                d.response = ""
                compare(confirm.enabledState, false, "off now")
                // (Off, it does nothing on Enter or Space, focus or not.)
                pressed.clear()
                pressed.target = confirm
                keyClick(Qt.Key_Return)
                keyClick(Qt.Key_Space)
                compare(pressed.count, 0, "Enter and Space do nothing while it's off")
                verify(d.opened, "the dialog stays")
                pressed.target = null
                keyClick(Qt.Key_Tab)
                verify(!confirm.activeFocus, "Tab moved on")
                compare(confirm.activeFocusOnTab, false, "and it's no stop any more")
                const seen = round(d, buttons(d)[0], Qt.Key_Tab)
                verify(seen.indexOf(confirm) < 0, "a Tab round passes it")
            } finally {
                shut(d)
            }
        }

        // The new category's star (a check box) and its colours (one radio
        // group: Tab lands on the picked one, the arrows move the pick).
        function test_new_category_star_and_colours_by_keyboard() {
            const d = open("newCategoryDialog")
            try {
                const ctl = stops(d)
                const star = ctl.find(it => /^Favoriting/.test(name(it)))
                verify(star, "the star")
                star.forceActiveFocus(Qt.TabFocusReason)
                compare(d.favorite, false)
                keyClick(Qt.Key_Space)
                compare(d.favorite, true, "Space: on")
                keyClick(Qt.Key_Return)
                compare(d.favorite, false, "Return: off")
                keyClick(Qt.Key_Tab)
                compare(name(focused()), "Dark red", "Tab: the picked colour (the first)")
                keyClick(Qt.Key_Right)
                compare(d.picked, 1, "Right: the next colour picked")
                compare(name(focused()), "Cranberry", "and focused")
                keyClick(Qt.Key_Down)
                compare(d.picked, 14, "Down: a row on (13 a row)")
                keyClick(Qt.Key_End)
                compare(name(focused()), "None", "End: the last")
                keyClick(Qt.Key_Down)
                compare(d.picked, d.colors.length - 1, "past the edge: stays")
                keyClick(Qt.Key_Home)
                compare(d.picked, 0, "Home: the first")
                keyClick(Qt.Key_Tab)
                verify(name(focused()) !== "Cranberry", "Tab leaves the group: " + name(focused()))
                verify(d.opened, "nothing saved or closed by the arrows")
            } finally {
                shut(d)
            }
        }

        // (Runs after test_dialogs: Qt Test runs the functions by name.)
        function test_zz_every_danger_name_is_in_a_dialog() {
            compare(danger.filter(n => dangerSeen.indexOf(n) < 0), [], "a danger button not found in its dialog (renamed?): the check would be off")
        }

        function test_every_dialog_is_in_the_table() {
            compare(Table.dialogs.filter(id => !form.dialogForTest(id)), [], "the table's dialogs are the form's")
            compare(Object.keys(openers).sort(), Table.dialogs.slice().sort(), "an opener for each, and none more")
        }

        function test_dialogs_data() {
            return rows()
        }

        function test_dialogs(data) {
            const d = open(data.id, data.open)
            try {
                const all = stops(d)
                verify(buttons(d).length > 0, data.id + " has buttons")
                for (const it of all)
                    if (danger.indexOf(data.id + ": " + name(it)) >= 0 && dangerSeen.indexOf(data.id + ": " + name(it)) < 0)
                        dangerSeen = dangerSeen.concat([data.id + ": " + name(it)])
                const first = focused()
                verify(!within(first, d.contentItem.parent) || danger.indexOf(data.id + ": " + name(first)) < 0,
                       data.id + ": a danger button has the first focus: " + name(first))
                // (Every stop not pressed here is pressed in a test named in the table.)
                const unpressed = all.filter(it => typeof it.clicked !== "function" && it.Accessible.role !== Accessible.EditableText
                                                   && it.Accessible.role !== Accessible.RadioButton && !elsewhere(data.id, it))
                compare(unpressed.map(name), [], data.id + ": stops with no clicked() and no pressedElsewhere entry")
                // (A radio group: the radios of one parent, one of them reached.)
                // (A roving group or a list: what it holds, one of them reached.)
                const roves = p => p.homeEnd !== undefined && p.lastIndex !== undefined || p.atIndex !== undefined && p.cols !== undefined
                    || p.activeFocusOnTab && p.positionViewAtIndex !== undefined || p.keyOf !== undefined && p.rowAt !== undefined
                const rowOf = it => { for (let p = it.parent; p; p = p.parent) if (roves(p)) return p; return null }
                const lone = all.filter(it => it.Accessible.role !== Accessible.RadioButton && !rowOf(it))
                const roving = []
                for (const it of all) if (rowOf(it) && roving.indexOf(rowOf(it)) < 0) roving.push(rowOf(it))
                verify(roving.length <= Table.groups.filter(g => g.dialog === data.id && g.roving).length, data.id + ": a roving group not named in the table's groups")
                const radioParents = []
                for (const it of all)
                    if (it.Accessible.role === Accessible.RadioButton && radioParents.indexOf(it.parent) < 0)
                        radioParents.push(it.parent)
                if (data.group)
                    verify(radioParents.length > 0, data.tag + ": the radio group this row is for isn't shown")
                if (radioParents.length)
                    verify(Table.groups.some(g => g.dialog === data.id), data.id + ": a radio group not named in the table's groups")
                for (const key of [Qt.Key_Tab, Qt.Key_Backtab]) {
                    const seen = round(d, buttons(d)[0], key)
                    const reached = it => seen.indexOf(it) >= 0 || seen.some(s => within(s, it))
                    const missed = lone.filter(b => !reached(b))
                    compare(missed.map(name), [], data.id + ": " + (key === Qt.Key_Tab ? "Tab" : "Shift+Tab") + " misses buttons")
                    for (const p of radioParents)
                        verify(all.some(it => it.parent === p && reached(it)), data.id + ": no radio of a group reached")
                    for (const p of roving)
                        compare(all.filter(it => rowOf(it) === p && reached(it)).length, 1, data.id + ": one stop of a roving group")
                    compare(seen.filter(f => f.enabledState === false).map(name), [], data.id + ": a disabled button is a stop")
                }
            } finally {
                shut(d)
            }
        }

        // Enter and Space press each button once (it may close the dialog:
        // opened again for each).
        function test_keys_press_once_data() {
            return rows()
        }

        function test_keys_press_once(data) {
            let d = open(data.id, data.open)
            const count = buttons(d).length
            shut(d)
            for (let i = 0; i < count; i++) {
                for (const key of [Qt.Key_Return, Qt.Key_Space]) {
                    d = open(data.id, data.open)
                    try {
                        const b = buttons(d)[i]
                        // (Its press may take it away: Remove.)
                        const what = name(b)
                        pressed.clear()
                        pressed.target = b
                        b.forceActiveFocus(Qt.TabFocusReason)
                        keyClick(key)
                        compare(pressed.count, 1, data.id + ": " + what + " pressed once by " + (key === Qt.Key_Return ? "Enter" : "Space"))
                    } finally {
                        pressed.target = null
                        shut(d)
                    }
                }
            }
        }
    }
}
