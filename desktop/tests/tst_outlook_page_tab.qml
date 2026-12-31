// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Tab and Shift+Tab on Outlook's event page (TASK-1347, TASK-0857.02): from
// the title, where the page opens, through every stop once (the title strip,
// the command bar, the page, its pane), round and round, the same way back,
// and from the app bar into the page; never to the calendar behind it. (Once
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

        // (The bar is one stop: its name is the button in it.)
        readonly property var stops: ["Open in new window", "Close", "Event", "Add title", "Invite required attendees",
                                      "Tracking", "Response options", "Scheduler", "Add location", "Microsoft Teams meeting",
                                      "Type details for this new meeting"]

        // (In the description Tab types a tab, as in Teams' own form.)
        function test_tab_goes_on_from_the_title() {
            open("own")
            tryVerify(() => name() === "Add title", 3000, "the page opens on the title")
            compare(walk(Qt.NoModifier, 7), stops.slice(4))
            const before = focused()
            keyClick(Qt.Key_Tab)
            compare(focused(), before, "in the description Tab types")
        }

        // Each stop is one Qt's own Tab reaches too (else it would pass it
        // by), and has a name; the bar's is its focused button's.
        // (With the formatting options, and "This and following"'s Open
        // series, each in its state.)
        function test_every_stop_is_qts_and_has_a_name_data() {
            return [{ tag: "own", more: 15 }, { tag: "own, formatting options", more: 30 }, { tag: "own, this and following", more: 10 }, { tag: "invitation", more: 5 }]
        }
        function test_every_stop_is_qts_and_has_a_name(d) {
            const form = open(d.tag.split(",")[0])
            if (d.tag === "own, formatting options") form.formatOpen = true
            if (d.tag === "own, this and following") {
                form.event = Object.assign({}, form.event, { event_type: "occurrence", series_master_id: "AAMkSeries=" })
                form.scope = "following"
                tryVerify(() => form.attendeesLocked)
            } else if (d.tag !== "invitation") {
                form.recurrence = form.repeatTo("week", 1, [1], new Date(form.startAt), null)
                form.timeOpen = true
                form.showOptional = true
            }
            wait(50)
            const chain = form.tabChain()
            verify(chain.length > d.more, chain.length + " stops")
            compare(chain.filter(it => !it.activeFocusOnTab).map(it => String(it.Accessible.name)), [])
            compare(chain.filter(it => !it.Accessible.name && it.homeEnd === undefined).map(String), [])
            // Qt's own way round, backwards (Tab types in the body): each once.
            const inside = (it, o) => { for (let p = it; p; p = p.parent) if (p === o) return true; return false }
            chain[0].forceActiveFocus(Qt.TabFocusReason)
            const seen = []
            for (let i = 0; i < chain.length; i++) { keyClick(Qt.Key_Tab, Qt.ShiftModifier); seen.push(chain.findIndex(c => inside(focused(), c))) }
            compare(seen, chain.map((c, i) => chain.length - 1 - i))
        }

        // And what doesn't show now: a stop of the form's own order is Qt's
        // too on this page, whatever its state brings up. (tabbable: false is
        // Teams' form's Send and Close, never here.)
        function test_no_stop_is_the_forms_alone() {
            const form = open("own")
            const alone = []
            const go = it => {
                if (it.tabStop === true && it.tabbable !== false && !it.activeFocusOnTab) alone.push(String(it.Accessible.name) || String(it))
                for (let i = 0; i < it.children.length; i++) go(it.children[i])
            }
            go(form)
            compare(alone, [])
        }

        // Every stop once each way, and round.
        function test_shift_tab_goes_round_the_page() {
            const form = open("own")
            tryVerify(() => name() === "Add title", 3000, "the page opens on the title")
            const chain = form.tabChain()
            const at = chain.indexOf(focused())
            compare(at, 3, "after the strip and the bar")
            const back = walk(Qt.ShiftModifier, chain.length)
            compare(back.slice(0, 4), ["Event", "Close", "Open in new window", "Tracking, Visible"])
            compare(back.slice(-8), stops.slice(3).reverse())
            compare(name(), "Add title", "round to where it began")
            walk(Qt.ShiftModifier, 4)
            compare(name(), "Tracking, Visible", "on the last stop")
            compare(walk(Qt.NoModifier, 4), stops.slice(0, 4), "and Tab from the last stop to the first")
        }

        function test_tab_stays_on_an_invitations_page() {
            const form = open("invitation")
            tryVerify(() => focused() === form, 3000, "the page has the keyboard")
            const n = form.tabChain().length
            const on = walk(Qt.NoModifier, n)
            compare(on.slice(0, 2), stops.slice(0, 2))
            compare(on[n - 1], "Tracking, Visible")
            compare(walk(Qt.NoModifier, 1), [on[0]], "round")
            compare(walk(Qt.ShiftModifier, n), on.slice().reverse(), "and the same way back")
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

        // The page turns to reading while the body has the keyboard: once the
        // focus moves on, the body is no stop any more.
        function test_the_body_is_no_stop_once_the_page_is_read() {
            const form = open("own")
            for (let i = 0; i < 20 && name() !== "Type details for this new meeting"; i++) keyClick(Qt.Key_Tab)
            const body = focused()
            compare(body.Accessible.name, "Type details for this new meeting")
            compare(body.readOnly, false)
            form.mode = "view"
            tryCompare(body, "readOnly", true)
            verify(form.outlookPage, "still Outlook's page")
            rail.forceActiveFocus(Qt.TabFocusReason)
            compare(body.activeFocusOnTab, false)
        }

        // What had the keyboard is hidden: it goes on to what shows.
        function hiddenThenOn(was) {
            tryVerify(() => focused() && focused().visible && focused() !== was, 1000, "the keyboard went on, now on " + name())
            return name()
        }
        function test_the_title_hidden_by_reading_hands_the_keyboard_on() {
            const form = open("own")
            tryVerify(() => name() === "Add title", 3000)
            const title = focused()
            form.mode = "view"
            hiddenThenOn(title)
            verify(form.tabChain().indexOf(focused()) >= 0, "a stop of the page: " + name())
        }
        function test_the_closed_pane_hands_the_keyboard_to_tracking() {
            const form = open("own")
            tryVerify(() => name() === "Add title", 3000)
            for (let i = 0; i < 20 && name() !== "Tracking, Visible"; i++) keyClick(Qt.Key_Tab, Qt.ShiftModifier)
            const close = focused()
            keyClick(Qt.Key_Return)
            compare(hiddenThenOn(close), "Tracking", "the button that opens it again")
            keyClick(Qt.Key_Return)
            tryCompare(close, "visible", true, 1000, "and does")
            compare(name(), "Tracking", "the keyboard stays")
        }
        function test_the_folded_bar_keeps_the_keyboard() {
            const form = open("own")
            tryVerify(() => name() === "Add title", 3000)
            keyClick(Qt.Key_F6, Qt.ControlModifier)
            compare(name(), "Event")
            for (let i = 0; i < 20 && name() !== "Print"; i++) keyClick(Qt.Key_Right)
            compare(name(), "Print")
            const print = focused()
            root.cal.width = 700
            compare(hiddenThenOn(print), "Event", "the bar's first")
            keyClick(Qt.Key_Right)
            verify(name() !== "Event", "and the arrows go on from there")
            verify(form.outlookPage)
        }
        // A page that closes with the keyboard in it gets nothing back.
        function test_a_hidden_page_takes_nothing() {
            const form = open("own")
            tryVerify(() => name() === "Add title", 3000)
            const title = focused()
            around.visible = false
            wait(50)
            compare(focused(), title)
            around.visible = true
        }

        // From the bar back to the page: where Ctrl+F6 came from, and with
        // the bar entered by Tab the first stop after it that shows.
        function test_ctrl_f6_out_of_a_bar_entered_by_tab() {
            const form = open("invitation")
            tryVerify(() => focused() === form, 3000)
            walk(Qt.NoModifier, 3)
            compare(name(), "Accept", "the bar, by Tab")
            const c = form.tabChain(), bar = c.findIndex(it => it.homeEnd !== undefined)
            keyClick(Qt.Key_F6, Qt.ControlModifier)
            verify(focused().visible, "on something that shows: " + name())
            compare(focused(), c[bar + 1])
        }
        function test_ctrl_f6_forgets_an_older_visit() {
            open("own")
            tryVerify(() => name() === "Add title", 3000)
            walk(Qt.NoModifier, 1)
            compare(name(), "Invite required attendees")
            keyClick(Qt.Key_F6, Qt.ControlModifier)
            keyClick(Qt.Key_F6, Qt.ControlModifier)
            compare(name(), "Invite required attendees", "back to where it came from")
            walk(Qt.ShiftModifier, 2)
            compare(name(), "Event", "into the bar by Shift+Tab")
            keyClick(Qt.Key_F6, Qt.ControlModifier)
            compare(name(), "Add title", "the first after the bar, not the older place")
        }

        // Esc closes an open pane first, and leaves the page.
        function test_esc_closes_the_pane_first() {
            const form = open("own")
            tryVerify(() => name() === "Add title", 3000)
            form.sidePane = "accessibility"
            verify(form.accessibilityPane.visible)
            keyClick(Qt.Key_Escape)
            compare(form.sidePane, "")
            verify(root.cal.formShownForTest(), "the page is still there")
            compare(name(), "Add title")
            keyClick(Qt.Key_Escape)
            tryVerify(() => !root.cal.formShownForTest(), 1000, "the next Esc closes the page")
        }

        // Opened by keyboard from its button in the bar under the description,
        // the pane has the keyboard; Esc and its Close give it back there.
        function test_a_pane_by_keyboard_data() {
            return [{ tag: "graphics", from: "Insert emoji, images and stickers." }, { tag: "accessibility", from: "Check for accessibility issues" }]
        }
        function test_a_pane_by_keyboard(d) {
            const form = open("own"), pane = form.formPaneForTest()
            const inPane = () => { for (let p = focused(); p; p = p.parent) if (p === pane) return true; return false }
            tryVerify(() => name() === "Add title", 3000)
            const button = form.tabChain().find(it => String(it.Accessible.name) === d.from)
            verify(button, "its button is a stop of the page")
            for (const close of ["Esc", "Close"]) {
                button.forceActiveFocus(Qt.TabFocusReason)
                keyClick(Qt.Key_Return)
                compare(form.sidePane, d.tag)
                tryVerify(inPane, 1000, "the pane has the keyboard, not " + name())
                if (close === "Close") {
                    for (let i = 0; i < 12 && !(inPane() && name() === "Close"); i++) keyClick(Qt.Key_Tab, Qt.ShiftModifier)
                    verify(inPane(), "on the pane's own Close")
                    compare(name(), "Close")
                    keyClick(Qt.Key_Return)
                } else keyClick(Qt.Key_Escape)
                tryCompare(form, "sidePane", "")
                wait(50)
                compare(name(), d.from, close + ": back on its button")
                verify(root.cal.formShownForTest(), "the page is still there")
            }
        }

        // Tab in Response options' menu closes it and goes on from its button.
        function test_tab_leaves_a_switch_menu_data() {
            return [{ tag: "Tab", mods: Qt.NoModifier, to: "Scheduler" }, { tag: "Shift+Tab", mods: Qt.ShiftModifier, to: "Tracking" }]
        }
        function test_tab_leaves_a_switch_menu(d) {
            open("own")
            tryVerify(() => name() === "Add title", 3000)
            for (let i = 0; i < 20 && name() !== "Response options"; i++) keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_Return)
            tryVerify(() => name() === "Request responses", 1000, "the menu's first row, now " + name())
            keyClick(Qt.Key_Tab, d.mods)
            tryVerify(() => name() === d.to, 1000, "now " + name())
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
