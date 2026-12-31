// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Edit channel filled in and saved by keyboard alone (ChannelEditDialog.qml,
// TASK-1419): Tab goes through the name, the description, the layouts (one
// stop, the arrows choose) and the buttons, Shift+Tab back. Real key events,
// offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 900
    height: 800

    Ost.Theme { id: theme }
    Backend { id: backend }
    ChatBackend { id: chatBackend }
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend }

    Rectangle { id: opener; objectName: "opener"; width: 20; height: 20; activeFocusOnTab: true }
    Ost.ChannelEditDialog { id: dlg }

    KeyTestCase {
        name: "EditChannelDialogKeys"

        function type(text) { for (const c of text) keyClick(c) }
        function saves() { return chatBackend.mockCalls.filter(c => c[0] === "channelAction" && c[1] === "edit") }
        /// The focus is in this field, and its box shows it.
        function onField(name, colour) {
            onStop(name)
            const f = focused()
            verify(f instanceof TextInput || f instanceof TextEdit, name + " is a field")
            const line = [...f.parent.children].filter(c => c !== f && c.visible && c.height === 2)
            compare(line.length, 1, name + ": the line under it shows")
            verify(Qt.colorEqual(line[0].color, colour || theme.brand))
        }
        function start(channel) {
            dlg.start(Object.assign({ id: "19:c", name: "Plans", description: "" }, channel))
            tryVerify(() => dlg.opened)
        }

        function init() {
            guard()
            opener.forceActiveFocus()
            chatBackend.mockCalls = []
            backend.mockCalls = []
        }
        function cleanup() {
            guarded()
            dlg.close()
            tryVerify(() => !dlg.visible)
        }

        function test_filled_in_and_saved() {
            start()
            keyClick(Qt.Key_Tab); onField("Channel name")
            keyClick(Qt.Key_End); type(" two")
            keyClick(Qt.Key_Tab); onField("Description")
            type("x")
            tabs(["Posts", "Cancel", "Save"])
            compare(dlg.description, "x", "Tab leaves the description, no tab typed")
            keyClick(Qt.Key_Return)
            compare(saves().length, 1)
            compare(JSON.parse(saves()[0][4]), { displayName: "Plans two", description: "x" })
        }
        function test_there_and_back() {
            start({ description: "About" })
            keyClick(Qt.Key_Tab); onField("Channel name")
            keyClick(Qt.Key_Tab); onField("Description")
            tabs(["Posts", "Cancel"])
            keyClick(Qt.Key_Tab); onField("Channel name")
            for (const back of ["Cancel", "Posts"]) { keyClick(Qt.Key_Backtab); on(back) }
            keyClick(Qt.Key_Backtab); onField("Description")
            keyClick(Qt.Key_Backtab); onField("Channel name")
            compare(dlg.description, "About")
            verify(!dlg.changed)
        }
        function test_enter_in_the_name_saves() {
            start()
            keyClick(Qt.Key_Tab); onField("Channel name")
            keyClick(Qt.Key_Return)
            compare(saves().length, 0, "nothing changed yet")
            keyClick(Qt.Key_End); type("!")
            keyClick(Qt.Key_Return)
            compare(saves().length, 1)
        }
        function test_a_refused_name_has_a_red_line() {
            start()
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_End); type("#")
            onField("Channel name", theme.danger)
            keyClick(Qt.Key_Return)
            compare(saves().length, 0)
        }
        function test_the_arrows_choose_the_layout() {
            start()
            for (let i = 0; i < 3; i++) keyClick(Qt.Key_Tab)
            on("Posts")
            keyClick(Qt.Key_Left); on("Threads")
            compare(dlg.layout, "Conversational")
            keyClick(Qt.Key_Tab); on("Cancel", "one stop")
            keyClick(Qt.Key_Backtab); on("Threads")
            keyClick(Qt.Key_Right); on("Posts")
            compare(dlg.layout, "PostReply")
        }
        // General keeps its name and has no description: its link, then the rest.
        function test_general() {
            start({ general: true, name: "General" })
            keyClick(Qt.Key_Tab); on("Learn about first-created channels")
            keyClick(Qt.Key_Return)
            compare(backend.mockCalls.filter(c => c[0] === "openExternal").length, 1)
            tabs(["Posts", "Cancel", "Learn about first-created channels"])
        }
    }
}
