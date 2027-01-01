// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost
import "../qml/section_cycle.mjs" as SectionCycle

// A page over the calendar closes: the keyboard goes back to what the page
// was opened from (TASK-0857.02), an event or a button, else to the grid or
// the calendar. Once it stayed in the form, hidden by then, and no key did
// anything until a click or F6. Offscreen (tools/ci/qml-tests.sh).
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

    Rectangle { id: search; width: 60; height: 20; activeFocusOnTab: true; Accessible.name: "Search" }
    property Item cal: null
    property var went: []
    Connections {
        target: root.Window.window
        function onActiveFocusItemChanged() { root.went.push(root.Window.activeFocusItem) }
    }

    TestCase {
        name: "CalendarFocusBack"
        when: windowShown

        function event(id, hour) {
            return { id: id, subject: id, event_type: "singleInstance", is_organizer: true, organizer: "Test 4", organizer_address: "t4@example.com", response: "organizer",
                     start_utc: new Date(2027, 0, 12, hour).toISOString(), end_utc: new Date(2027, 0, 12, hour + 1).toISOString(), attendees: [] }
        }
        function init() {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/CalendarView.qml"))
            compare(c.status, Component.Ready, c.errorString())
            // (The week of Tuesday, 12 January 2027.)
            root.cal = createTemporaryObject(c, root, { x: 80, width: 1500, height: 880, start: new Date(2027, 0, 11), events: [event("One", 10), event("Two", 13)] })
            verify(root.cal)
        }
        function focused() { return root.Window.activeFocusItem }
        function find(it, ok) {
            if (ok(it)) return it
            for (let i = 0; i < it.children.length; i++) { const f = find(it.children[i], ok); if (f) return f }
            return null
        }
        function tile(id) { return find(root.cal, i => i.ev && i.ev.id === id && i.visible) }
        /// The page is open and has the keyboard.
        function inPage() {
            const form = root.cal.pageFormForTest()
            tryVerify(() => root.cal.formShownForTest() && SectionCycle.within(focused(), form), 3000, "the page is open, with the keyboard")
            // (Its title takes the keyboard a turn later.)
            wait(20)
            return form
        }
        function shut() { tryVerify(() => !root.cal.formShownForTest(), 3000, "the page is shut"); wait(20) }

        function test_back_to_the_event() {
            const two = tile("Two")
            two.forceActiveFocus()
            keyClick(Qt.Key_Return)
            inPage()
            keyClick(Qt.Key_Escape)
            shut()
            compare(focused(), two)
            // And the calendar's keys work at once: Tab, the event before.
            keyClick(Qt.Key_Backtab, Qt.ShiftModifier)
            compare(focused(), tile("One"))
        }

        function test_back_to_the_event_from_its_card() {
            const two = tile("Two")
            two.forceActiveFocus()
            root.cal.peek(two.ev, two)
            const card = root.cal.detailsForTest
            tryVerify(() => card.opened, 3000, "the card is open")
            find(card.contentItem, i => i.icon === "arrow-maximize-20").clicked()
            inPage()
            keyClick(Qt.Key_Escape)
            shut()
            compare(focused(), two)
        }

        // The events are read again while the page is open: other tiles.
        function test_back_to_the_events_new_tile() {
            const old = tile("Two")
            old.forceActiveFocus()
            keyClick(Qt.Key_Return)
            const form = inPage()
            root.cal.events = [event("Two", 14), event("Three", 9)]
            wait(20)
            form.requestClose()
            shut()
            compare(focused(), tile("Two"))
            compare(focused().ev.start_utc, event("Two", 14).start_utc)
        }

        function test_an_event_gone_meanwhile_leaves_the_grid() {
            tile("Two").forceActiveFocus()
            keyClick(Qt.Key_Return)
            const form = inPage()
            root.cal.events = [event("One", 10)]
            wait(20)
            form.requestClose()
            shut()
            verify(root.cal.focusForTest().startsWith("grid"), root.cal.focusForTest())
        }

        function test_back_to_the_toolbar() {
            root.cal.enterToolbar()
            const button = focused()
            root.cal.openForm(null, [], null)
            const form = inPage()
            form.requestClose()
            shut()
            compare(focused(), button)
        }

        // The button it was opened from is off by now: the grid.
        function test_a_button_turned_off_meanwhile_leaves_the_grid() {
            root.cal.enterToolbar()
            const button = focused()
            root.cal.openForm(null, [], null)
            const form = inPage()
            button.enabled = false
            form.requestClose()
            shut()
            verify(root.cal.focusForTest().startsWith("grid"), root.cal.focusForTest())
        }

        // (The month's events take no focus yet: the calendar has the
        // keyboard, so its keys work.)
        function test_the_month_leaves_the_calendar() {
            search.forceActiveFocus()
            root.cal.view = "month"
            root.cal.openForm(null, [], null)
            const form = inPage()
            form.requestClose()
            shut()
            compare(focused(), root.cal)
        }

        // Opened with the keyboard elsewhere (a chat's Schedule meeting).
        function test_opened_from_outside_the_calendar_leaves_the_grid() {
            search.forceActiveFocus()
            root.cal.openForm(null, [], null)
            const form = inPage()
            form.requestClose()
            shut()
            verify(root.cal.focusForTest().startsWith("grid"), root.cal.focusForTest())
        }

        // The page shuts by itself (its save came through) while the
        // keyboard is somewhere else: it stays there.
        function test_the_keyboard_elsewhere_stays_there() {
            tile("Two").forceActiveFocus()
            keyClick(Qt.Key_Return)
            inPage()
            search.forceActiveFocus()
            root.cal.closeForm()
            shut()
            compare(focused(), search)
        }

        // Discarded for another page: that one has the keyboard. (In the
        // month too: there the way back would be the calendar itself, and
        // that isn't off while a page is open.)
        function test_another_page_at_once_keeps_the_keyboard_data() { return [{ tag: "week" }, { tag: "month" }] }
        function test_another_page_at_once_keeps_the_keyboard(d) {
            if (d.tag === "month") { search.forceActiveFocus(); root.cal.view = "month" } else tile("Two").forceActiveFocus()
            root.cal.openPage(event("Two", 13), "")
            const form = inPage()
            form.typeTitleForTest("Two, changed")
            root.cal.openPage(event("One", 10), "")
            tryVerify(() => form.discardShownForTest(), 3000)
            root.went = []
            form.discardOkForTest()
            tryCompare(form.event, "id", "One", 3000)
            inPage()
            verify(!root.went.includes(root.cal), "not through the calendar on the way (a screen reader would say it)")
            verify(SectionCycle.within(focused(), form), "the new page has it: " + focused())
        }
    }
}
