// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Join inside a meeting's tile (TASK-1207 #3): one click on Join joins the
// meeting and does nothing else; the tile's own tap used to open its card
// too. A click elsewhere on the tile still opens the card, and a press on
// Join that becomes a drag still moves the calendar, as on the tile.
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1500
    height: 900

    Ost.Theme { id: theme }
    Backend { id: backend }
    Component.onCompleted: Backends.core = backend
    CalendarBackend { id: calendarBackend }
    CallBackend { id: callBackend }
    property Item cal: null

    TestCase {
        name: "NestedTapsJoins"
        when: windowShown

        function find(item, pred) {
            if (!item) return null
            if (pred(item)) return item
            for (let i = 0; i < item.children.length; ++i) {
                const f = find(item.children[i], pred)
                if (f) return f
            }
            return null
        }
        function details() { for (const o of top.cal.data) if (o && o.keepOnMasking !== undefined) return o; return null }
        function make() {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/CalendarView.qml"))
            compare(c.status, Component.Ready, c.errorString())
            // A Monday at 10:00 (the default work week shows it), the
            // meeting started a minute before: joinable. A past one: in
            // the real today's week the view scrolls to the real time,
            // whatever `now` it's given (TASK-1363).
            const mon = new Date(2026, 11, 14)
            const at = new Date(2026, 11, 14, 10, 0)
            const ev = { id: "e1", subject: "Standup", organizer: "Ada", start_utc: new Date(at.getTime() - 60000).toISOString(),
                         end_utc: new Date(at.getTime() + 3600000).toISOString(), join_url: "https://teams.microsoft.com/l/meetup-join/x", is_online_meeting: true }
            top.cal = createTemporaryObject(c, top, { width: 1500, height: 900, start: mon, now: at, events: [ev] })
            verify(top.cal)
            return top.cal
        }
        function joinButton(cal) {
            let j = null
            tryVerify(() => !!(j = find(cal, i => i.visible && i.iconOnly !== undefined && i.live !== undefined)), 3000, "the tile's Join")
            return j
        }

        function test_join_on_a_tile_joins_only() {
            const cal = make()
            const spy = createTemporaryObject(spyComponent, top, { target: cal })
            const j = joinButton(cal)
            mouseClick(j, j.width / 2, j.height / 2)
            compare(spy.count, 1, "joined once")
            wait(300)
            verify(!details().visible, "the tile's card stays closed")
        }
        function test_a_press_on_join_that_drags_moves_the_tile() {
            const cal = make()
            const spy = createTemporaryObject(spyComponent, top, { target: cal })
            const j = joinButton(cal)
            const p = j.mapToItem(top, j.width / 2, j.height / 2)
            mousePress(top, p.x, p.y)
            for (let dy = 8; dy <= 96; dy += 8) mouseMove(top, p.x, p.y + dy, 16)
            verify(cal.dragging !== null, "the tile is being moved")
            mouseRelease(top, p.x, p.y + 96)
            compare(spy.count, 0, "not joined")
        }
        function test_the_tile_elsewhere_opens_its_card() {
            const cal = make()
            const j = joinButton(cal)
            const tile = j.parent
            mouseClick(tile, 8, tile.height - 6)
            tryVerify(() => details().visible, 2000, "the card opens")
        }
    }
    Component { id: spyComponent; SignalSpy { signalName: "joinMeeting" } }
    Component { id: anySpy; SignalSpy {} }
    // A meeting scheduled in a chat (its card in the conversation).
    Ost.ScheduledMeetingCard {
        id: scheduled
        x: 20; y: 20; width: 420
        meeting: ({ title: "Design review", start: new Date(2026, 11, 14, 10, 0).toISOString() })
    }

    // A channel's Calendar tab, on a Monday with a meeting going on (at
    // 1:00, near the top of the hours: in the window without scrolling).
    Component {
        id: channelTabComponent
        Ost.ChannelCalendarTab {
            width: 1400; height: 800
            teamId: "t1"; channelId: "19:general@thread.tacv2"
            anchor: new Date(2026, 11, 14)
            now: new Date(2026, 11, 14, 1, 0)
        }
    }
    TestCase {
        name: "NestedTapsJoinsChannel"
        when: windowShown

        function find(item, pred) {
            if (!item) return null
            if (pred(item)) return item
            for (const k of item.children) { const f = find(k, pred); if (f) return f }
            return null
        }
        function test_join_on_a_channel_calendar_tile_joins_only() {
            const tab = createTemporaryObject(channelTabComponent, top)
            verify(tab)
            tab.meetings = [{ id: "m1", title: "Sprint review", start: new Date(2026, 11, 14, 0, 59).toISOString(), end: new Date(2026, 11, 14, 2, 0).toISOString(),
                              join_url: "https://teams.microsoft.com/l/meetup-join/y" }]
            const joins = createTemporaryObject(anySpy, top, { target: tab, signalName: "joinMeeting" })
            const opens = createTemporaryObject(anySpy, top, { target: tab, signalName: "openMeeting" })
            let t = null
            tryVerify(() => !!(t = find(tab, i => i.visible && i.text === "Join")), 3000, "the tile's Join")
            const j = t.parent
            mouseClick(j, j.width / 2, j.height / 2)
            compare(joins.count, 1, "joined once")
            compare(opens.count, 0, "the meeting doesn't open too")
            wait(450)
            const tile = j.parent
            mouseClick(tile, 10, tile.height - 6)
            compare(opens.count, 1, "elsewhere on the tile opens the meeting")
        }
    }

    TestCase {
        name: "NestedTapsJoinsScheduled"
        when: windowShown

        function button(name) {
            function f(item) {
                if (item.visible && item.Accessible.role === Accessible.Button && item.Accessible.name === name) return item
                for (const k of item.children) { const r = f(k); if (r) return r }
                return null
            }
            return f(scheduled)
        }
        function test_join_on_a_scheduled_card_joins_only() {
            const joins = createTemporaryObject(anySpy, top, { target: scheduled, signalName: "join" })
            const opens = createTemporaryObject(anySpy, top, { target: scheduled, signalName: "openDetails" })
            mouseMove(scheduled, scheduled.width / 2, 10)
            let j = null
            tryVerify(() => !!(j = button("Join meeting")), 2000, "Join shown")
            mouseClick(j, j.width / 2, j.height / 2)
            compare(joins.count, 1, "joined once")
            compare(opens.count, 0, "the details stay closed")
            wait(450)
            mouseClick(scheduled, 10, scheduled.height - 6)
            compare(opens.count, 1, "elsewhere on the card opens the details")
            compare(joins.count, 1)
        }
    }
}
