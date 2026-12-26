// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A new meeting filled in with the keyboard alone (TASK-1095). Teams 26334's
// New meeting (TASK-0857's walk, 2026-12-24): from Add title, Tab goes
// through the attendees, the date and time, the location and the Teams
// meeting switch into the body; in the body Tab and Ctrl+Tab type a tab,
// Shift+Tab goes back to the switch and F6 is the window's. OST's form in
// that order for every control it shows, then the format buttons, Send or
// Save, Close, the tabs, the command bar and the options pane (not read in
// Teams: as they show). Every stop that isn't a text field shows a focus
// outline and works with Enter and Space; a list opened from the chain
// closes on Esc, the form stays and the focus goes back to its opener.
// Real key events, offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 1584
    height: 900

    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }) }) }
    Component.onCompleted: Backends.core = backend

    // The window's F6 (Main.qml's: section_cycle).
    property int f6: 0
    Shortcut { sequences: ["F6", "Shift+F6"]; onActivated: root.f6++ }

    Ost.CalendarView {
        id: view
        anchors.fill: parent
    }

    TestCase {
        name: "MeetingFormTabChain"
        when: windowShown

        property var form: null

        function init() {
            root.f6 = 0
            view.formOpen = true
            form = view.needForm()
            form.openNew(new Date(2026, 11, 31, 10, 0), [], null)
            waitForRendering(form)
        }
        function cleanup() {
            view.formOpen = false
        }

        function focused() { return root.Window.activeFocusItem }
        // The name a screen reader says at the stop: the focused item's,
        // or its nearest named parent's.
        function named(it) {
            for (let p = it || focused(); p; p = p.parent)
                if (p.Accessible && p.Accessible.name) return p.Accessible.name
            return ""
        }
        function within(it, o) { for (let p = it; p; p = p.parent) if (p === o) return true; return false }
        function byName(name) {
            const seen = []
            const walk = it => {
                if (!it || seen.indexOf(it) >= 0) return null
                seen.push(it)
                if (it.visible === false) return null
                if (it.Accessible && it.Accessible.name === name && it.width > 0) return it
                const d = it.children || []
                for (let i = 0; i < d.length; i++) { const f = walk(d[i]); if (f) return f }
                return null
            }
            return walk(form)
        }
        function isText(it) { const s = String(it); return s.indexOf("QQuickTextInput") === 0 || s.indexOf("QQuickTextEdit") === 0 }
        // Every visible control of the form a pointer can use: an item a
        // screen reader calls a button, switch, list, link, tab or field,
        // and every text field (not a popup's, not the Outlook page's).
        function operable() {
            const out = [], seen = []
            const roles = [Accessible.Button, Accessible.CheckBox, Accessible.ComboBox, Accessible.Link, Accessible.PageTab, Accessible.RadioButton]
            const walk = it => {
                if (!it || seen.indexOf(it) >= 0 || it.visible === false) return
                seen.push(it)
                const r = it.Accessible ? it.Accessible.role : -1
                const off = it.enabledState === false || (isText(it) && it.readOnly)
                if ((roles.indexOf(r) >= 0 || isText(it)) && !off && it.width > 0 && it.height > 0) out.push(it)
                const d = it.children || []
                for (let i = 0; i < d.length; i++) walk(d[i])
            }
            walk(form)
            return out
        }
        // A screen reader hears each stop as one: a role, a name, and that
        // it takes the focus.
        function heardAsStops(stops) {
            const unsaid = stops.filter(s => !s.Accessible || !s.Accessible.role || !s.Accessible.name || !s.Accessible.focusable)
            compare(unsaid.map(x => named(x) + " [role " + (x.Accessible ? x.Accessible.role : "none") + ", name '" + (x.Accessible ? x.Accessible.name : "")
                               + "', focusable " + (x.Accessible ? x.Accessible.focusable : "?") + ", " + String(x).split("(")[0] + "]"),
                    [], "every stop has a role, a name and focusable")
        }
        // Tab (or Shift+Tab) `n` times, each stop's name.
        function walkKeys(mods, n) {
            const out = []
            for (let i = 0; i < n; i++) { keyClick(Qt.Key_Tab, mods); out.push(named()) }
            return out
        }
        function title() { const t = byName("Add title"); t.forceActiveFocus(); compare(named(), "Add title"); return t }

        // #1: from Add title, Tab in Teams' order into the body.
        function test_tab_goes_through_the_form_in_teams_order() {
            title()
            compare(walkKeys(Qt.NoModifier, 11), ["Add required attendees", "+ Optional", "Start date", "Start time", "End date", "End time", "All day",
                                                  "Recurrence", "Add channel", "Add location", "Online meeting"], "Teams' order, OST's own controls where they show")
            keyClick(Qt.Key_Tab)
            compare(named(), "Type details for this new meeting", "the body")
        }

        // #1, #5: Shift+Tab walks the same chain back from Add title, round
        // the whole form (the buttons, tabs, bar and pane, the body's format
        // buttons, the body, the fields), and Tab walks it forwards from
        // the buttons; every visible control is on it.
        function test_the_chain_both_ways_reaches_every_control() {
            title()
            const back = []
            for (let i = 0; i < 80; i++) {
                keyClick(Qt.Key_Tab, Qt.ShiftModifier)
                if (named() === "Add title") break
                back.push(focused())
            }
            compare(named(), "Add title", "round to the title: " + back.map(x => named(x)).join(" < "))
            const names = back.map(x => named(x))
            const at = n => names.indexOf(n)
            verify(at("Online meeting") > at("Type details for this new meeting"), "the switch before the body")
            verify(at("Type details for this new meeting") > at("Bold"), "the body before its format buttons")
            verify(at("Bold") > at("Add an agenda") && at("Add an agenda") > at("Save"), "the format buttons, Add an agenda, then the form's buttons")
            verify(at("Save") > at("Close") && at("Close") > at("Details"), "Save, Close, then the tabs")
            verify(at("Details") > at("Show as: Busy"), "then the command bar")
            // Forwards from Save: the same stops the other way.
            byName("Save").forceActiveFocus()
            const fwd = [named()]
            for (let i = 0; i < 80 && named() !== "Add title"; i++) { keyClick(Qt.Key_Tab); fwd.push(named()) }
            compare(fwd[fwd.length - 1], "Add title")
            const tail = names.slice(0, names.indexOf("Save") + 1).reverse()
            compare(fwd.slice(0, -1), tail, "forwards from Save, the chain back reversed")
            // Every visible, operable control: a stop, or inside one.
            const stops = back.concat([byName("Add title")])
            const missing = operable().filter(it => !stops.some(s => s === it || within(it, s)))
            compare(missing.map(x => named(x) || String(x)), [], "every control the form shows is on the chain")
            heardAsStops(stops)
        }

        // #5: with attendees (their chips and the suggested times), a
        // location and the optional field, every control is still on it.
        function test_with_attendees_and_a_place_every_control_is_on_the_chain() {
            form.openNew(new Date(2026, 11, 31, 10, 0), [{ address: "a@example.com", name: "Ann" }, { address: "b@example.com", name: "Ben" }], null)
            form.showOptional = true
            const loc = byName("Add location")
            loc.forceActiveFocus()
            loc.text = "Room 1"
            keyClick(Qt.Key_Return)
            waitForRendering(form)
            title()
            const stops = [focused()]
            for (let i = 0; i < 100; i++) { keyClick(Qt.Key_Tab, Qt.ShiftModifier); if (named() === "Add title") break; stops.push(focused()) }
            compare(named(), "Add title", "round")
            const names = stops.map(x => named(x))
            const fwd = names.slice(1).reverse()
            compare(fwd.slice(0, fwd.indexOf("Type details for this new meeting") + 1),
                    ["Remove Ann", "Remove Ben", "Add required attendees", "Add optional attendees", "Start date", "Start time", "End date", "End time", "All day",
                     "10:00 AM-10:30 AM", "9:30 AM-10:00 AM", "10:30 AM-11:00 AM", "Recurrence", "Add channel", "Remove Room 1", "Add location", "Online meeting",
                     "Type details for this new meeting"], "the chips in their field, the suggested times after the times, the place before the location field")
            const missing = operable().filter(it => !stops.some(s => s === it || within(it, s)))
            compare(missing.map(x => named(x) || String(x)), [], "every control the form shows is on the chain")
            heardAsStops(stops)
        }

        // #2: each stop that isn't a text field shows a focus outline while
        // it has the focus, and only then.
        function test_buttons_switches_and_lists_show_a_focus_outline() {
            title()
            const seen = []
            for (let i = 0; i < 80; i++) {
                keyClick(Qt.Key_Tab, Qt.ShiftModifier)
                const f = focused()
                if (named() === "Add title") break
                if (isText(f)) continue
                const ring = ringOf(f)
                verify(ring, named(f) + " has a focus outline")
                seen.push(named(f))
            }
            verify(seen.length > 20, "outlines checked: " + seen.length)
            byName("Add title").forceActiveFocus()
            verify(!ringOf(byName("All day")), "no outline without the focus")
        }
        // A 2 px outline in or on the item, shown.
        function ringOf(f) {
            const d = [f]
            for (let i = 0; i < d.length && i < 40; i++) for (const k of d[i].children || []) d.push(k)
            return d.find(x => x && x.border !== undefined && x.border.width >= 2 && x.visible && x.color !== undefined && x.color.a === 0) || null
        }

        // #2: a button turned off while it has the focus takes no more keys
        // (BarButton's and FmtButton's, as FormButton's). A held key's
        // repeats: key_press.test.mjs (QtTest sends no repeats).
        SignalSpy { id: spy; signalName: "clicked" }
        function test_a_button_turned_off_while_focused_takes_no_more_keys() {
            const body = byName("Type details for this new meeting")
            body.forceActiveFocus()
            keyClick(Qt.Key_A)
            const undo = byName("Undo typing")
            verify(undo && undo.enabledState, "Undo on after typing")
            spy.clear(); spy.target = undo
            undo.forceActiveFocus()
            keyClick(Qt.Key_Return)
            compare(spy.count, 1, "Enter undoes")
            tryVerify(() => !undo.enabledState, 2000, "nothing more to undo: Undo off, still focused")
            verify(undo.activeFocus, "the focus stays on it")
            keyClick(Qt.Key_Return); keyClick(Qt.Key_Enter); keyClick(Qt.Key_Space)
            compare(spy.count, 1, "Undo turned off takes no Enter or Space")
            // The command bar's (BarButton).
            const opts = byName("Meeting options")
            verify(opts && opts.enabledState === true, "Meeting options on")
            form.paneOpen = false
            spy.clear(); spy.target = opts
            try {
                opts.forceActiveFocus()
                opts.enabledState = false
                keyClick(Qt.Key_Return); keyClick(Qt.Key_Space)
                compare(spy.count, 0, "a bar button turned off takes no Enter or Space")
                verify(!form.paneOpen, "the pane stays shut")
                opts.enabledState = true
                keyClick(Qt.Key_Return)
                compare(spy.count, 1, "on again, Enter works it")
            } finally {
                opts.enabledState = true
                spy.target = null
                form.paneOpen = false
            }
        }

        // #2: Space and Enter work them.
        function test_space_and_enter_work_switches_buttons_and_lists() {
            const allDay = byName("All day")
            const was = form.allDay
            allDay.forceActiveFocus()
            keyClick(Qt.Key_Space)
            compare(form.allDay, !was, "Space toggles All day")
            keyClick(Qt.Key_Return)
            compare(form.allDay, was, "Enter toggles it back")
            const online = form.online
            byName("Online meeting").forceActiveFocus()
            keyClick(Qt.Key_Space)
            compare(form.online, !online, "Space toggles Online meeting")
            byName("+ Optional").forceActiveFocus()
            keyClick(Qt.Key_Return)
            tryVerify(() => named() === "Add optional attendees", 2000, "Enter on + Optional: the optional field, focused")
            byName("Recurrence").forceActiveFocus()
            keyClick(Qt.Key_Space)
            tryVerify(() => !!focused() && String(focused().Accessible.role) === String(Accessible.MenuItem) || named() === "Does not repeat", 2000, "Space opens the repeat list: " + named())
            keyClick(Qt.Key_Escape)
            tryCompare(root.Window, "activeFocusItem", byName("Recurrence"), 2000, "Esc: back on Recurrence")
        }

        // #3: in the body Tab and Ctrl+Tab type a tab and keep the focus,
        // Shift+Tab goes back to the Online meeting switch, F6 and
        // Shift+F6 are the window's.
        function test_the_body_keeps_tab_and_gives_back_shift_tab() {
            const body = byName("Type details for this new meeting")
            body.forceActiveFocus()
            keyClick(Qt.Key_Tab)
            compare(focused(), body, "Tab stays in the body")
            compare(body.getText(0, body.length).split("\t").length - 1, 1, "a tab typed")
            keyClick(Qt.Key_Tab, Qt.ControlModifier)
            compare(focused(), body, "Ctrl+Tab too")
            compare(body.getText(0, body.length).split("\t").length - 1, 2, "two tabs typed")
            keyClick(Qt.Key_F6)
            keyClick(Qt.Key_F6, Qt.ShiftModifier)
            compare(root.f6, 2, "F6 and Shift+F6 are the window's")
            body.forceActiveFocus()
            keyClick(Qt.Key_Tab, Qt.ShiftModifier)
            compare(named(), "Online meeting", "Shift+Tab: the Online meeting switch")
        }

        // #4: a picker or list opened from the chain closes on Esc, the
        // form stays open and the focus is back on its opener.
        function test_esc_closes_a_list_not_the_form() {
            const start = byName("Start date")
            start.forceActiveFocus()
            keyClick(Qt.Key_Return)
            tryVerify(() => !within(focused(), start) && !!focused(), 2000, "the date picker has the focus")
            keyClick(Qt.Key_Escape)
            tryVerify(() => focused() === start, 2000, "Esc: back on Start date, " + named())
            verify(view.formOpen && form.visible, "the form stays")

            const time = byName("Start time")
            time.forceActiveFocus()
            keyClick(Qt.Key_Down, Qt.AltModifier)
            tryVerify(() => focused() !== time && !!focused(), 2000, "the time list has the focus")
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Escape)
            tryVerify(() => focused() === time, 2000, "Esc: back on Start time, " + named())
            verify(view.formOpen && form.visible, "the form stays")

            const show = byName("Show as: Busy")
            show.forceActiveFocus()
            keyClick(Qt.Key_Return)
            tryVerify(() => focused() !== show && !!focused(), 2000, "the Show as menu has the focus")
            keyClick(Qt.Key_Escape)
            tryVerify(() => focused() === show, 2000, "Esc: back on Show as")
            verify(view.formOpen && form.visible, "the form stays")

            // (Esc on the form itself still asks to close it.)
            byName("Add title").forceActiveFocus()
            keyClick(Qt.Key_Escape)
            tryVerify(() => !view.formOpen || !form.visible, 2000, "Esc on the form closes it")
        }

        // A date picked with the keyboard alone: Enter opens the picker on
        // the field's day, the arrows move a day or a week, Enter picks it
        // and the focus is back on the field.
        function test_a_date_picked_by_keyboard() {
            const start = byName("Start date")
            start.forceActiveFocus()
            keyClick(Qt.Key_Return)
            tryVerify(() => !within(focused(), start) && !!focused(), 2000, "the picker has the focus")
            keyClick(Qt.Key_Right)
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Return)
            tryVerify(() => focused() === start, 2000, "back on Start date")
            compare([form.startAt.getFullYear(), form.startAt.getMonth() + 1, form.startAt.getDate(), form.startAt.getHours()], [2027, 1, 8, 10], "Dec 31 + 1 day + 1 week, at 10")
        }

        // A time picked from its list with the keyboard alone.
        function test_a_time_picked_by_keyboard() {
            const time = byName("Start time")
            time.forceActiveFocus()
            keyClick(Qt.Key_Down, Qt.AltModifier)
            tryVerify(() => focused() !== time, 2000)
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Return)
            tryVerify(() => focused() === time, 2000, "back on Start time")
            compare(form.startAt.getHours() * 60 + form.startAt.getMinutes(), 10 * 60 + 30, "10:30, a step on")
        }
    }
}
