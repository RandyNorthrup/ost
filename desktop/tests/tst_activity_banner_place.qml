// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// An activity's banner shows its place as the feed row words it (TASK-1128):
// a Calendar update's place is Teams' <DateTimeRange> markup, which the feed
// (Theme.activityPlace) shows as "Dec 12, 7:06 AM - 7:36 AM"; the banner
// never shows the markup. Any other banner's line stays as it came.
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 400
    height: 300

    Ost.Theme { id: theme }
    // (Theme reads the regional formats from it.)
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortDate: "M/d/yyyy", longDate: "dddd, MMMM d, yyyy", shortTime: "h:mm AP", longTime: "h:mm:ss AP" }) }) }
    ChatBackend { id: chatBackend }
    SettingsBackend { id: settingsBackend }
    Component.onCompleted: {
        Backends.core = backend
        Backends.chat = chatBackend
        Backends.settings = settingsBackend
    }

    Component { id: bannersComponent; Ost.NotificationBanners { } }

    TestCase {
        name: "ActivityBannerPlace"
        when: windowShown

        readonly property string range: "<DateTimeRange><StartDateTime>2026-12-12T07:06:00Z</StartDateTime><EndDateTime>2026-12-12T07:36:00Z</EndDateTime></DateTimeRange>"

        function toast(id, subtitle) {
            return { id: id, kind: "standard", title: "Person 1 updated", subtitle: subtitle, text: "Design review",
                     view: id, senderMri: "", senderName: "Person 1", seconds: 120, silent: true }
        }

        function test_a_calendar_update_banner_words_its_time_range() {
            const b = createTemporaryObject(bannersComponent, top)
            verify(b)
            b.add(toast("activity:1", range))
            const shown = b.toasts["activity:1"].subtitle
            compare(shown, theme.activityPlace(range), "as the feed row words it")
            verify(shown.length > 0 && shown.indexOf("<") < 0 && shown.indexOf("DateTime") < 0, shown)
        }

        function test_other_banners_keep_their_line() {
            const b = createTemporaryObject(bannersComponent, top)
            verify(b)
            b.add(toast("activity:2", "Plan <v2> review"))
            compare(b.toasts["activity:2"].subtitle, "Plan <v2> review")
            // (A chat's banner is never worded as a place.)
            b.add(toast("19:chat@unq.gbl.spaces:1", range))
            compare(b.toasts["19:chat@unq.gbl.spaces:1"].subtitle, range)
        }
    }
}
