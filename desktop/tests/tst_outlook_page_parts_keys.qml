// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import "../qml" as Ost

// The shared parts of Outlook's event page by keyboard (TASK-0857.02):
// the switch, the field, tool and bar buttons, and the switch menu. Each is a Tab stop while it
// can act; Enter, Return or Space acts once; off, it does nothing, and
// one turned off while it has the focus is no stop once the focus moves
// on. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 600
    height: 200

    Ost.Theme { id: theme }

    Row {
        spacing: 8
        Item { id: before; width: 10; height: 10; activeFocusOnTab: true }
        Ost.MeetingForm.OutlookSwitch { id: sw; accessible: "Switch"; onToggled: on = !on }
        Ost.MeetingForm.OutlookFieldButton { id: field; icon: "add-20"; label: "Field" }
        Ost.MeetingForm.OutlookToolButton { id: tool; icon: "add-20"; tip: "Tool" }
        // (The command bar is one stop: its buttons are in a RovingRow.)
        Ost.RovingRow {
            items: [bar, bar2]
            Ost.MeetingForm.OutlookBarButton { id: bar; icon: "add-20"; label: "Bar" }
            Ost.MeetingForm.OutlookBarButton { id: bar2; icon: "add-20"; label: "Bar 2" }
        }
        Item { id: after; width: 10; height: 10; activeFocusOnTab: true }
    }

    SignalSpy { id: spy }

    // Response options' menu: switch rows and a tail row.
    Ost.MeetingForm.OutlookSwitchMenu {
        id: menu
        property var log: []
        // (Bound to what the rows switch, as on the page: each switch makes
        // a new array.)
        property bool requested: true
        property bool forwarding: false
        y: 60
        rows: [{ label: "Request responses", on: menu.requested }, { label: "Allow forwarding", on: menu.forwarding }]
        tail: "More options"
        onToggled: i => {
            log = log.concat([i])
            if (i === 0) requested = !requested
            else forwarding = !forwarding
        }
        onTailPicked: log = log.concat(["tail"])
    }

    TestCase {
        name: "OutlookPageParts"
        when: windowShown

        function init() {
            sw.enabledState = true
            bar.enabledState = true
            sw.on = false
        }

        function test_tab_reaches_each_in_order() {
            before.forceActiveFocus(Qt.TabFocusReason)
            const order = []
            for (let i = 0; i < 5; i++) {
                keyClick(Qt.Key_Tab)
                order.push(root.Window.activeFocusItem)
            }
            compare(order, [sw, field, tool, bar, after])
        }

        function test_keys_act_once_data() {
            return [
                { tag: "switch", item: sw, signal: "toggled" },
                { tag: "field button", item: field, signal: "clicked" },
                { tag: "tool button", item: tool, signal: "clicked" },
                { tag: "bar button", item: bar, signal: "clicked" }
            ]
        }

        function test_keys_act_once(data) {
            spy.clear()
            spy.target = data.item
            spy.signalName = data.signal
            data.item.forceActiveFocus(Qt.TabFocusReason)
            for (const key of [Qt.Key_Return, Qt.Key_Enter, Qt.Key_Space]) {
                const was = spy.count
                keyClick(key)
                compare(spy.count, was + 1, data.tag + ": once by " + key)
            }
            spy.target = null
        }

        function test_off_with_the_focus_data() {
            return [ { tag: "switch", item: sw, signal: "toggled" }, { tag: "bar button", item: bar, signal: "clicked" } ]
        }

        // Turned off while it has the focus: Enter and Space do nothing,
        // and once Tab leaves it, it's no stop.
        function test_off_with_the_focus(data) {
            data.item.forceActiveFocus(Qt.TabFocusReason)
            data.item.enabledState = false
            spy.clear()
            spy.target = data.item
            spy.signalName = data.signal
            keyClick(Qt.Key_Return)
            keyClick(Qt.Key_Space)
            compare(spy.count, 0, data.tag + ": off, the keys do nothing")
            spy.target = null
            keyClick(Qt.Key_Tab)
            verify(!data.item.activeFocus, "Tab moved on")
            compare(data.item.activeFocusOnTab, false, data.tag + ": no stop once the focus left")
        }

        // (A test that fails with the menu open doesn't leave it open for
        // the next.)
        function cleanup() {
            if (menu.opened) {
                menu.close()
                tryVerify(() => !menu.opened, 1000)
            }
        }
        function focused() { return root.Window.activeFocusItem }
        function find(item, test) {
            if (!item)
                return null
            if (test(item))
                return item
            for (let i = 0; i < item.children.length; i++) {
                const found = find(item.children[i], test)
                if (found)
                    return found
            }
            return null
        }
        function label(it) { return it ? String(it.Accessible.name) : "none" }

        // The switch menu: opened, the focus is on its first row; Down and
        // Up go round (the tail row too), Home and End to the ends; Space,
        // Enter and Return switch a row once, the row keeping the focus (its
        // rows are bound to what they switch); the tail row picks and closes;
        // Esc closes with the focus back on the button that opened it; each
        // opening starts on the first row again.
        function test_switch_menu_by_keyboard() {
            field.forceActiveFocus(Qt.TabFocusReason)
            menu.log = []
            menu.requested = true
            menu.forwarding = false
            menu.open()
            tryVerify(() => menu.opened, 1000)
            const first = focused()
            compare(label(first), "Request responses", "the first row")
            keyClick(Qt.Key_Space)
            compare(menu.requested, false, "off")
            compare(focused(), first, "the focus still there, on the same row")
            keyClick(Qt.Key_Space)
            compare(menu.requested, true, "on again")
            compare(focused(), first, "the focus still there")
            keyClick(Qt.Key_Return)
            compare(menu.log, [0, 0, 0], "Space and Return switch it, once each")
            compare(first.Accessible.checked, false, "the row says off")
            compare(first.Accessible.checkable, true, "a checkable row")
            keyClick(Qt.Key_Down)
            compare(label(focused()), "Allow forwarding", "Down after a switch: the next row")
            keyClick(Qt.Key_Space)
            compare(menu.forwarding, true)
            keyClick(Qt.Key_Down)
            compare(label(focused()), "More options", "the tail row")
            keyClick(Qt.Key_Down)
            compare(label(focused()), "Request responses", "round to the first")
            keyClick(Qt.Key_Up)
            compare(label(focused()), "More options", "and back")
            keyClick(Qt.Key_Home)
            compare(label(focused()), "Request responses")
            keyClick(Qt.Key_End)
            compare(label(focused()), "More options")
            keyClick(Qt.Key_Escape)
            tryVerify(() => !menu.opened, 1000, "Esc closes")
            compare(focused(), field, "the focus is back on the opener")
            // (Left on the tail row: the next opening starts on the first.)
            menu.open()
            tryVerify(() => menu.opened, 1000)
            compare(label(focused()), "Request responses", "second opening: the first row")
            keyClick(Qt.Key_End)
            keyClick(Qt.Key_Enter)
            tryVerify(() => !menu.opened, 1000, "the tail row closes it")
            compare(menu.log, [0, 0, 0, 1, "tail"], "and picks once")
        }

        // The row's switch isn't a second checkbox for a screen reader.
        function test_a_rows_switch_is_not_read_twice() {
            menu.open()
            tryVerify(() => menu.opened, 1000)
            const row = focused()
            const inner = find(row, it => it !== row && it.Accessible && it.Accessible.role === Accessible.CheckBox && !it.Accessible.ignored)
            compare(inner, null, "no second checkbox inside the row")
            menu.close()
            tryVerify(() => !menu.opened, 1000)
        }
    }
}
