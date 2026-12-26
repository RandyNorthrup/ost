// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost
import "../qml/section_cycle.mjs" as SectionCycle

// F6 in the calendar (TASK-1111, test-infra's walk on 2026-12-24): the
// calendar took F6 and Shift+F6 as well as the window, two shortcuts on one
// key, so from its side pane neither ran and the keyboard stayed there.
// F6 is the window's alone (here: a stand-in for Main.qml's, the same
// section_cycle.mjs): the title bar's Search, the app bar, then the
// calendar's own sections (the side pane, the toolbar, the grid), round
// again; Ctrl+Shift+Tab, a calendar key, steps back. An event's form open:
// the form is the calendar's one section. A menu with the keyboard keeps
// it. Inside the calendar Ctrl+F6 and Ctrl+Shift+F6 go round its own
// sections only, in Teams 26334's order (calorder6, 2026-12-26), each stop
// named; F6 still leaves. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 1500
    height: 900

    Ost.Theme { id: theme }
    // (Regional formats: the grid's name says its selection's times.)
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }) }) }
    Component.onCompleted: Backends.core = backend
    ChatBackend { id: chatBackend }
    SettingsBackend { id: settingsBackend }
    CalendarBackend { id: calendarBackend }
    AppHostBackend { id: appHostBackend }

    // Main.qml's first two sections.
    Rectangle { id: search; objectName: "search"; width: 100; height: 20; activeFocusOnTab: true; Accessible.name: "Search" }
    Rectangle { id: rail; objectName: "rail"; y: 30; width: 60; height: 20; activeFocusOnTab: true; Accessible.name: "Activity" }
    property Item cal: null
    function sections() {
        const list = [[search, () => search.forceActiveFocus(Qt.TabFocusReason)], [rail, () => rail.forceActiveFocus(Qt.TabFocusReason)]]
        return cal ? list.concat(cal.sections()) : list
    }
    property int f6: 0
    Shortcut { sequences: ["Ctrl+F6", "F6"]; onActivated: { root.f6++; SectionCycle.cycle(root.sections(), () => root.Window.activeFocusItem, 1) } }
    Shortcut { sequences: ["Ctrl+Shift+F6", "Shift+F6"]; onActivated: { root.f6++; SectionCycle.cycle(root.sections(), () => root.Window.activeFocusItem, -1) } }
    Connections {
        target: root.cal
        function onSectionStep(by) { SectionCycle.cycle(root.sections(), () => root.Window.activeFocusItem, by) }
    }

    TestCase {
        name: "CalendarSections"
        when: windowShown

        function init() {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/CalendarView.qml"))
            compare(c.status, Component.Ready, c.errorString())
            root.cal = createTemporaryObject(c, root, { x: 80, width: 1400, height: 880, events: [] })
            verify(root.cal)
            root.f6 = 0
        }
        // Which section has the keyboard: "search", "rail", or the index of
        // the calendar's section.
        function where() {
            const f = root.Window.activeFocusItem
            if (SectionCycle.within(f, search)) return "search"
            if (SectionCycle.within(f, rail)) return "rail"
            const s = root.cal.sections()
            for (let i = 0; i < s.length; i++) if (SectionCycle.within(f, s[i][0])) return "cal" + i
            return "none: " + f
        }

        function test_f6_goes_through_the_calendars_sections_and_out() {
            const s = root.cal.sections()
            compare(s.length, 3, "the side pane, the toolbar and the grid")
            s[0][1]()
            compare(where(), "cal0", "the side pane")
            const seen = []
            for (let i = 0; i < 5; i++) { keyClick(Qt.Key_F6); seen.push(where()) }
            compare(root.f6, 5, "every F6 is the window's")
            compare(seen, ["cal1", "cal2", "search", "rail", "cal0"])
            const back = []
            for (let i = 0; i < 5; i++) { keyClick(Qt.Key_F6, Qt.ShiftModifier); back.push(where()) }
            compare(back, ["rail", "search", "cal2", "cal1", "cal0"])
        }

        // The name a screen reader says at the stop: the focused item's, or
        // its nearest named parent's.
        function named() {
            for (let p = root.Window.activeFocusItem; p; p = p.parent)
                if (p.Accessible && p.Accessible.name) return p.Accessible.name
            return ""
        }
        function stops(key, mods, n) {
            const out = []
            for (let i = 0; i < n; i++) {
                keyClick(key, mods)
                const w = where(), name = named()
                verify(name !== "", "stop " + (i + 1) + " (" + w + ") has a name: " + root.cal.focusForTest())
                out.push(w)
            }
            return out
        }

        // Teams 26334 (calorder6, 2026-12-26): in the calendar Ctrl+F6
        // cycles grid → date selector → toolbar and Ctrl+Shift+F6 the
        // reverse, never leaving the calendar; the window's shortcut doesn't
        // run. (sections(): cal0 the side pane, cal1 the toolbar, cal2 the
        // grid.)
        function test_ctrl_f6_cycles_the_calendars_own_sections_in_teams_order() {
            root.cal.enterToolbar()
            compare(where(), "cal1", "the toolbar")
            compare(named(), "Go to today")
            compare(stops(Qt.Key_F6, Qt.ControlModifier, 6), ["cal2", "cal0", "cal1", "cal2", "cal0", "cal1"], "grid, date selector, toolbar, round")
            compare(stops(Qt.Key_F6, Qt.ControlModifier | Qt.ShiftModifier, 6), ["cal0", "cal2", "cal1", "cal0", "cal2", "cal1"], "toolbar, date selector, grid, round")
            compare(root.f6, 0, "the window's Ctrl+F6 never ran")
            root.cal.enterGrid()
            keyClick(Qt.Key_F6, Qt.ControlModifier)
            compare(named(), "Calendar", "the side pane, by its heading")
        }

        // F6 and Shift+F6 stay the window's: the way out of the calendar
        // (and in) from any of its sections, after Ctrl+F6 too.
        function test_f6_leaves_the_calendar_after_ctrl_f6() {
            root.cal.enterToolbar()
            keyClick(Qt.Key_F6, Qt.ControlModifier)
            compare(where(), "cal2", "Ctrl+F6: the grid")
            compare(stops(Qt.Key_F6, Qt.NoModifier, 2), ["search", "rail"], "F6: out to Search, then the app bar")
            compare(root.f6, 2)
            root.cal.enterPane()
            compare(stops(Qt.Key_F6, Qt.ShiftModifier, 2), ["rail", "search"], "Shift+F6: out the other way")
        }

        // Outside the calendar's sections Ctrl+F6 is the window's, so the app
        // bar's Ctrl+F6 goes into the calendar (its first section).
        function test_ctrl_f6_from_the_app_bar_enters_the_calendar() {
            rail.forceActiveFocus()
            keyClick(Qt.Key_F6, Qt.ControlModifier)
            compare(root.f6, 1, "the window's")
            compare(where(), "cal0", "the side pane")
            keyClick(Qt.Key_F6, Qt.ControlModifier)
            compare(root.f6, 1, "inside, the calendar's")
            compare(where(), "cal1", "the toolbar")
        }

        // With the side pane shut, Ctrl+F6 goes between the grid and the
        // toolbar.
        function test_ctrl_f6_without_the_side_pane() {
            root.cal.togglePane()
            tryVerify(() => root.cal.sections().length === 2, 3000, "the toolbar and the grid")
            root.cal.enterGrid()
            compare(stops(Qt.Key_F6, Qt.ControlModifier, 4), ["cal0", "cal1", "cal0", "cal1"], "toolbar, grid, round")
            compare(root.f6, 0)
        }

        // An event's form open: the form is one section, so Ctrl+F6 is the
        // window's (out to Search), as F6 is.
        function test_ctrl_f6_in_an_open_form_is_the_windows() {
            root.cal.openForm(new Date(), [], null)
            tryVerify(() => root.cal.formShownForTest(), 3000, "the form is open")
            root.cal.sections()[0][1]()
            compare(where(), "cal0", "in the form")
            keyClick(Qt.Key_F6, Qt.ControlModifier)
            compare(root.f6, 1)
            compare(where(), "search")
        }

        function test_ctrl_shift_tab_steps_back_from_the_grid() {
            const s = root.cal.sections()
            s[2][1]()
            compare(where(), "cal2", "the grid")
            keyClick(Qt.Key_Tab, Qt.ControlModifier | Qt.ShiftModifier)
            compare(where(), "cal1", "the toolbar")
            compare(root.f6, 0)
        }

        function test_an_open_form_is_the_calendars_one_section() {
            root.cal.openForm(new Date(), [], null)
            tryVerify(() => root.cal.formShownForTest(), 3000, "the form is open")
            const s = root.cal.sections()
            compare(s.length, 1, "the form, not the calendar behind it")
            rail.forceActiveFocus()
            keyClick(Qt.Key_F6)
            compare(where(), "cal0", "F6 from the app bar goes into the form")
            keyClick(Qt.Key_F6)
            compare(where(), "search")
        }

        function test_a_menu_with_the_keyboard_keeps_it() {
            root.cal.openNewMenuForTest()
            const f = root.Window.activeFocusItem
            verify(SectionCycle.inPopup(f), "the menu has the keyboard: " + f)
            keyClick(Qt.Key_F6)
            compare(root.Window.activeFocusItem, f, "F6 leaves it where it is")
            keyClick(Qt.Key_F6, Qt.ShiftModifier)
            compare(root.Window.activeFocusItem, f)
            keyClick(Qt.Key_F6, Qt.ControlModifier)
            compare(root.Window.activeFocusItem, f, "and so does Ctrl+F6")
            root.cal.closeNewMenuForTest()
        }
    }
}
