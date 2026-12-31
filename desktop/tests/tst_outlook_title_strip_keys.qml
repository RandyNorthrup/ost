// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import "../qml" as Ost

// Outlook's event page, its title strip by keyboard (TASK-0857.02): Open
// in new window and Close are Tab stops, and Enter, Return or Space acts
// once (Close as Esc: Discard event first when something changed).
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 1200
    height: 900

    Ost.Theme { id: theme }

    Ost.MeetingForm {
        id: form
        anchors.fill: parent
        teamsPage: false
    }

    SignalSpy { id: closedSpy; target: form; signalName: "closed" }
    SignalSpy { id: commandSpy; target: form; signalName: "command" }

    TestCase {
        name: "OutlookTitleStripKeys"
        when: windowShown

        function own() {
            const at = new Date(Date.now() + 2 * 86400000)
            at.setHours(10, 0, 0, 0)
            return {
                id: "strip-keys", subject: "OST-TEST strip", event_type: "singleInstance",
                start_utc: at.toISOString(), end_utc: new Date(at.getTime() + 1800000).toISOString(),
                is_organizer: true, organizer: "Test 4", organizer_address: "t4@example.com",
                response: "organizer", response_requested: true, is_cancelled: false, attendees: []
            }
        }

        function find(item, test) {
            if (!item || item.visible === false)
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

        function strip(name) {
            // (The strip's 48 x 48 buttons, by name.)
            return find(form, it => it.Accessible && it.Accessible.name === name && it.width === 48 && it.height === 48)
        }

        function init() {
            form.openEvent(own(), true)
            wait(100)
            verify(form.outlookPage, "Outlook's page")
            closedSpy.clear()
            commandSpy.clear()
        }

        function test_open_in_new_window_by_keys() {
            const pop = strip("Open in new window")
            verify(pop, "Open in new window")
            compare(pop.activeFocusOnTab, true, "a Tab stop")
            pop.forceActiveFocus(Qt.TabFocusReason)
            keyClick(Qt.Key_Return)
            keyClick(Qt.Key_Space)
            compare(commandSpy.count, 2, "once a key")
            compare(commandSpy.signalArguments[0][0], "popout")
        }

        function test_close_by_keys() {
            const close = strip("Close")
            verify(close, "Close")
            compare(close.activeFocusOnTab, true, "a Tab stop")
            close.forceActiveFocus(Qt.TabFocusReason)
            keyClick(Qt.Key_Enter)
            compare(closedSpy.count, 1, "Enter closes, once")
        }

        // The page's own Response options menu (TASK-0857.02): its rows are
        // bound to what they switch, so a switch by Space keeps the row and
        // the focus on it; Down goes on; Esc gives the focus back.
        function test_response_options_menu_by_keys() {
            const opts = find(form, it => it.Accessible && it.Accessible.name === "Response options" && it.activeFocusOnTab === true)
            verify(opts, "Response options")
            opts.forceActiveFocus(Qt.TabFocusReason)
            keyClick(Qt.Key_Space)
            let row = null
            tryVerify(() => (row = root.Window.activeFocusItem) && row.Accessible.name === "Request responses", 2000, "the first row")
            const was = form.responseRequested
            keyClick(Qt.Key_Space)
            compare(form.responseRequested, !was, "switched")
            compare(root.Window.activeFocusItem, row, "the focus still on the row")
            keyClick(Qt.Key_Space)
            compare(form.responseRequested, was, "and back")
            compare(root.Window.activeFocusItem, row, "still there")
            keyClick(Qt.Key_Down)
            compare(root.Window.activeFocusItem.Accessible.name, "Allow forwarding")
            keyClick(Qt.Key_Escape)
            tryVerify(() => root.Window.activeFocusItem === opts, 2000, "back on Response options")
        }
    }
}
