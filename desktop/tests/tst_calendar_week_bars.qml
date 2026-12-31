// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The all-day strip's bars (TASK-0800) as Teams 26334 draws them (measured
// 2026-12-31, the weeks of January 10 and 17, 2027): an event that runs past
// the days shown reaches their end and says its last day there, one that
// began before them says its first day at the start. Offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 1516
    height: 796

    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", longDate: "dddd, MMMM d, yyyy" }) }) }
    Ost.Theme { id: theme }

    Component.onCompleted: Backends.core = backend

    Ost.CalendarView {
        id: view
        anchors.fill: parent
    }

    TestCase {
        name: "CalendarWeekBars"
        when: windowShown

        function local(y, m, d, h) { return new Date(y, m - 1, d, h || 0).toISOString() }
        readonly property var events: [
            { id: "allday", subject: "Offsite", is_all_day: true, start_utc: "2027-01-14T00:00:00Z", end_utc: "2027-01-20T00:00:00Z", show_as: "free", is_organizer: true },
            { id: "trip", subject: "A trip with a title that is far too long for the room it has in the week it starts in", start_utc: local(2027, 1, 15, 16), end_utc: local(2027, 1, 18, 10), show_as: "busy", is_organizer: true },
            { id: "inside", subject: "Course", is_all_day: true, start_utc: "2027-01-12T00:00:00Z", end_utc: "2027-01-14T00:00:00Z", show_as: "busy", is_organizer: true }
        ]

        function show(name, day, list) {
            view.weekStart = 0
            view.events = list || events
            view.view = name
            view.start = day
            waitForRendering(view)
        }
        function find(item, test, out) {
            if (!item || item.visible === false) return out
            if (test(item)) out.push(item)
            for (let i = 0; i < item.children.length; i++) find(item.children[i], test, out)
            return out
        }
        function bar(id) {
            const all = find(view, it => it.modelData && it.modelData.row !== undefined && it.modelData.c0 !== undefined && it.ev && it.ev.id === id, [])
            compare(all.length, 1, "one bar for " + id)
            return all[0]
        }
        /// The bar's texts and glyphs by their places in it.
        function parts(b) {
            const out = {}
            for (const it of find(b, x => (x.text !== undefined && x.font !== undefined && !!x.text) || (typeof x.name === "string" && x.name.indexOf("chevron") === 0), []))
                out[it.text || it.name] = it.mapToItem(b, 0, 0).x
            return out
        }
        function item(b, text) { return find(b, x => x.text === text || x.name === text, [])[0] }

        function test_a_bar_past_the_last_day_ends_in_its_last_day() {
            show("week", new Date(2027, 0, 10))
            const right = view.colX(6) + view.colW(6)
            for (const row of [{ id: "allday", day: "Jan 19", col: 4 }, { id: "trip", day: "Jan 18", col: 5 }]) {
                const b = bar(row.id), p = parts(b)
                fuzzyCompare(b.x, view.colX(row.col) + 3, 0.01, row.id + ": 3 in from its first day")
                fuzzyCompare(b.x + b.width, right, 0.01, row.id + ": to the end of the last day")
                compare(b.height, 18)
                fuzzyCompare(p["chevron-right-12"], b.width - 20, 0.01, row.id + ": the chevron, 8 from the end")
                const date = item(b, row.day)
                verify(date, row.id + " says " + row.day)
                fuzzyCompare(p[row.day] + date.width, p["chevron-right-12"], 0.01, "the day just before it")
                compare([date.font.pixelSize, date.font.weight, date.leftPadding, date.color], [11, Font.Normal, 4, view.textOf(b.ev)])
                compare(Object.keys(p).filter(k => k === "chevron-left-12"), [], "no start")
            }
        }

        function test_a_bar_begun_before_the_first_day_starts_with_its_first_day() {
            show("week", new Date(2027, 0, 17))
            for (const row of [{ id: "allday", day: "Jan 14", col: 2 }, { id: "trip", day: "Jan 15", col: 1 }]) {
                const b = bar(row.id), p = parts(b)
                fuzzyCompare(b.x, view.colX(0) + 3, 0.01)
                fuzzyCompare(b.x + b.width, view.colX(row.col) + view.colW(row.col) - 12, 0.01, row.id + ": 12 clear of its last day's end")
                fuzzyCompare(p["chevron-left-12"], 9, 0.01)
                fuzzyCompare(p[row.day], 21, 0.01, "the day just after it")
                compare(item(b, row.day).leftPadding, 4)
                compare(Object.keys(p).filter(k => k === "chevron-right-12"), [], "no end")
            }
        }

        // The title: centred in what the days leave (9 and 4 in), at its start
        // and clipped, not elided, when it's too long.
        function test_the_title_has_the_room_between() {
            show("week", new Date(2027, 0, 10))
            let b = bar("allday"), p = parts(b), title = item(b, "Offsite")
            fuzzyCompare(p["Offsite"] + title.width / 2, (9 + p["Jan 19"]) / 2, 0.6, "centred before the day")
            b = bar("inside"); p = parts(b); title = item(b, "Course")
            fuzzyCompare(p["Course"] + title.width / 2, (9 + b.width - 4) / 2, 0.6, "centred in a bar of its own days")
            compare(Object.keys(p), ["Course"], "which says no day")
            fuzzyCompare(b.x + b.width, view.colX(3) + view.colW(3) - 12, 0.01)
            b = bar("trip"); p = parts(b); title = item(b, events[1].subject)
            compare(p[events[1].subject], 9, "a long one from the start")
            compare([title.elide, title.truncated], [Text.ElideNone, false])
            verify(title.width > title.parent.parent.width, "longer than its room")
            verify(title.parent.parent.clip)
            fuzzyCompare(title.parent.parent.width, p["Jan 18"] - 9, 0.01, "clipped where the day begins")
        }

        // Work week and Day show fewer days, by the same rule; both ends when
        // it runs on both ways.
        function test_other_views() {
            show("workweek", new Date(2027, 0, 11))
            compare(Object.keys(parts(bar("trip"))).filter(k => /^(Jan|chev)/.test(k)).sort(), ["Jan 18", "chevron-right-12"], "Friday, on over the weekend")
            show("day", new Date(2027, 0, 16))
            const p = parts(bar("allday"))
            compare(Object.keys(p).filter(k => /^(Jan|chev)/.test(k)).sort(), ["Jan 14", "Jan 19", "chevron-left-12", "chevron-right-12"], "Saturday alone")
        }

        // An event over at midnight has the day before as its last.
        function test_midnight_is_the_day_before() {
            show("week", new Date(2027, 0, 10), [
                { id: "a", subject: "To Sunday 0:00", start_utc: local(2027, 1, 15, 16), end_utc: local(2027, 1, 17), show_as: "busy", is_organizer: true },
                { id: "b", subject: "From Sunday 0:00", start_utc: local(2027, 1, 10), end_utc: local(2027, 1, 12, 9), show_as: "busy", is_organizer: true }
            ])
            compare(Object.keys(parts(bar("a"))), ["To Sunday 0:00"])
            compare(Object.keys(parts(bar("b"))), ["From Sunday 0:00"])
        }

        // OST's own: too narrow for both days and 40 px of the title, a bar
        // has the title alone.
        function test_a_narrow_bar_keeps_its_title() {
            show("week", new Date(2027, 0, 10), [events[1]])
            const b = bar("trip")
            verify(item(b, "Jan 18"))
            const was = root.width
            root.width = 560
            show("workweek", new Date(2027, 0, 11), [events[1]])
            const n = bar("trip"), end = item(n, "Jan 18")
            verify(n.width < 13 + 50 + 40, "narrow: " + n.width)
            verify(!end, "no day")
            verify(item(n, events[1].subject).parent.parent.width > 0)
            root.width = was
        }

        // The show-as bar: 6 wide, its 1 px edge the full colour.
        function test_the_show_as_bar() {
            show("week", new Date(2027, 0, 10))
            const edge = id => find(bar(id), x => x.barColor !== undefined, [])[0]
            compare(edge("trip").width, 6)
            const fill = it => find(it, x => x.border !== undefined && x.radius === 4, [])[0]
            compare(fill(edge("trip")).border.width, 1)
            compare(fill(edge("trip")).border.color.a, 1)
            compare(fill(edge("trip")).color, view.barOf(events[1]))
            compare(fill(edge("allday")).color, view.calDay, "free: the day's colour")
            compare(fill(edge("allday")).border.color, view.barOf(events[0]))
        }

        // Its name, as Teams': the title, all day or its times, both days.
        function test_the_name() {
            show("week", new Date(2027, 0, 10))
            compare(bar("allday").Accessible.name, "Offsite, all day event, Thursday, January 14, 2027 to Tuesday, January 19, 2027, Free")
            compare(bar("trip").Accessible.name.slice(events[1].subject.length), ", 4:00 PM Friday, January 15, 2027 to 10:00 AM Monday, January 18, 2027, Busy")
            compare(bar("inside").Accessible.name, "Course, all day event, Tuesday, January 12, 2027 to Wednesday, January 13, 2027, Busy")
            compare(view.barName({ subject: "", is_all_day: true, start_utc: "2027-01-12T00:00:00Z", end_utc: "2027-01-13T00:00:00Z", show_as: "oof" }),
                    "Event, all day event, Tuesday, January 12, 2027, Out of office")
            compare(view.tileName({ subject: "Call", start_utc: local(2027, 1, 12, 9), end_utc: local(2027, 1, 12, 10), show_as: "busy" }),
                    "Call, 9:00 AM to 10:00 AM, Tuesday, January 12, 2027, Busy", "a tile's name is as it was")
        }
    }
}
