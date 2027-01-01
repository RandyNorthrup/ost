// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Acceptable times by keyboard (OutlookAcceptableTimes.qml, TASK-0857): the
// month's arrows; the days as one Tab stop, Left / Right a day, Up / Down a
// week, into the next month and never before today; a series' weekdays as one;
// the times and Custom's boxes, whose menus open and close by keyboard; Esc
// closes it and the focus is back where it was. Offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 800
    height: 600

    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }) }) }
    Component.onCompleted: { Backends.core = backend }
    Ost.Theme { id: theme }

    Item { id: opener; objectName: "opener"; activeFocusOnTab: true }
    // The event form, what the popover reads of it.
    Component {
        id: formC
        QtObject {
            property bool acceptSeries: false
            property var acceptDays: []
            property var acceptTimes: [[0, 720]]
            property var acceptWeekdays: []
            property var seriesWeekdays: [1]
            property date startAt: new Date(2030, 0, 1, 9, 0)
            function isoDay(d) { return Qt.formatDateTime(d, "yyyy-MM-dd") }
        }
    }
    Component { id: popC; Ost.OutlookAcceptableTimes {} }

    TestCase {
        name: "OutlookAcceptableTimesKeys"
        when: windowShown

        function init() { failOnWarning(/^(?![\s\S]*Invalid image provider: image:\/\/fluent)/) }
        function focused() { return top.Window.activeFocusItem }
        function nameOf(a) { return a ? String(a.Accessible.name) || a.objectName : "" }
        /// Fluent's outline shows on `a`.
        function ringed(a) { return a.children.some(c => c.visible && c.border && c.border.width === 2 && c.color.a === 0) }
        /// The focus is on `name`, with its outline.
        function on(name, why) {
            compare(nameOf(focused()), name, why)
            if (focused().objectName !== name) verify(ringed(focused()), "the outline on " + name)
        }

        property var form: null
        /// Today plus `n` days.
        function day(n) { const t = new Date(); return new Date(t.getFullYear(), t.getMonth(), t.getDate() + n) }
        /// The first of the month `n` months on, plus `d` days.
        function first(n, d) { const t = new Date(); return new Date(t.getFullYear(), t.getMonth() + n, 1 + (d || 0)) }
        function dayName(d) { return theme.fmtDate(d, "d, MMMM, yyyy") }
        function make(series) {
            opener.forceActiveFocus()
            form = createTemporaryObject(formC, top)
            form.acceptDays = [form.isoDay(day(0))]
            form.acceptSeries = !!series
            const p = createTemporaryObject(popC, top, { form: form })
            verify(p)
            p.open()
            tryCompare(p, "opened", true)
            return p
        }
        function tabs(n) { for (let i = 0; i < n; i++) keyClick(Qt.Key_Tab) }

        function test_months_and_days() {
            const p = make()
            keyClick(Qt.Key_Tab)
            on("Go to next month", "this month: no way back, no stop")
            keyClick(Qt.Key_Return)
            compare(p.month.getMonth(), first(1).getMonth())
            keyClick(Qt.Key_Tab)
            on(dayName(first(1)))
            keyClick(Qt.Key_Right)
            on(dayName(first(1, 1)))
            keyClick(Qt.Key_Down)
            on(dayName(first(1, 8)))
            keyClick(Qt.Key_Space)
            compare(form.acceptDays, [form.isoDay(day(0)), form.isoDay(first(1, 8))])
            keyClick(Qt.Key_Return)
            compare(form.acceptDays, [form.isoDay(day(0))])
            keyClick(Qt.Key_Up)
            keyClick(Qt.Key_Left)
            on(dayName(first(1)))
            keyClick(Qt.Key_PageDown)
            on(dayName(first(2)))
            keyClick(Qt.Key_Left)
            on(dayName(first(2, -1)), "into the month before")
            keyClick(Qt.Key_Backtab)
            on("Go to next month")
            keyClick(Qt.Key_Backtab)
            on("Go to previous month")
            keyClick(Qt.Key_Space)
            compare(p.month.getMonth(), first(0).getMonth())
            on("Go to previous month", "off now, the focus stays till Tab")
            keyClick(Qt.Key_Space)
            compare(p.month.getMonth(), first(0).getMonth())
            tabs(2)
            on(dayName(day(0)), "today")
            keyClick(Qt.Key_Left)
            keyClick(Qt.Key_Up)
            keyClick(Qt.Key_Home)
            keyClick(Qt.Key_PageUp)
            on(dayName(day(0)), "never before today")
            keyClick(Qt.Key_End)
            on(dayName(day(6 - day(0).getDay())), "the week's end")
            keyClick(Qt.Key_Escape)
            tryCompare(p, "visible", false)
            on("opener")
        }
        function test_times_and_custom() {
            const p = make()
            tabs(3)
            on("Morning (before 12:00 PM)")
            tabs(1)
            keyClick(Qt.Key_Space)
            compare(form.acceptTimes, [[0, 720], [720, 780]])
            verify(focused().Accessible.checked)
            tabs(1)
            on("Afternoon (after 1:00 PM)")
            tabs(1)
            on("Custom")
            keyClick(Qt.Key_Tab)
            on("Go to next month", "Custom off: its boxes are no stops")
            keyClick(Qt.Key_Backtab)
            on("Custom")
            keyClick(Qt.Key_Return)
            compare(form.acceptTimes.length, 3)
            tabs(1)
            on("Start time")
            compare(focused().Accessible.description, "9:00 AM", "a screen reader hears the time")
            keyClick(Qt.Key_Return)
            tryVerify(() => nameOf(focused()) === "12:00 AM", 1000, "its menu, on the first time")
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Return)
            tryVerify(() => nameOf(focused()) === "Start time")
            compare(p.customFrom, 30)
            tabs(1)
            on("End time")
            keyClick(Qt.Key_Down)
            tryVerify(() => nameOf(focused()) === "12:00 AM")
            keyClick(Qt.Key_Escape)
            tryVerify(() => nameOf(focused()) === "End time")
            verify(p.opened, "Esc closes the menu only")
        }
        function test_a_series_weekdays() {
            make(true)
            keyClick(Qt.Key_Tab)
            on("Sunday")
            keyClick(Qt.Key_Right)
            on("Tuesday", "past Monday, the series' own")
            keyClick(Qt.Key_Space)
            compare(form.acceptWeekdays, [2])
            keyClick(Qt.Key_End)
            keyClick(Qt.Key_Return)
            compare(form.acceptWeekdays, [2, 6])
            keyClick(Qt.Key_Tab)
            on("Morning (before 12:00 PM)")
            keyClick(Qt.Key_Backtab)
            on("Saturday")
        }
    }
}
