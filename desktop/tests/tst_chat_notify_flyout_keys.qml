// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import com.ost.desktop
import "../qml" as Ost

// A group chat's Manage notifications flyout by keyboard
// (ChatNotifyFlyout.qml, TASK-0857), opened from its menu as Conversation
// does: a submenu (Enter or Right in, Up and Down round, Left or Esc back on
// its row, Tab out of the menu), and with the mouse as before. Real key
// events, offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 900
    height: 500

    Ost.Theme { id: theme }
    Backend { id: backend }
    ChatBackend { id: chatBackend }
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend }

    Rectangle { id: opener; objectName: "opener"; width: 20; height: 20; activeFocusOnTab: true }
    Rectangle { id: after; objectName: "after"; x: 40; width: 20; height: 20; activeFocusOnTab: true }
    Ost.MenuPopup {
        id: menu
        parent: opener
        y: 24
        items: [{ key: "find", label: "Find" }, { key: "notify", label: "Notify", flyout: true, chevron: true }]
        onFlyoutRequested: (i, r) => {
            if (i < 0 || !r) { flyout.close(); return }
            flyout.parent = menu.contentItem
            flyout.x = menu.width - 8
            flyout.y = r.mapToItem(menu.contentItem, 0, 0).y - 4
            flyout.load()
            flyout.open()
        }
        onClosed: flyout.close()
    }
    Ost.ChatNotifyFlyout {
        id: flyout
        th: theme
        backend: chatBackend
        chatId: "chat-1"
        onDone: menu.close()
        onCustomize: t.customized++
    }

    KeyTestCase {
        id: t
        name: "ChatNotifyFlyoutKeys"
        scene: top
        property int customized: 0

        function chosen() { return chatBackend.mockCalls.filter(c => c[0] === "channelAction" && c[1] === "chat-notify").map(c => c[4]) }
        function init() {
            guard()
            customized = 0
            opener.forceActiveFocus()
            menu.open()
            tryVerify(() => menu.opened)
            chatBackend.mockCalls = []
        }
        function cleanup() {
            guarded()
            menu.close()
            tryVerify(() => !menu.visible && !flyout.visible)
        }

        function test_as_a_submenu() {
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Right)
            on("All new messages", "Right: into the flyout")
            compare(focused().Accessible.checked, true)
            keyClick(Qt.Key_Down)
            on("Mute")
            keyClick(Qt.Key_Down)
            on("Customize")
            keyClick(Qt.Key_Down)
            on("All new messages", "round, as menus go")
            keyClick(Qt.Key_Left)
            tryVerify(() => !flyout.visible)
            verify(menu.opened, "Left closes the flyout alone")
            onStop("Notify", "back on its row")
            keyClick(Qt.Key_Return)
            on("All new messages")
            keyClick(Qt.Key_Escape)
            tryVerify(() => !flyout.visible)
            verify(menu.opened, "Esc too")
            onStop("Notify")
            compare(chosen(), [], "the arrows choose nothing")
        }

        function test_a_choice_goes_once_and_closes_all() {
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Space)
            on("All new messages")
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Return)
            compare(chosen(), ["mute"])
            tryVerify(() => !menu.visible && !flyout.visible)
            tryVerify(() => opener.activeFocus, 1000, "the focus back on what opened the menu")
        }

        function test_customize() {
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Return)
            on("All new messages")
            keyClick(Qt.Key_End)
            keyClick(Qt.Key_Space)
            compare(customized, 1)
            tryVerify(() => !menu.visible)
            compare(chosen(), [])
        }

        function test_tab_leaves_the_menu_data() {
            return [{ tag: "Tab", key: Qt.Key_Tab, to: "after" }, { tag: "Shift+Tab", key: Qt.Key_Backtab, to: "opener" }]
        }
        function test_tab_leaves_the_menu(d) {
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Return)
            on("All new messages")
            keyClick(d.key)
            tryVerify(() => !menu.visible && !flyout.visible)
            onStop(d.to)
        }

        // The pointer opens it: the menu keeps the keyboard, until its row's
        // own key asks for it.
        function test_opened_by_the_mouse() {
            const row = named(menu.contentItem, "Notify")[0]
            mouseMove(row, 20, 10)
            tryVerify(() => flyout.opened)
            verify(menu.owns(focused()), "the focus stays in the menu")
            keyClick(Qt.Key_Right)
            on("All new messages", "Right goes into it")
            mouseClick(named(flyout.contentItem, "Mute")[0], 60, 20)
            compare(chosen(), ["mute"])
        }
    }
}
