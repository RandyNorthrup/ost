// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Tab and Shift+Tab on Outlook's event page (TASK-1347): from the title,
// where the page opens, through the page's own stops, round and round, and
// from the app bar into the page; never to the calendar behind it. (Once
// the form's handlers kept both keys and did nothing with them, as the page
// had no order of its own.) In the calendar, as in the app; offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 1584
    height: 900

    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", longDate: "dddd, MMMM d, yyyy" }) }) }
    Component.onCompleted: Backends.core = backend
    ChatBackend { id: chatBackend }
    SettingsBackend { id: settingsBackend }
    CalendarBackend { id: calendarBackend }
    AppHostBackend { id: appHostBackend }

    // The app bar's part.
    Rectangle { id: rail; width: 60; height: 20; activeFocusOnTab: true; Accessible.name: "Activity" }
    property Item cal: null
    // What the page passes on.
    property var passed: []
    Item {
        id: around
        x: 80; width: 1504; height: 900
        Keys.onPressed: e => { if (e.key !== Qt.Key_Control && e.key !== Qt.Key_Shift) root.passed = root.passed.concat([e.key]) }
    }

    TestCase {
        name: "OutlookPageTab"
        when: windowShown

        function init() {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/CalendarView.qml"))
            compare(c.status, Component.Ready, c.errorString())
            root.cal = createTemporaryObject(c, around, { width: 1504, height: 900, events: [] })
            verify(root.cal)
        }

        function focused() { return root.Window.activeFocusItem }
        function name() { return focused() ? String(focused().Accessible.name) : "nothing" }
        function open(kind) {
            const mine = kind === "own"
            root.cal.openPage({
                id: "AAMkTab=", subject: "Plan", event_type: "singleInstance", is_organizer: mine,
                organizer: "Test 4", organizer_address: "t4@example.com", response: mine ? "organizer" : "notResponded",
                response_requested: true, start_utc: "2027-01-12T18:00:00Z", end_utc: "2027-01-12T18:30:00Z", attendees: []
            }, "")
            const form = root.cal.pageFormForTest()
            tryVerify(() => form.outlookPage && root.cal.formShownForTest(), 3000, "Outlook's page is open")
            return form
        }
        // The names of the stops `n` Tabs reach.
        function walk(mods, n) {
            const out = []
            for (let i = 0; i < n; i++) { keyClick(Qt.Key_Tab, mods); out.push(name()) }
            return out
        }

        readonly property var stops: ["Add title", "Invite required attendees", "Add location", "Type details for this new meeting"]

        // (In the description Tab types a tab, as in Teams' own form.)
        function test_tab_goes_on_from_the_title() {
            open("own")
            tryVerify(() => name() === "Add title", 3000, "the page opens on the title")
            compare(walk(Qt.NoModifier, 3), stops.slice(1))
        }

        function test_shift_tab_goes_round_the_page() {
            open("own")
            tryVerify(() => name() === "Add title", 3000, "the page opens on the title")
            compare(walk(Qt.ShiftModifier, 6), ["Tracking, Visible", stops[3], stops[2], stops[1], stops[0], "Tracking, Visible"])
            compare(walk(Qt.NoModifier, 1), ["Add title"], "and Tab from the last stop to the first")
        }

        // An invitation has one stop yet: it keeps the keyboard.
        function test_tab_stays_on_an_invitations_page() {
            const form = open("invitation")
            tryVerify(() => focused() === form, 3000, "the page has the keyboard")
            compare(walk(Qt.NoModifier, 2), ["Tracking, Visible", "Tracking, Visible"])
            compare(walk(Qt.ShiftModifier, 2), ["Tracking, Visible", "Tracking, Visible"])
        }

        function test_tab_from_the_app_bar_goes_into_the_page_data() {
            return [
                { tag: "Tab", mods: Qt.NoModifier, first: "Add title" },
                { tag: "Shift+Tab", mods: Qt.ShiftModifier, first: "Tracking, Visible" }
            ]
        }
        function test_tab_from_the_app_bar_goes_into_the_page(d) {
            open("own")
            tryVerify(() => name() === "Add title", 3000)
            rail.forceActiveFocus()
            compare(walk(d.mods, 1), [d.first])
        }

        // Ctrl+Tab isn't the page's: what lies around it gets the key.
        function test_the_page_passes_ctrl_tab_on() {
            open("own")
            tryVerify(() => name() === "Add title", 3000)
            root.passed = []
            keyClick(Qt.Key_Tab, Qt.ControlModifier)
            compare(root.passed, [Qt.Key_Tab])
            keyClick(Qt.Key_Backtab, Qt.ControlModifier)
            compare(root.passed, [Qt.Key_Tab, Qt.Key_Backtab])
            compare(name(), "Add title")
        }
    }
}
