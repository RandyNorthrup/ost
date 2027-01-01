// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import com.ost.desktop
import "../qml" as Ost

// A channel's calendar tab by keyboard (ChannelCalendarTab.qml, TASK-0857):
// the bar's two sides are a Tab stop each; the meetings are one, the arrows
// through the day's and the days', Enter or Space opening one, its Join the
// next stop; the meetings made anew keep the keyboard's, or the one in its
// place. Real key events, offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1100
    height: 500

    Ost.Theme { id: theme }
    // (Theme reads the regional formats from it.)
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }) }) }
    ChatBackend { id: chatBackend }
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend; made.active = true }

    Rectangle { id: before; objectName: "before"; y: 470; width: 20; height: 20; activeFocusOnTab: true }
    Loader {
        id: made
        active: false
        width: 1080; height: 460
        sourceComponent: Ost.ChannelCalendarTab {
            teamId: "team"; channelId: "ch"
            onOpenMeeting: m => t.asked.push("open " + m.id)
            onJoinMeeting: m => t.asked.push("join " + m.id)
            onAddEvent: t.asked.push("add")
        }
    }
    Rectangle { id: after; objectName: "after"; x: 40; y: 470; width: 20; height: 20; activeFocusOnTab: true }

    KeyTestCase {
        id: t
        name: "ChannelCalendarTabKeys"
        scene: top
        readonly property Ost.ChannelCalendarTab v: made.item as Ost.ChannelCalendarTab
        property var asked: []
        // A week in the middle of a month, its Wednesday at noon.
        readonly property date noon: new Date(2026, 10, 18, 12, 0)

        function meeting(id, day, hour, more) {
            return Object.assign({ id: id, subject: id, start: new Date(2026, 10, day, hour, 0).toISOString(), end: new Date(2026, 10, day, hour + 1, 0).toISOString(),
                                   location: "", organizer_name: "", join_url: "", cancelled: false }, more)
        }
        function answer(meetings) {
            chatBackend.channelActionResult = JSON.stringify({ op: "channel-meetings", channel: "ch", ok: true, data: { gen: v.generation, pane: v.instanceKey, meetings: meetings } })
        }
        readonly property var week: [meeting("mon-late", 16, 20), meeting("wed-early", 18, 9), meeting("wed-now", 18, 12, { join_url: "https://example.com/join" }),
                                     meeting("wed-late", 18, 15), meeting("fri", 20, 13)]
        function init() {
            guard()
            made.active = false
            made.active = true
            v.now = noon
            v.anchor = noon
            answer(week)
            compare(v.order.length, 5)
            waitForRendering(v)
            asked = []
            before.forceActiveFocus()
        }
        /// On the meeting `id`, outlined and in sight.
        function at(id, why) {
            tryVerify(() => focusName().indexOf(id + ", ") === 0, 1000, (why ? why + ": " : "") + "on " + id)
            verify(outline(focused()).visible, id + " shows the outline")
            const y = focused().mapToItem(v, 0, 0).y
            verify(y >= 100 && y + focused().height <= v.height, id + " in sight: " + y)
        }
        /// Tab to the meetings.
        function toMeetings() {
            keyClick(Qt.Key_Tab); keyClick(Qt.Key_Tab); keyClick(Qt.Key_Tab)
            at("mon-late")
        }

        function test_the_bar() {
            tabs(["Today"])
            keyClick(Qt.Key_Right)
            on("Previous week")
            const day = v.anchor.getDate()
            keyClick(Qt.Key_Return)
            compare(v.anchor.getDate(), day - 7, "one week")
            on("Previous week")
            keyClick(Qt.Key_Right)
            on("Next week")
            keyClick(Qt.Key_Space)
            compare(v.anchor.getDate(), day)
            keyClick(Qt.Key_Right)
            on("November 2026")
            keyClick(Qt.Key_Return)
            onStop("August 2026", "its menu")
            keyClick(Qt.Key_Escape)
            on("November 2026")
            tabs(["Add new event"])
            keyClick(Qt.Key_Enter)
            compare(asked, ["add"])
            keyClick(Qt.Key_Right)
            on("Work week")
            keyClick(Qt.Key_Space)
            onStop("Day")
            keyClick(Qt.Key_Return)
            compare(v.view, "day")
            on("Day", "back on the button")
        }

        function test_through_the_meetings() {
            toMeetings()
            keyClick(Qt.Key_Down)
            at("mon-late", "the day's last")
            keyClick(Qt.Key_Right)
            at("wed-late", "past the empty day, the nearest in time")
            keyClick(Qt.Key_Up)
            at("wed-now")
            keyClick(Qt.Key_Right)
            at("fri")
            keyClick(Qt.Key_Right)
            at("fri", "no day further")
            keyClick(Qt.Key_Home)
            at("mon-late")
            keyClick(Qt.Key_End)
            at("fri")
            keyClick(Qt.Key_Left)
            at("wed-now")
            compare(asked, [])
            keyClick(Qt.Key_Return)
            keyClick(Qt.Key_Space)
            compare(asked, ["open wed-now", "open wed-now"], "each once")
        }

        // (Right to left the window is drawn mirrored: the next day is on the left.)
        function test_right_to_left() {
            v.rtl = true
            toMeetings()
            keyClick(Qt.Key_Left)
            at("wed-late", "Left: on to the next day")
            keyClick(Qt.Key_Left)
            at("fri")
            keyClick(Qt.Key_Right)
            at("wed-now", "Right: back a day, the nearest in time")
        }

        function test_one_stop_and_join_the_next() {
            toMeetings()
            keyClick(Qt.Key_Tab)
            onStop("after", "no Join there")
            keyClick(Qt.Key_Backtab)
            at("mon-late")
            keyClick(Qt.Key_Right)
            keyClick(Qt.Key_Up)
            at("wed-now")
            tabs(["Join"])
            keyClick(Qt.Key_Space)
            compare(asked, ["join wed-now"], "Join alone")
            keyClick(Qt.Key_Down)
            on("Join", "the arrows are the meetings'")
            keyClick(Qt.Key_Tab)
            onStop("after")
            keyClick(Qt.Key_Backtab)
            on("Join")
            v.now = new Date(2026, 10, 18, 14, 0)
            at("wed-now", "over: no Join, its meeting")
            keyClick(Qt.Key_Backtab)
            on("Add new event")
        }

        function test_made_anew_under_the_keyboard() {
            toMeetings()
            keyClick(Qt.Key_Right)
            at("wed-late")
            answer([meeting("tue", 17, 9)].concat(week))
            at("wed-late", "the same meeting")
            answer(week.filter(m => m.id !== "wed-late"))
            at("fri", "gone: the one in its place")
            answer([])
            on("Today", "none left: the bar")
            tabs(["Add new event"])
            keyClick(Qt.Key_Tab)
            onStop("after", "no meetings, no stop")
            answer(week)
            verify(after.activeFocus, "nor one that comes later")
        }

        // The week changed by the mouse, then gone elsewhere before its
        // meetings are in.
        function test_another_week_under_the_keyboard() {
            toMeetings()
            mouseClick(named(v, "Next week")[0])
            answer([meeting("next", 24, 10)])
            tryVerify(() => focusName().indexOf("next, ") === 0, 1000, "on the new week's")
            mouseClick(named(v, "Previous week")[0])
            after.forceActiveFocus()
            answer(week)
            verify(after.activeFocus, "no focus taken from elsewhere")
        }

        function test_made_anew_elsewhere() {
            answer(week.slice(1))
            verify(before.activeFocus, "a focus elsewhere stays")
            answer(week)
            toMeetings()
            keyClick(Qt.Key_Backtab)
            on("Add new event")
            answer(week.slice(1))
            on("Add new event", "the meetings left: so does the bar's")
        }

        function test_the_mouse_takes_no_focus() {
            v.now = new Date(2026, 10, 18, 11, 58)
            tryVerify(() => named(v, "Join").length === 1)
            mouseClick(named(v, "Join")[0])
            compare(asked, ["join wed-now"])
            verify(before.activeFocus)
        }
    }
}
