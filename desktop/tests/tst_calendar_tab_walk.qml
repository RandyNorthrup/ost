// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost
import "../qml/section_cycle.mjs" as SectionCycle

// The calendar by Tab (TASK-1110): from the app bar through the side pane,
// the toolbar, the day header's buttons, the grid and its events, and back
// by Shift+Tab. The toolbar was in no Tab walk (F6 alone reached its Today)
// and none of its buttons answered Enter or Space. Teams 26334 has no order
// for the whole of it: Tab from its Calendar button goes round the side pane
// alone (calorder3, 2026-12-25); that gap isn't copied. The toolbar is one
// stop with the arrow keys inside it, as Teams' and Fluent's toolbars.
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 1500
    height: 900

    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }) }) }
    ChatBackend { id: chatBackend }
    SettingsBackend { id: settingsBackend }
    CalendarBackend { id: calendarBackend }
    AppHostBackend { id: appHostBackend }
    CallBackend { id: callBackend }
    Component.onCompleted: {
        Backends.core = backend
        Backends.chat = chatBackend
        Backends.calendar = calendarBackend
        Backends.call = callBackend
        Backends.settings = settingsBackend
    }

    // Stand-ins for the window before the calendar: Tab past the calendar's
    // last stop comes round to the first.
    Rectangle { id: search; width: 100; height: 20; activeFocusOnTab: true; Accessible.name: "Search" }
    Rectangle { id: rail; y: 30; width: 60; height: 20; activeFocusOnTab: true; Accessible.name: "Calendar app" }
    property Item cal: null

    TestCase {
        name: "CalendarTabWalk"
        when: windowShown

        function init() {
            failOnWarning(/TypeError|ReferenceError|Unable to assign|Cannot assign|is not a function|Cannot set activeFocusOnTab/)
            fresh(root.cal || make(1400))
        }
        // A week of its own, never the real one: the range's name takes its
        // room in the toolbar, and a long one ("September 28 – October 2,
        // 2026") with a wide font puts Filter into "More options".
        readonly property date week: new Date(2026, 4, 11)
        // (One view for the tests that leave it as it was: a calendar takes
        // seconds to make on a busy machine.)
        function fresh(v) {
            root.cal = v
            v.start = v.startFor(week)
            v.selectSlots(0, 0, 0)
            rail.forceActiveFocus(Qt.TabFocusReason)
        }
        function drop() { root.cal.destroy(); root.cal = null }
        function make(w) {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/CalendarView.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const v = c.createObject(root, { x: 80, width: w, height: 880, events: [] })
            verify(v)
            v.start = v.startFor(week)
            // Two events and the forecast of two days, all after the
            // selected time: the first day's first hour.
            const at = (day, h) => { const d = v.dayAt(day); d.setHours(h, 0, 0, 0); return d.toISOString() }
            v.events = [{ id: "e1", subject: "Plan", start_utc: at(1, 9), end_utc: at(1, 10), is_organizer: true, attendees: [] },
                        { id: "e2", subject: "Review", start_utc: at(3, 13), end_utc: at(3, 14), is_organizer: true, attendees: [] }]
            v.weather = { days: [0, 2].map(i => ({ date: theme.fmtDate(v.dayAt(i), "yyyy-MM-dd"), cap: "Cloudy", hi: 56, lo: 40, precip: 10 })) }
            waitForRendering(v)
            return v
        }

        // The regions in Tab's order: a name, and whether the focused item is
        // in it. (Another part of the window: its line here, in its place.)
        readonly property var regions: [
            { name: "search", has: f => SectionCycle.within(f, search) },
            { name: "app bar", has: f => SectionCycle.within(f, rail) },
            { name: "side pane", has: f => SectionCycle.within(f, root.cal.sections()[0][0]) },
            { name: "toolbar", has: f => SectionCycle.within(f, root.cal.sections()[1][0]) },
            { name: "day header", has: f => inGrid(f) && !/^(grid|tile) /.test(root.cal.focusForTest()) },
            { name: "grid", has: f => inGrid(f) && root.cal.focusForTest().startsWith("grid ") },
            { name: "events", has: f => inGrid(f) && root.cal.focusForTest().startsWith("tile ") }
        ]
        function inGrid(f) { return SectionCycle.within(f, root.cal.sections()[2][0]) }
        function focused() { return root.Window.activeFocusItem }
        function region() {
            const f = focused(), r = regions.find(r => r.has(f))
            return r ? r.name : "nowhere: " + f
        }
        function stopName() { const f = focused(); return f ? String(f.Accessible.name) : "" }
        /// The stops `key` goes through from here until it is back in
        /// `last`: [{region, name}], each with a name.
        function walk(key, mods, last) {
            const out = []
            for (let i = 0; i < 60; i++) {
                keyClick(key, mods)
                const r = region()
                if (r === last) return out
                verify(stopName() !== "", "stop " + (i + 1) + " (" + r + ") has a name")
                out.push({ region: r, name: stopName() })
            }
            fail("60 stops and never in " + last + ": " + out.map(s => s.region + " " + s.name).join(", "))
            return out
        }
        /// The regions walked through, each once per visit, in order.
        function order(stops) {
            return stops.map(s => s.region).filter((r, i, all) => i === 0 || r !== all[i - 1])
        }
        function inRegion(stops, name) { return stops.filter(s => s.region === name).map(s => s.name) }

        function test_tab_goes_through_every_region_in_order() {
            drop()
            fresh(make(1400))
            const stops = walk(Qt.Key_Tab, Qt.NoModifier, "search")
            compare(order(stops), regions.map(r => r.name).slice(2))
            compare(inRegion(stops, "side pane")[0], "Date selector")
            compare(inRegion(stops, "toolbar"), ["Go to today"], "the toolbar is one stop")
            compare(inRegion(stops, "day header").length, 2, "the two days' weather")
            compare(inRegion(stops, "grid").length, 1)
            const events = inRegion(stops, "events")
            compare(events.length, 2)
            verify(events[0].includes("Plan") && events[1].includes("Review"), events.join(" | "))
        }

        function test_shift_tab_goes_back_through_the_same_stops() {
            const there = walk(Qt.Key_Tab, Qt.NoModifier, "search")
            // (From the last event: Tab again, without the step out.)
            rail.forceActiveFocus(Qt.TabFocusReason)
            for (let i = 0; i < there.length; i++) keyClick(Qt.Key_Tab)
            compare(region(), "events")
            const back = walk(Qt.Key_Backtab, Qt.ShiftModifier, "app bar")
            compare(back.map(s => s.region + " " + s.name), there.slice(0, -1).reverse().map(s => s.region + " " + s.name))
        }

        // The toolbar's buttons left to right, by the arrow keys; Home and
        // End; it stops at either end. Each shows Fluent's outline.
        function outlined() {
            for (const c of focused().children)
                if (c.visible && c.border && c.border.width === 2 && c.color.a === 0) return true
            return false
        }
        function test_the_arrows_go_through_the_toolbar() {
            root.cal.enterToolbar()
            keyClick(Qt.Key_Home)
            const names = [stopName()], xs = [focused().mapToItem(root.cal, 0, 0).x]
            for (let i = 0; i < 20; i++) {
                verify(outlined(), names[names.length - 1] + " shows the outline")
                const was = focused()
                keyClick(Qt.Key_Right)
                if (focused() === was) break
                names.push(stopName()); xs.push(focused().mapToItem(root.cal, 0, 0).x)
            }
            compare(names.slice(0, 4), ["Hide navigation pane", "Go to today", "Go to previous week", "Go to next week"])
            compare(names.slice(-6), ["Apply or remove calendar event filters.", "More options", "Start an instant Teams meeting.", "More meet now options", "Create a new event.", "More new options"])
            compare(names.length, 12)
            compare(xs, xs.slice().sort((a, b) => a - b), "left to right")
            const last = stopName()
            keyClick(Qt.Key_Home)
            compare(stopName(), names[0])
            keyClick(Qt.Key_Left)
            compare(stopName(), names[0], "stops at the start")
            keyClick(Qt.Key_End)
            compare(stopName(), last)
        }

        // Tab back in comes to the button the arrows left.
        function test_tab_comes_back_to_the_button_left() {
            root.cal.enterToolbar()
            keyClick(Qt.Key_Home); keyClick(Qt.Key_Right); keyClick(Qt.Key_Right)
            compare(stopName(), "Go to previous week")
            keyClick(Qt.Key_Tab)
            compare(region(), "day header")
            keyClick(Qt.Key_Backtab, Qt.ShiftModifier)
            compare(stopName(), "Go to previous week")
        }

        function test_enter_and_space_press() {
            const day = () => theme.fmtDate(root.cal.start, "yyyy-MM-dd")
            const plus = n => { const d = new Date(root.cal.start); d.setDate(d.getDate() + n); return theme.fmtDate(d, "yyyy-MM-dd") }
            root.cal.enterToolbar()
            keyClick(Qt.Key_Home); keyClick(Qt.Key_Right); keyClick(Qt.Key_Right); keyClick(Qt.Key_Right)
            compare(stopName(), "Go to next week")
            for (const k of [Qt.Key_Return, Qt.Key_Enter, Qt.Key_Space]) {
                const next = plus(7)
                keyClick(k)
                compare(day(), next, "a week on")
                compare(stopName(), "Go to next week", "the keyboard stays on it")
            }
        }

        // A button with a menu opens it, with the keyboard in it; Escape
        // gives the keyboard back to the button.
        function test_a_menu_button_opens_and_gets_the_keyboard_back() {
            root.cal.enterToolbar()
            keyClick(Qt.Key_End)
            compare(stopName(), "More new options")
            keyClick(Qt.Key_Return)
            tryVerify(() => SectionCycle.inPopup(focused()), 2000, "the menu has the keyboard")
            keyClick(Qt.Key_Escape)
            tryCompare(this, "menuGone", true, 2000)
            compare(stopName(), "More new options")
        }
        readonly property bool menuGone: !SectionCycle.inPopup(root.Window.activeFocusItem)

        // Narrow, the toolbar's items go into "More options": they are no
        // stops, and Tab lands on one that shows.
        function test_a_narrow_toolbar_stops_on_what_shows() {
            drop()
            fresh(make(420))
            const s = root.cal.sections()
            const bar = s.find(x => x[1] === root.cal.enterToolbar)[0]
            root.cal.enterToolbar()
            const seen = []
            keyClick(Qt.Key_Home)
            for (let i = 0; i < 20; i++) {
                const f = focused()
                verify(SectionCycle.within(f, bar) && f !== bar && f.visible, "on a shown button: " + f)
                if (seen.includes(stopName())) break
                seen.push(stopName())
                keyClick(Qt.Key_Right)
            }
            verify(seen.length < 12 && seen.includes("More options"), seen.join(" | "))
            drop()
        }

        // Split view: each calendar's Close is a stop of the day header.
        function test_split_views_close_is_a_stop() {
            drop()
            fresh(make(1400))
            root.cal.calendarList = [{ id: "c1", name: "Calendar", is_default: true }, { id: "c2", name: "Team", color: "" }]
            root.cal.otherSelected = ["c2"]
            root.cal.splitView = true
            tryVerify(() => root.cal.splitActive, 2000)
            waitForRendering(root.cal)
            root.cal.enterToolbar()
            keyClick(Qt.Key_Tab)
            compare(region(), "day header")
            compare(stopName(), "Close Calendar")
            verify(outlined())
            keyClick(Qt.Key_Tab)
            compare(stopName(), "Close Team")
            keyClick(Qt.Key_Space)
            compare(root.cal.otherSelected.length, 0, "Space closes it")
            tryVerify(() => region() === "grid", 2000, "and the grid has the keyboard, not nothing")
            drop()
        }
    }
}
