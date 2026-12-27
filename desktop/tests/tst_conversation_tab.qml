// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Tab from a message (TASK-1110, test-infra's walk on 2026-12-24): it goes
// to the compose box's editor; with no editor to take the keyboard, the
// next stop after the message list, never the window itself (the walk's
// nameless QQuickRootItem stop). Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 1000
    height: 760

    Ost.Theme { id: theme }
    Backend { id: backend }
    Component.onCompleted: Backends.core = backend
    ChatBackend { id: chatBackend }
    SettingsBackend { id: settingsBackend }
    AppHostBackend { id: appHostBackend }

    Rectangle { id: after; objectName: "after"; y: 740; width: 20; height: 20; z: 1; activeFocusOnTab: true }

    TestCase {
        name: "ConversationTab"
        when: windowShown

        function conversation() {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/Conversation.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const now = Date.now() / 1000
            // (Made before the stop after it: the tab chain is the items' order.)
            const conv = createTemporaryObject(c, root, { width: 900, height: 700, chatId: "19:group@thread.v2", chatName: "Project night",
                                                         messages: [{ id: "1", kind: "message", text: "See you there", time: now - 30, sender: "Bea", sender_mri: "8:orgid:b" }] })
            after.parent = null
            after.parent = root
            const list = conv.listForTest()
            tryVerify(() => list.count === 1 && !!list.itemAtIndex(0), 3000, "the message is shown")
            return conv
        }
        function focusMessage(conv) {
            conv.listForTest().forceActiveFocus(Qt.TabFocusReason)
            tryVerify(() => { const f = conv.Window.activeFocusItem; return !!f && f.modelData !== undefined && f.modelData.id === "1" }, 1000, "the message has the keyboard")
        }

        function test_tab_from_a_message_goes_to_the_editor() {
            const conv = conversation()
            focusMessage(conv)
            keyClick(Qt.Key_Tab)
            compare(conv.Window.activeFocusItem, conv.input)
        }

        function notTheWindow(f) {
            verify(f !== root.Window.contentItem && !String(f).startsWith("QQuickRootItem"), "not the window itself: " + f)
        }
        // (The box shown, its editor not: the box's toolbar, TASK-0857's
        // stop after the editor; the keyboard never stays on the hidden
        // editor.)
        function test_tab_from_a_message_with_no_editor_never_drops_the_keyboard() {
            const conv = conversation()
            conv.input.visible = false
            focusMessage(conv)
            keyClick(Qt.Key_Tab)
            const f = conv.Window.activeFocusItem
            notTheWindow(f)
            verify(f !== conv.input, "not the hidden editor")
            let inBox = false
            for (let p = f; p; p = p.parent) if (p === conv.composeForTest()) inBox = true
            verify(inBox && f.visible, "the box's toolbar: " + f)
        }
        function test_tab_from_a_message_with_no_box_goes_past_it() {
            const conv = conversation()
            conv.composeForTest().visible = false
            focusMessage(conv)
            keyClick(Qt.Key_Tab)
            const f = conv.Window.activeFocusItem
            notTheWindow(f)
            compare(f, after, "the next stop after the conversation")
        }
    }
}
