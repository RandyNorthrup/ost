// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import QtTest
import "../qml" as Ost

// The compose box's format bar by keyboard (FormatBar.qml, TASK-0857), as
// Teams' "Message formatting" toolbar: one Tab stop; Left / Right along its
// buttons and More options, stopping at the ends; Discard a Tab stop of its
// own, where Shift+Tab from the message box lands; Home / End; Enter
// or Space acting; Fluent's focus outline and the tooltip on the focused
// button; More options' menu, the pickers and the link popover opened from
// the keyboard on their first stop, and Esc giving the focus back to the
// button that opened them (Teams: Esc out of More options' menu, back on
// More options). The mouse still opens them without taking the focus from
// the message box. Real key events, offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 900
    height: 600

    Ost.Theme { id: theme }

    // Before the bar a Tab stop, the bar, then a stand-in message box.
    Component {
        id: hostC
        Item {
            id: host
            width: 900
            height: 600
            /// What the bar asked for, in order ("bold:", "fg:#B6424C", "discard").
            property var log: []
            /// The host sends the focus to the message box after a command,
            /// as ComposeBox does.
            property bool commandFocusesBox: false
            readonly property alias bar: fmt
            readonly property alias before: beforeStop
            readonly property alias box: messageBox
            Rectangle { id: beforeStop; objectName: "before"; width: 20; height: 20; activeFocusOnTab: true }
            Ost.FormatBar {
                id: fmt
                y: 300; width: 900
                onCommand: (op, arg) => { host.log = host.log.concat([op + ":" + arg]); if (host.commandFocusesBox) messageBox.forceActiveFocus() }
                onDiscardRequested: host.log = host.log.concat(["discard"])
                onUndoRequested: host.log = host.log.concat(["undo"])
            }
            Rectangle { id: messageBox; objectName: "box"; y: 400; width: 20; height: 20; activeFocusOnTab: true }
        }
    }

    TestCase {
        name: "FormatBarKeys"
        when: windowShown

        /// The host made last (cleanup closes its popups).
        property var host: null
        function make(props) {
            const h = createTemporaryObject(hostC, top, props || {})
            verify(h)
            waitForRendering(h)
            host = h
            return h
        }
        /// The window's focus item: its accessible name, or its objectName.
        function focusName() {
            const a = top.Window.activeFocusItem
            if (!a) return ""
            return String(a.Accessible.name) || a.objectName
        }
        /// The focus is on `name` (by now).
        function on(name, why) {
            tryVerify(() => focusName() === name, 1000, why || name)
            compare(focusName(), name, why)
        }

        /// The bar's buttons as laid out, by label (the shown ones).
        function shownLabels(h) { return h.bar.layout.shown.map(s => s.item.label) }
        /// Tab from the stop before the bar: into the bar.
        function enterBar(h) {
            h.before.forceActiveFocus()
            keyClick(Qt.Key_Tab)
            on("Bold", "Tab from before the bar: its first button")
        }
        function cleanup() {
            // (A popup a failed test left open would take the next one's keys.)
            if (host && typeof host.bar.popupsForTest === "function") { const p = host.bar.popupsForTest(); for (const k in p) p[k].close() }
            host = null
        }

        // One Tab stop: Tab lands on Bold, Right moves, Tab leaves for
        // Discard and then the message box; Shift+Tab from the box is on
        // Discard (Teams), then back on the button left.
        function test_one_tab_stop_and_back_on_the_button_left() {
            const h = make()
            enterBar(h)
            keyClick(Qt.Key_Right)
            on("Italic", "Right: the next button")
            keyClick(Qt.Key_Tab)
            on("Discard", "Tab leaves the bar for Discard")
            keyClick(Qt.Key_Tab)
            on("box", "then the message box")
            keyClick(Qt.Key_Backtab)
            on("Discard", "Shift+Tab from the box: Discard, as in Teams")
            keyClick(Qt.Key_Backtab)
            on("Italic", "Shift+Tab: back on the button left")
            keyClick(Qt.Key_Backtab)
            on("before", "Shift+Tab out of the bar")
        }

        // The ends: Left on the first stays, Right on the last (More
        // options) stays; Home and End.
        function test_arrows_stop_at_the_ends_home_and_end() {
            const h = make()
            enterBar(h)
            keyClick(Qt.Key_Left)
            on("Bold", "Left on the first button stays")
            keyClick(Qt.Key_End)
            on("More options", "End: the last stop, More options")
            keyClick(Qt.Key_Right)
            on("More options", "Right on the last stays (no wrap); Discard isn't an arrow stop")
            keyClick(Qt.Key_Left)
            verify(focusName() !== "More options", "Left from More options: the button before it")
            keyClick(Qt.Key_Home)
            on("Bold", "Home: the first")
        }

        // The switches: wrap, Home / End off, Discard one of the arrow stops;
        // Enter and Space on Discard as its own stop.
        function test_switches() {
            const h = make()
            enterBar(h)
            keyClick(Qt.Key_Tab)
            on("Discard")
            keyClick(Qt.Key_Space)
            compare(h.log, ["discard"], "Space on Discard, a stop of its own, discards")
            keyClick(Qt.Key_Backtab)
            on("Bold")
            h.bar.keysWrap = true
            keyClick(Qt.Key_Left)
            on("More options", "wrap: Left on the first goes round to the last")
            h.bar.keysWrap = false
            h.bar.keysHomeEnd = false
            keyClick(Qt.Key_Home)
            on("More options", "Home off: Home doesn't move")
            h.bar.keysHomeEnd = true
            keyClick(Qt.Key_Home)
            on("Bold")
            h.bar.discardInGroup = true
            keyClick(Qt.Key_End)
            on("Discard", "Discard in the group: End is Discard")
            keyClick(Qt.Key_Return)
            compare(h.log, ["discard", "discard"], "Enter on it discards")
        }

        // Enter and Space act.
        function test_enter_and_space_act() {
            const h = make()
            enterBar(h)
            keyClick(Qt.Key_Return)
            keyClick(Qt.Key_Right)
            keyClick(Qt.Key_Space)
            compare(h.log, ["bold:", "italic:"], "Enter on Bold, Space on Italic")
        }

        // Where the focus goes after Enter on a button that acts: where the
        // host sends it (the message box), or, keysKeepFocus, back on it.
        function test_focus_after_enter_follows_the_switch() {
            const h = make({ commandFocusesBox: true })
            enterBar(h)
            keyClick(Qt.Key_Return)
            on("box", "Enter on Bold: the host's message box")
            h.bar.keysKeepFocus = true
            keyClick(Qt.Key_Backtab)
            on("Discard", "Shift+Tab from the box: Discard, a stop of its own")
            keyClick(Qt.Key_Backtab)
            on("Bold", "Shift+Tab again: back on Bold")
            keyClick(Qt.Key_Return)
            on("Bold", "keysKeepFocus: the focus stays on Bold")
            compare(h.log, ["bold:", "bold:"])
        }

        // Fluent's outline on the focused button, and its tooltip.
        function test_focus_ring_and_tooltip_on_focus() {
            const h = make()
            enterBar(h)
            const bold = top.Window.activeFocusItem
            const ring = bold.children.find(c => c.border && c.border.width === 2 && c.color.a === 0)
            verify(ring, "Bold has an outline")
            verify(ring.visible, "the outline shows with the focus")
            const tip = bold.data.find(c => c.delay === 500)
            verify(tip, "Bold has a tooltip")
            tryVerify(() => tip.visible, 2000, "the tooltip shows on keyboard focus")
            keyClick(Qt.Key_Right)
            verify(!ring.visible, "the outline goes with the focus")
            tryVerify(() => !tip.visible, 1000, "so does the tooltip")
            h.bar.tipsOnFocus = false
            keyClick(Qt.Key_Left)
            wait(700)
            verify(!tip.visible, "tipsOnFocus off: no tooltip on focus")
        }

        // More options by keyboard: its menu opens on its first row; Down
        // moves; Esc closes it and the focus is back on More options.
        function test_more_options_menu_by_keys_and_esc_back() {
            const h = make()
            const over = h.bar.layout.over
            verify(over.length > 0, "the bar at 900 has More options")
            enterBar(h)
            keyClick(Qt.Key_End)
            on("More options")
            keyClick(Qt.Key_Return)
            const p = h.bar.popupsForTest()
            tryVerify(() => p.overflow.opened, 1000, "Enter opens the menu")
            const first = over[0][0], second = over[0].length > 1 ? over[0][1] : over[1][0]
            on(first.menuLabel || first.label, "the menu opens on its first row")
            keyClick(Qt.Key_Down)
            on(second.menuLabel || second.label, "Down: the next row")
            keyClick(Qt.Key_Up)
            keyClick(Qt.Key_Up)
            const all = [].concat(...over)
            on(all[all.length - 1].menuLabel || all[all.length - 1].label, "Up from the first goes round to the last")
            keyClick(Qt.Key_Escape)
            tryVerify(() => !p.overflow.opened, 1000, "Esc closes it")
            on("More options", "Esc: the focus back on More options")
        }

        // A row picked by Enter acts, and the menu closes.
        function test_more_options_row_picks() {
            const h = make()
            const all = [].concat(...h.bar.layout.over)
            const plain = all.findIndex(it => !it.popup && it.k !== "undo" && it.k !== "redo" && it.k !== "announcement")
            verify(plain >= 0, "a row that acts")
            enterBar(h)
            keyClick(Qt.Key_End)
            on("More options")
            keyClick(Qt.Key_Space)
            const p = h.bar.popupsForTest()
            tryVerify(() => p.overflow.opened)
            for (let i = 0; i < plain; i++) keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Return)
            tryVerify(() => !p.overflow.opened, 1000, "the pick closes the menu")
            compare(h.log, [all[plain].k + ":"], "the row's command")
            on("More options", "no host focusing the box: back on More options")
        }

        // Font color by keyboard: on Automatic, Down to the first swatch,
        // Right along, Enter picks it; the picker closes, the focus back on
        // Font color (pickKeepsFocus also when the host moves it).
        function test_colour_picker_by_keys() {
            const h = make()
            const labels = shownLabels(h)
            const at = labels.indexOf("Font color")
            verify(at >= 0, "Font color shows at 900")
            enterBar(h)
            for (let i = 0; i < at; i++) keyClick(Qt.Key_Right)
            on("Font color")
            keyClick(Qt.Key_Return)
            const p = h.bar.popupsForTest()
            tryVerify(() => p.colors.opened, 1000, "Enter opens the colours")
            on("Automatic", "on Automatic first")
            keyClick(Qt.Key_Down)
            on("Red", "Down: the first swatch")
            keyClick(Qt.Key_Right)
            on("Tuscan orange", "Right: the next")
            keyClick(Qt.Key_Down)
            on("Faded jade", "Down: a row down")
            keyClick(Qt.Key_Down)
            on("Faded jade", "the last row stays")
            keyClick(Qt.Key_Return)
            tryVerify(() => !p.colors.opened, 1000, "the pick closes it")
            compare(h.log, ["fg:#37797B"])
            on("Font color", "back on Font color")
            h.commandFocusesBox = true
            h.bar.pickKeepsFocus = true
            keyClick(Qt.Key_Return)
            tryVerify(() => p.colors.opened)
            keyClick(Qt.Key_Return)
            on("Font color", "pickKeepsFocus: back on Font color after the host's box")
        }

        // Esc out of a picker: back on its button; Tab closes it too.
        function test_esc_out_of_a_picker_gives_the_focus_back() {
            const h = make()
            const labels = shownLabels(h)
            const at = labels.indexOf("Font size")
            verify(at >= 0, "Font size shows at 900")
            enterBar(h)
            for (let i = 0; i < at; i++) keyClick(Qt.Key_Right)
            keyClick(Qt.Key_Return)
            const p = h.bar.popupsForTest()
            tryVerify(() => p.sizes.opened)
            on("Large", "on Large first")
            keyClick(Qt.Key_Up)
            on("Small", "Up goes round")
            keyClick(Qt.Key_Escape)
            tryVerify(() => !p.sizes.opened)
            on("Font size", "Esc: back on Font size")
            keyClick(Qt.Key_Space)
            tryVerify(() => p.sizes.opened)
            keyClick(Qt.Key_Tab)
            tryVerify(() => !p.sizes.opened, 1000, "Tab closes it")
            on("Font size", "back on Font size")
            compare(h.log, [], "nothing picked")
        }

        // Rich style beside the More menu: Right opens it on Heading 1, Left
        // closes it back on its row; Enter picks.
        function test_rich_style_beside_the_menu() {
            const h = make({ width: 900 })
            h.bar.width = 360
            waitForRendering(h)
            const all = [].concat(...h.bar.layout.over)
            const rich = all.findIndex(it => it.k === "rich")
            verify(rich >= 0, "Rich style is in the menu at 360")
            enterBar(h)
            keyClick(Qt.Key_End)
            on("More options")
            keyClick(Qt.Key_Return)
            const p = h.bar.popupsForTest()
            tryVerify(() => p.overflow.opened)
            for (let i = 0; i < rich; i++) keyClick(Qt.Key_Down)
            on(all[rich].menuLabel)
            keyClick(Qt.Key_Right)
            tryVerify(() => p.styles.opened, 1000, "Right opens the styles")
            on("Heading 1")
            keyClick(Qt.Key_Left)
            tryVerify(() => !p.styles.opened, 1000, "Left closes them")
            on(all[rich].menuLabel, "back on the row")
            keyClick(Qt.Key_Right)
            tryVerify(() => p.styles.opened)
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Return)
            tryVerify(() => !p.styles.opened && !p.overflow.opened, 1000, "a pick closes both")
            compare(h.log, ["heading:2"])
        }

        // Insert table by keyboard: the arrows move the corner, Enter inserts.
        function test_table_grid_by_keys() {
            const h = make()
            h.bar.width = 360
            waitForRendering(h)
            const all = [].concat(...h.bar.layout.over)
            const table = all.findIndex(it => it.k === "table")
            verify(table >= 0, "Insert table is in the menu at 360")
            enterBar(h)
            keyClick(Qt.Key_End)
            keyClick(Qt.Key_Return)
            const p = h.bar.popupsForTest()
            tryVerify(() => p.overflow.opened)
            for (let i = 0; i < table; i++) keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Return)
            tryVerify(() => p.tableGrid.opened, 1000, "Enter opens the grid")
            on("Insert 1 by 1 table")
            keyClick(Qt.Key_Right)
            keyClick(Qt.Key_Right)
            keyClick(Qt.Key_Down)
            on("Insert 3 by 2 table")
            compare(p.tableGrid.cols, 3)
            compare(p.tableGrid.rows, 2)
            keyClick(Qt.Key_Escape)
            tryVerify(() => !p.tableGrid.opened)
            on(all[table].menuLabel || all[table].label, "Esc: back on the menu's row")
            keyClick(Qt.Key_Return)
            tryVerify(() => p.tableGrid.opened)
            keyClick(Qt.Key_Right)
            keyClick(Qt.Key_Space)
            tryVerify(() => !p.tableGrid.opened && !p.overflow.opened)
            compare(h.log, ["table:2x1"])
        }

        // Insert link by keyboard: on Text to display; Tab goes round its
        // fields and buttons; Enter on Cancel closes it, back on Insert link.
        function test_link_popover_by_keys() {
            const h = make()
            const labels = shownLabels(h)
            const at = labels.indexOf("Insert link")
            verify(at >= 0, "Insert link shows at 900")
            enterBar(h)
            for (let i = 0; i < at; i++) keyClick(Qt.Key_Right)
            on("Insert link")
            keyClick(Qt.Key_Return)
            const p = h.bar.popupsForTest()
            tryVerify(() => p.link.opened)
            const first = top.Window.activeFocusItem
            keyClick(Qt.Key_Tab)
            verify(top.Window.activeFocusItem !== first, "Tab: the address")
            keyClick(Qt.Key_Tab)
            on("Cancel")
            keyClick(Qt.Key_Tab)
            on("Insert")
            keyClick(Qt.Key_Tab)
            compare(top.Window.activeFocusItem, first, "Tab goes round to Text to display")
            keyClick(Qt.Key_Backtab)
            on("Insert", "Shift+Tab goes back")
            keyClick(Qt.Key_Return)
            verify(p.link.opened, "Insert without an address does nothing")
            keyClick(Qt.Key_Backtab)
            keyClick(Qt.Key_Return)
            tryVerify(() => !p.link.opened, 1000, "Enter on Cancel closes it")
            on("Insert link", "back on Insert link")
            keyClick(Qt.Key_Space)
            tryVerify(() => p.link.opened)
            keyClick(Qt.Key_Escape)
            tryVerify(() => !p.link.opened)
            on("Insert link", "Esc: back on Insert link")
            compare(h.log, [])
        }

        // The mouse opens a picker without taking the focus from the box.
        function test_mouse_keeps_the_box_focused() {
            const h = make()
            h.box.forceActiveFocus()
            const at = h.bar.layout.shown.findIndex(s => s.item.k === "color")
            const slot = h.bar.layout.shown[at]
            mouseClick(h.bar, slot.x + 16, 9 + 16)
            const p = h.bar.popupsForTest()
            tryVerify(() => p.colors.opened, 1000, "a click opens the colours")
            on("box", "the message box keeps the focus")
            p.colors.close()
            on("box", "and after it closes")
        }
    }
}
