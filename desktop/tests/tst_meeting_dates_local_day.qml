// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// qml-test-tz: PST8PDT,M3.2.0,M11.1.0

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The channel Meetings pane (ChannelMeetingsPane.qml) names a meeting's day
// by the local calendar, also for a time at exactly 00:00:00 UTC (TASK-1160).
// Qt.formatDate gave the UTC day for such a time (the local one for any
// other): west of UTC a meeting at 4:00 PM Pacific in winter was listed as
// the next day's ("Thursday 4:00 PM" for a Wednesday meeting), under the
// next month's heading at a month's end, with the next month in its date
// tile beside the right day. CI runs in UTC, where the two days are the
// same, so this file runs in Pacific time (the qml-test-tz line above;
// tools/ci/qml-tests.sh), and test_the_zone_is_pacific checks it took.
Item {
    id: top
    width: 420
    height: 700

    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy" }) }) }
    ChatBackend { id: chatBackend }
    Component.onCompleted: {
        Backends.core = backend
        Backends.chat = chatBackend
    }

    // Wednesday January 6, 2027, 4:00 PM Pacific, and Sunday January 31,
    // 4:00 PM: both exactly midnight UTC, of the next day.
    readonly property var wednesday: ({ id: "a", subject: "Planning", start: "2027-01-07T00:00:00Z", end: "2027-01-07T00:30:00Z" })
    readonly property var monthsEnd: ({ id: "b", subject: "Review", start: "2027-02-01T00:00:00Z", end: "2027-02-01T00:30:00Z" })

    Ost.ChannelMeetingsPane {
        id: pane
        anchors.fill: parent
    }

    TestCase {
        name: "MeetingDatesLocalDay"
        when: windowShown

        function init() {
            // Any warning but the icons' (the app's image provider isn't
            // there in a test).
            failOnWarning(/^(?![\s\S]*Invalid image provider: image:\/\/fluent)/)
            pane.meetings = [top.wednesday, top.monthsEnd]
            pane.pastCount = 2
        }

        // Each Text the list's rows show, in order.
        function shown(item, out) {
            for (let i = 0; i < item.children.length; i++) {
                const c = item.children[i]
                if (!c.visible) continue
                if (c instanceof Text && c.text) out.push(c.text)
                shown(c, out)
            }
            return out
        }
        function rowsTexts() {
            const list = pane.children.find(c => c instanceof ListView)
            verify(list, "the meetings list")
            list.forceLayout()
            return shown(list.contentItem, [])
        }

        function test_the_zone_is_pacific() {
            // 480 minutes behind UTC in January: without it this file tests nothing.
            compare(new Date(Date.UTC(2027, 0, 7)).getTimezoneOffset(), 480)
        }

        function test_the_time_text_names_the_local_weekday() {
            compare(pane.timeText(top.wednesday), "Wednesday 4:00 PM - 4:30 PM")
            compare(pane.timeText(top.monthsEnd), "Sunday 4:00 PM - 4:30 PM")
        }

        function test_both_meetings_are_under_january() {
            compare(pane.rows.filter(r => r.heading).map(r => r.heading), ["January 2027"])
        }

        function test_the_date_tiles_show_the_local_day_and_month() {
            const t = rowsTexts()
            // The tile's day, then its month, before the subject.
            const a = t.indexOf("Planning"), b = t.indexOf("Review")
            verify(a > 1 && b > 1, JSON.stringify(t))
            compare(t.slice(a - 2, a), ["6", "JAN"])
            compare(t.slice(b - 2, b), ["31", "JAN"])
            verify(t.indexOf("FEB") < 0, JSON.stringify(t))
        }

        function test_the_custom_range_is_its_own_days() {
            pane.customFrom = new Date(2027, 0, 6)
            pane.customTo = new Date(2027, 0, 31)
            compare(pane.rangeLabel(), "Jan 6, 2027 - Jan 31, 2027")
        }
    }
}
