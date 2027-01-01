// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost
import "../qml/section_cycle.mjs" as SectionCycle

// While a page lies over the calendar (an event's form, New event, an item
// of Outlook's, a personal account's event), what's behind it takes no key,
// whatever has the keyboard (TASK-1347): Enter in the grid once opened a new
// event in the form, over the one being written, without a question.
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 1500
    height: 900

    Ost.Theme { id: theme }
    // (A personal account: Enter in its grid opens OST's own form. A work
    // account's opens Outlook's page, a web view no QML test starts.)
    Backend { id: backend; personalAccount: true; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", longDate: "dddd, MMMM d, yyyy" }) }) }
    Component.onCompleted: Backends.core = backend
    ChatBackend { id: chatBackend }
    SettingsBackend { id: settingsBackend }
    CalendarBackend { id: calendarBackend }
    AppHostBackend { id: appHostBackend }

    property Item cal: null

    TestCase {
        name: "CalendarBehindAPage"
        when: windowShown

        function init() {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/CalendarView.qml"))
            compare(c.status, Component.Ready, c.errorString())
            // (Tuesday, 12 January 2027, in its week.)
            const at = new Date(2027, 0, 12, 10), end = new Date(2027, 0, 12, 11)
            root.cal = createTemporaryObject(c, root, { width: 1500, height: 880, start: new Date(2027, 0, 11), events: [{
                id: "AAMkTile=", subject: "Tile", event_type: "singleInstance", is_organizer: true, organizer: "Test 4", organizer_address: "t4@example.com",
                response: "organizer", start_utc: at.toISOString(), end_utc: end.toISOString(), attendees: []
            }] })
            verify(root.cal)
        }

        function focused() { return root.Window.activeFocusItem }
        /// The first item in `it` that `ok` takes.
        function find(it, ok) {
            if (ok(it)) return it
            for (let i = 0; i < it.children.length; i++) { const f = find(it.children[i], ok); if (f) return f }
            return null
        }

        // The grid, an event in it, the toolbar, the side pane, the month.
        function behind_data() {
            return [
                { tag: "the grid", focus: () => root.cal.enterGrid() },
                { tag: "an event", focus: () => find(root.cal, i => i.ev && i.ev.subject === "Tile" && i.visible).forceActiveFocus() },
                { tag: "the toolbar", focus: () => root.cal.enterToolbar() },
                { tag: "the side pane", focus: () => root.cal.enterPane() },
                { tag: "the month", month: true, focus: () => root.cal.enterMonth() }
            ]
        }

        function test_no_key_behind_an_open_form_data() { return behind_data() }
        function test_no_key_behind_an_open_form(d) {
            if (d.month) root.cal.view = "month"
            // (The keyboard is there with no form open: the test looks at
            // the right thing.)
            d.focus()
            const before = focused()
            verify(before && SectionCycle.within(before, root.cal), "without a form it takes the keyboard")
            root.cal.openForm(new Date(2027, 0, 12, 10), [], null)
            const form = root.cal.pageFormForTest()
            tryVerify(() => root.cal.formShownForTest() && SectionCycle.within(focused(), form), 3000, "the form is open, with the keyboard")
            form.typeTitleForTest("Mine")
            const title = focused()
            compare(title.text, "Mine")
            const start = form.startAt.getTime()

            before.forceActiveFocus()
            verify(!before.activeFocus, "it takes no keyboard behind the form")
            const sel = [root.cal.selStart, root.cal.selEnd].join()
            for (const k of [Qt.Key_Down, Qt.Key_Return, Qt.Key_Delete, Qt.Key_Left, Qt.Key_Space, Qt.Key_N]) keyClick(k)
            wait(50)
            compare([root.cal.selStart, root.cal.selEnd].join(), sel, "the grid's time stays")
            compare(title.text, "Mine", "what was typed is still there")
            compare(form.startAt.getTime(), start)
        }

        // From an event's card: the card gives the keyboard back to its
        // event as it shuts, and the page has it all the same.
        function test_a_page_opened_from_an_events_card_has_the_keyboard() {
            backend.personalAccount = false
            const tile = find(root.cal, i => i.ev && i.ev.subject === "Tile" && i.visible)
            tile.forceActiveFocus()
            root.cal.peek(tile.ev, tile)
            const card = root.cal.detailsForTest
            tryVerify(() => card.opened, 3000, "the card is open")
            const view = find(card.contentItem, i => i.icon === "arrow-maximize-20")
            verify(view, "its Open event")
            view.clicked()
            backend.personalAccount = true
            const form = root.cal.pageFormForTest()
            tryVerify(() => root.cal.formShownForTest() && !card.visible, 3000)
            tryVerify(() => SectionCycle.within(focused(), form), 3000, "the page has the keyboard: " + focused())
            wait(400)
            verify(SectionCycle.within(focused(), form), "and keeps it: " + focused())
        }

        function test_the_grid_lets_go_when_a_page_opens_data() {
            return [
                { tag: "an event's form", page: () => root.cal.formLayerForTest },
                { tag: "New event", page: () => find(root.cal, i => i.z === 11 && i.win !== undefined) },
                { tag: "an item of Outlook's", page: () => find(root.cal, i => i.z === 11 && i.autoClose !== undefined) },
                { tag: "a personal account's event", page: () => find(root.cal, i => i.z === 10 && i.color !== undefined && i.windowed === undefined && !i.visible && i.width === root.cal.width) }
            ]
        }
        function test_the_grid_lets_go_when_a_page_opens(d) {
            root.cal.enterGrid()
            const grid = focused()
            verify(grid.activeFocus)
            const page = d.page()
            verify(page && !page.visible, "the page, shut")
            page.visible = true
            verify(!grid.activeFocus, "the grid has no keyboard behind the page")
            const s = root.cal.sections()
            compare(s.length, 1, "F6: the page, not the calendar behind it")
            compare(s[0][0], page)
            keyClick(Qt.Key_Down)
            page.visible = false
            root.cal.enterGrid()
            verify(grid.activeFocus, "and it takes the keyboard again once the page is shut")
        }
    }
}
