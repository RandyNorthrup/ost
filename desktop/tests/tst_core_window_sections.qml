// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost
import "../qml/section_cycle.mjs" as SectionCycle

// F6 in an app's own window (TASK-1111, Codex on #988): the calendar's own
// window (CoreAppWindow) had neither the window's F6 shortcuts nor the
// calendar's sectionStep wired, so once the calendar gave its F6 up, F6,
// Shift+F6 and Ctrl+Shift+Tab did nothing there. The window now cycles
// through its view's sections as Main.qml does. Offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 200
    height: 100

    Ost.Theme { id: theme }

    TestCase {
        name: "CoreWindowSections"
        when: windowShown

        property var win: null
        function init() {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/CoreAppWindow.qml"))
            compare(c.status, Component.Ready, c.errorString())
            win = createTemporaryObject(c, root, { app: "calendar", appName: "Calendar", width: 1200, height: 800 })
            verify(win)
            win.show()
            win.requestActivate()
            tryVerify(() => win.active, 3000, "the calendar's window is active")
            tryVerify(() => !!win.calendar, 3000, "its calendar is there")
            // (The window takes the keyboard once it is the focus window.)
            tryVerify(() => { win.calendar.sections()[0][1](); return !!win.activeFocusItem }, 3000, "the window has the keyboard")
        }
        // Which of the calendar's sections has the keyboard.
        function where() {
            const f = win.activeFocusItem
            const s = win.calendar.sections()
            for (let i = 0; i < s.length; i++) if (SectionCycle.within(f, s[i][0])) return "cal" + i
            return "none: " + f
        }
        function key(k, m) { keyClick(k, m || Qt.NoModifier, -1) }

        function test_f6_goes_round_the_calendars_sections() {
            const s = win.calendar.sections()
            compare(win.sections().length, s.length, "the window's sections are the calendar's")
            const n = s.length
            verify(n >= 2, "at least the toolbar and the grid: " + n)
            s[0][1]()
            compare(where(), "cal0")
            const seen = []
            for (let i = 1; i <= n; i++) { key(Qt.Key_F6); seen.push(where()) }
            compare(seen, s.map((x, i) => "cal" + ((i + 1) % n)), "F6 goes round")
            const back = []
            for (let i = 1; i <= n; i++) { key(Qt.Key_F6, Qt.ShiftModifier); back.push(where()) }
            compare(back, s.map((x, i) => "cal" + (((-1 - i) % n + n) % n)), "Shift+F6 goes back round")
            key(Qt.Key_F6, Qt.ControlModifier)
            compare(where(), "cal1", "Ctrl+F6 too")
        }

        function test_ctrl_shift_tab_steps_back_a_section() {
            const s = win.calendar.sections()
            s[s.length - 1][1]()
            compare(where(), "cal" + (s.length - 1))
            key(Qt.Key_Tab, Qt.ControlModifier | Qt.ShiftModifier)
            compare(where(), "cal" + (s.length - 2))
        }
    }
}
