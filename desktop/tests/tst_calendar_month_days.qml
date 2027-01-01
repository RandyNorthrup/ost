// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The month's day numbers: today's in the middle of its circle, every other
// one as wide as it is, in the next month and after midnight too. Its width
// once asked for its own implicit width, a binding loop then (TASK-0857.02).
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 1600
    height: 900

    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", longDate: "dddd, MMMM d, yyyy" }) }) }
    Component.onCompleted: Backends.core = backend
    ChatBackend { id: chatBackend }
    SettingsBackend { id: settingsBackend }
    CalendarBackend { id: calendarBackend }
    AppHostBackend { id: appHostBackend }

    property Item cal: null

    TestCase {
        name: "CalendarMonthDays"
        when: windowShown

        function init() {
            failOnWarning(/Binding loop/)
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/CalendarView.qml"))
            compare(c.status, Component.Ready, c.errorString())
            root.cal = createTemporaryObject(c, root, { x: 80, width: 1500, height: 880, start: new Date(2027, 0, 11), now: new Date(2027, 0, 6, 9), view: "month", events: [{
                id: "One", subject: "One", event_type: "singleInstance", is_organizer: true, organizer: "Test 4", organizer_address: "t4@example.com", response: "organizer",
                start_utc: new Date(2027, 0, 12, 10).toISOString(), end_utc: new Date(2027, 0, 12, 11).toISOString(), attendees: []
            }] })
            verify(root.cal)
            waitForRendering(root.cal)
        }
        /// The shown days' numbers: [{day, today, text}].
        function numbers() {
            const out = []
            const go = it => {
                if (it.inMonth !== undefined && it.day !== undefined && it.today !== undefined) {
                    const t = Array.from(it.children).find(i => i.text !== undefined && i.font !== undefined)
                    out.push({ day: it.day, today: it.today, text: t })
                    return
                }
                for (let i = 0; i < it.children.length; i++) go(it.children[i])
            }
            go(root.cal)
            return out
        }
        function days(month, today) {
            const all = numbers()
            verify(all.length >= 28 && all.length % 7 === 0, all.length + " days")
            verify(all.some(n => n.day.getMonth() === month && n.day.getDate() === 15), "the month asked for")
            compare(all.filter(n => n.today).map(n => n.day.getDate()).join(), today)
        }
        /// Only once the days have changed: Qt measures a text when its
        /// implicit width is first read, and the loop came from that reading.
        function widths() {
            for (const n of numbers()) {
                verify(n.text.implicitWidth > 0, n.text.text)
                compare(n.text.width, n.today ? 22 : n.text.implicitWidth, n.text.text)
            }
        }

        function test_the_next_month() {
            days(0, "6")
            root.cal.start = new Date(2027, 1, 11)
            waitForRendering(root.cal)
            days(1, "")
            widths()
        }
        function test_after_midnight() {
            days(0, "6")
            root.cal.now = new Date(2027, 0, 7, 0, 0, 5)
            waitForRendering(root.cal)
            days(0, "7")
            widths()
        }
    }
}
