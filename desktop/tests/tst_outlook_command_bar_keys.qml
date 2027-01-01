// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import "../qml" as Ost

// Outlook's event page, its command bar by keyboard as Teams' (read in
// Teams desktop 26334, 2026-12-27, TASK-0857.02): one Tab stop; Left and
// Right go over every button, the Event / Series switch and the menus'
// buttons too, and press none; Home and End go to the ends; Tab and
// Shift+Tab leave the bar, and back in the focus is on the button it left.
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 1584
    height: 900

    Ost.Theme { id: theme }

    Ost.MeetingForm {
        id: form
        anchors.fill: parent
        teamsPage: false
    }

    SignalSpy { id: commandSpy; target: form; signalName: "command" }
    // The window's own section keys, as Main.qml has them.
    property var windowKeys: []
    Shortcut { sequences: ["Ctrl+F6", "Ctrl+Shift+F6"]; onActivated: root.windowKeys.push("Ctrl+F6") }
    Shortcut { sequences: ["F6"]; onActivated: root.windowKeys.push("F6") }

    TestCase {
        name: "OutlookCommandBarKeys"
        when: windowShown

        function event(more) {
            const at = new Date(Date.now() + 2 * 86400000)
            at.setHours(10, 0, 0, 0)
            return Object.assign({
                id: "bar-keys", subject: "OST-TEST bar", event_type: "singleInstance",
                start_utc: at.toISOString(), end_utc: new Date(at.getTime() + 1800000).toISOString(),
                is_organizer: true, organizer: "Test 4", organizer_address: "t4@example.com",
                response: "organizer", response_requested: true, is_cancelled: false, attendees: []
            }, more || {})
        }
        function invite() {
            return event({ is_organizer: false, response: "notResponded", join_url: "https://teams.microsoft.com/l/meetup-join/x" })
        }

        function open(ev) {
            form.openEvent(ev, ev.is_organizer)
            wait(100)
            verify(form.outlookPage, "Outlook's page")
            commandSpy.clear()
        }
        function focused() { return root.Window.activeFocusItem }
        function name() { return focused() ? String(focused().Accessible.name) : "none" }
        // (The bar's buttons that show and can act, from left to right.)
        function buttons() {
            const out = []
            const look = it => {
                if (!it || it.visible === false) return
                if (it.folded !== undefined && it.chevron !== undefined && it.enabledState === true) out.push(it)
                for (let i = 0; i < it.children.length; i++) look(it.children[i])
            }
            look(form)
            return out.sort((a, b) => a.mapToItem(null, 0, 0).x - b.mapToItem(null, 0, 0).x)
        }
        function inBar() { return buttons().indexOf(focused()) >= 0 }
        function tabToBar() {
            for (let i = 0; i < 60 && !inBar(); i++) keyClick(Qt.Key_Tab, Qt.ShiftModifier)
            verify(inBar(), "Shift+Tab comes to the bar, now on " + name())
        }

        function test_the_arrows_go_over_every_button_data() {
            return [
                { tag: "your event", ev: event(), first: "Event", last: "Print" },
                { tag: "an invitation to a Teams meeting", ev: invite(), first: "Accept", last: "Chat with participants" }
            ]
        }
        function test_the_arrows_go_over_every_button(d) {
            open(d.ev)
            const all = buttons()
            verify(all.length > 6, "the bar's buttons: " + all.length)
            tabToBar()
            keyClick(Qt.Key_Home)
            compare(name(), d.first, "Home: the first")
            const seen = [focused()]
            for (let i = 1; i < all.length; i++) { keyClick(Qt.Key_Right); seen.push(focused()) }
            compare(seen.map(x => String(x.Accessible.name)), all.map(x => String(x.Accessible.name)), "Right, button by button")
            compare(name(), d.last, "the last")
            keyClick(Qt.Key_Left)
            compare(focused(), all[all.length - 2], "Left goes back")
            keyClick(Qt.Key_End)
            compare(name(), d.last, "End: the last")
            compare(commandSpy.count, 0, "nothing was pressed")
            compare(form.recurrence, null, "Series wasn't chosen")
        }

        // The page opens with the keyboard on the title: Tab goes on from it.
        function test_tab_goes_on_from_the_title() {
            open(event())
            compare(name(), "Add title")
            keyClick(Qt.Key_Tab)
            verify(name() !== "Add title", "Tab leaves the title, to " + name())
            keyClick(Qt.Key_Tab, Qt.ShiftModifier)
            keyClick(Qt.Key_Tab, Qt.ShiftModifier)
            verify(name() !== "Add title", "Shift+Tab too, to " + name())
        }

        function test_the_bar_is_one_stop() {
            open(event())
            tabToBar()
            keyClick(Qt.Key_Home)
            keyClick(Qt.Key_Right)
            compare(name(), "Series")
            keyClick(Qt.Key_Tab)
            verify(!inBar(), "Tab leaves the bar, to " + name())
            const next = focused()
            keyClick(Qt.Key_Tab, Qt.ShiftModifier)
            compare(name(), "Series", "Shift+Tab: back on the button it left")
            keyClick(Qt.Key_Tab, Qt.ShiftModifier)
            verify(!inBar(), "Shift+Tab leaves it too, to " + name())
            keyClick(Qt.Key_Tab)
            compare(name(), "Series")
            keyClick(Qt.Key_Tab)
            compare(focused(), next, "and Tab goes on")
        }

        function test_enter_and_space_press_the_button() {
            open(event())
            tabToBar()
            keyClick(Qt.Key_End)
            compare(name(), "Print")
            keyClick(Qt.Key_Return)
            compare(commandSpy.count, 1, "Enter: once")
            keyClick(Qt.Key_Space)
            compare(commandSpy.count, 2, "Space: once")
            // A menu's button: Space opens it, Esc gives the focus back, and
            // the arrows go on from there.
            for (let i = 0; i < 12 && name() !== "Not private"; i++) keyClick(Qt.Key_Left)
            const pick = focused()
            compare(name(), "Not private")
            keyClick(Qt.Key_Space)
            tryVerify(() => focused() !== pick, 2000, "its menu takes the keyboard")
            keyClick(Qt.Key_Escape)
            tryVerify(() => focused() === pick, 2000, "Esc: back on its button")
            keyClick(Qt.Key_Right)
            compare(name(), "Print", "Right goes on")
        }

        // A narrow page: the buttons under "…" are passed by, "…" isn't.
        // Ctrl+F6 goes to the bar's first button, also after the arrows left
        // it on another, and back to the field it came from; F6 alone isn't
        // the page's.
        function test_ctrl_f6_goes_to_the_bar_and_back_data() {
            return [{ tag: "Ctrl+F6", mods: Qt.ControlModifier }, { tag: "Ctrl+Shift+F6", mods: Qt.ControlModifier | Qt.ShiftModifier }]
        }
        function test_ctrl_f6_goes_to_the_bar_and_back(d) {
            open(event())
            for (let i = 0; i < 60 && inBar() || i < 3; i++) keyClick(Qt.Key_Tab)
            const from = focused()
            verify(from && !inBar(), "a field of the page: " + name())
            root.windowKeys = []
            keyClick(Qt.Key_F6)
            compare(focused(), from)
            compare(root.windowKeys, ["F6"], "F6 is the window's")
            keyClick(Qt.Key_F6, d.mods)
            compare(name(), "Event", "the bar's first button")
            keyClick(Qt.Key_End)
            compare(name(), "Print")
            keyClick(Qt.Key_F6, d.mods)
            compare(focused(), from, "back where it came from")
            keyClick(Qt.Key_F6, d.mods)
            compare(name(), "Event", "the first again")
            compare(root.windowKeys, ["F6"], "the window's Ctrl+F6 gives way")
            compare(commandSpy.count, 0, "nothing was pressed")
        }

        function test_folded_buttons_are_passed_by() {
            root.width = 700
            open(event())
            tryVerify(() => buttons().length < 10, 2000)
            tabToBar()
            keyClick(Qt.Key_End)
            const all = buttons()
            compare(focused(), all[all.length - 1], "End: the last that shows, " + name())
            verify(name() !== "Print", "Print is folded")
            root.width = 1584
        }
    }
}
