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
// it. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 1500
    height: 900

    Ost.Theme { id: theme }
    Backend { id: backend }
    ChatBackend { id: chatBackend }
    SettingsBackend { id: settingsBackend }
    CalendarBackend { id: calendarBackend }
    AppHostBackend { id: appHostBackend }

    // Main.qml's first two sections.
    Rectangle { id: search; objectName: "search"; width: 100; height: 20; activeFocusOnTab: true }
    Rectangle { id: rail; objectName: "rail"; y: 30; width: 60; height: 20; activeFocusOnTab: true }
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
            root.cal.closeNewMenuForTest()
        }
    }
}
