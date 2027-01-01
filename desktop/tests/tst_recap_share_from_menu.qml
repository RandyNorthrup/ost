// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtQuick.Controls
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A recap card's Share menu in a chat (Conversation.qml, TASK-0857): Share
// recap access opens the dialog on its search box, and Esc gives the focus
// back to the button the menu came from, not to a menu still open. Real key
// events, offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1000
    height: 700

    Ost.Theme { id: theme }
    Backend { id: backend }
    ChatBackend { id: chatBackend }
    SettingsBackend { id: settingsBackend }
    CallBackend { id: callBackend }
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend; Backends.settings = settingsBackend; Backends.call = callBackend }
    Ost.Conversation { id: pane; anchors.fill: parent; chatId: "19:group@thread.v2" }
    Rectangle { id: shareBtn; objectName: "Share"; x: 100; y: 100; width: 60; height: 24; activeFocusOnTab: true }

    KeyTestCase {
        name: "RecapShareFromMenu"

        function test_share_recap_access_gives_the_focus_back() {
            shareBtn.forceActiveFocus(Qt.TabFocusReason)
            onStop("Share")
            pane.openRecapShareRef({ id: "r", start_ms: 0, end_ms: 3600000 }, shareBtn)
            tryVerify(() => focusName() !== "Share", 1000, "the menu has the keyboard")
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Return)
            const dialog = pane.recapShareForTest()
            tryVerify(() => dialog.opened, 1000, "Share recap access")
            onStop("Share access with", "the dialog opens on its search box")
            keyClick(Qt.Key_Escape)
            tryVerify(() => !dialog.visible)
            onStop("Share", "Esc gives the focus back to the button")
        }
        function findText(at, t) {
            if (at.text === t && at.visible && at.triggered !== undefined) return at
            for (const c of at.children) { const f = findText(c, t); if (f) return f }
            if (at.contentItem && at.contentItem !== at && at.contentItem.parent !== at) { const f = findText(at.contentItem, t); if (f) return f }
            return null
        }
        function cleanup() { guarded(); const d = pane.recapShareForTest(); if (d.visible) d.close() }
        // The same chosen with the mouse.
        function test_by_mouse_too() {
            shareBtn.forceActiveFocus(Qt.TabFocusReason)
            pane.openRecapShareRef({ id: "r", start_ms: 0, end_ms: 3600000 }, shareBtn)
            const dialog = pane.recapShareForTest()
            let item = null
            tryVerify(() => { item = findText(top.Overlay.overlay, "Share recap access"); return !!item }, 1000, "the menu's choice")
            waitForRendering(item)
            mouseClick(item)
            tryVerify(() => dialog.opened, 1000, "Share recap access")
            onStop("Share access with")
            keyClick(Qt.Key_Escape)
            tryVerify(() => !dialog.visible)
            onStop("Share", "Esc gives the focus back to the button")
        }
    }
}
