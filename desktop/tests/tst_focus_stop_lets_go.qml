// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A control turned off while it has the keyboard lets go of its Tab stop
// once the focus leaves (TASK-1223). Qt won't set activeFocusOnTab to false
// on the item with the focus and keeps true, so one bound to its own state
// alone stayed a stop Tab went to and nothing happened. One control of each
// kind: a dialog's button, a settings row, a radio-like tile and a title
// bar button. qml_keyboard.py (stops_that_stick) finds the binding itself.
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 1600
    height: 900

    Ost.Theme { id: theme }
    Backend { id: backend; userMri: "8:orgid:me"; mockReturns: ({ regionalFormatsJson: "{}" }) }
    ChatBackend { id: chatBackend }
    SettingsBackend { id: settingsBackend }
    FilesBackend { id: filesBackend }
    AppHostBackend { id: appHostBackend }
    Component.onCompleted: {
        Backends.core = backend; Backends.chat = chatBackend; Backends.settings = settingsBackend
        Backends.files = filesBackend; Backends.appHost = appHostBackend
    }
    Ost.QuickMessageSender { id: sender; chats: chatBackend; me: "8:orgid:me" }

    // The settings kept in `popout` (WindowCard reads them on each save).
    property string popout: ""

    Ost.TitleBar { id: bar; width: root.width; quickSender: sender; canGoBack: true }
    Item { id: before; y: 100; width: 10; height: 10; activeFocusOnTab: true }
    Ost.SettingsParts.Toggle { id: row; y: 120; accessibleName: "Row" }
    Item { id: after; y: 150; width: 10; height: 10; activeFocusOnTab: true }
    Ost.WindowCard { id: card; y: 200; width: 800; key: "content"; settings: settingsBackend }
    Ost.SectionDialog { id: dialog }
    Ost.EventButton { id: eventButton; y: 170; th: theme; text: "Save" }

    TestCase {
        name: "FocusStopLetsGo"
        when: windowShown

        function init() {
            // (Qt's own warning for a binding of this kind, too.)
            failOnWarning(/ReferenceError|TypeError|Binding loop|Cannot set activeFocusOnTab/)
            root.popout = "main"
            settingsBackend.mockReturns = ({ setting: () => root.popout, setSetting: (n, v) => { root.popout = v } })
        }
        function find(item, name) {
            if (!item) return null
            if (item.Accessible && item.Accessible.name === name && item.activeFocusOnTab) return item
            for (const k of item.children || []) { const f = find(k, name); if (f) return f }
            return null
        }
        /// Off with the focus in it: it keeps the focus, and once the focus
        /// is elsewhere it is no stop; on again, it is one.
        function lets_go(it, off, elsewhere, on) {
            verify(it, "found")
            it.forceActiveFocus(Qt.TabFocusReason)
            verify(it.activeFocus)
            off()
            verify(it.activeFocus, "turned off, it keeps the focus")
            elsewhere.forceActiveFocus(Qt.TabFocusReason)
            compare(it.activeFocusOnTab, false, "off, it is no stop once the focus left")
            on()
            compare(it.activeFocusOnTab, true, "on again, it is one")
        }

        function test_an_events_button() {
            lets_go(eventButton, () => { eventButton.usable = false }, before, () => { eventButton.usable = true })
        }
        function test_a_dialogs_button() {
            dialog.create("", "")
            tryCompare(dialog, "opened", true)
            dialog.setNameForTest("Work")
            const ok = find(dialog.contentItem, "Create"), cancel = find(dialog.contentItem, "Cancel")
            lets_go(ok, () => dialog.setNameForTest(""), cancel, () => dialog.setNameForTest("Work"))
            // (Tab all the way round, off: never on it.)
            dialog.setNameForTest("")
            cancel.forceActiveFocus(Qt.TabFocusReason)
            for (let i = 0; i < 6; i++) { keyClick(Qt.Key_Tab); verify(!ok.activeFocus, "Tab " + (i + 1)) }
            dialog.close()
            tryCompare(dialog, "visible", false)
        }

        function test_a_settings_row() {
            lets_go(row, () => { row.usable = false }, before, () => { row.usable = true })
            row.forceActiveFocus(Qt.TabFocusReason)
            row.usable = false
            keyClick(Qt.Key_Tab)
            compare(root.Window.activeFocusItem, after)
            keyClick(Qt.Key_Backtab, Qt.ShiftModifier)
            compare(root.Window.activeFocusItem, before, "back past the row that is off")
            row.usable = true
        }

        // A click on the other tile, with the keyboard on the chosen one:
        // the group's one stop goes over to the tile picked.
        function test_a_radio_like_tile() {
            const tiles = card.tilesForTest()
            compare(tiles.map(t => t.checked), [true, false])
            lets_go(tiles[0], () => mouseClick(tiles[1]), before, () => mouseClick(tiles[0]))
            compare(tiles.map(t => t.activeFocusOnTab), [true, false], "one stop")
        }

        function test_a_title_bar_button() {
            lets_go(find(bar, "Back"), () => { bar.canGoBack = false }, before, () => { bar.canGoBack = true })
        }
    }
}
