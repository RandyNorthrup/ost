// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import com.ost.desktop
import "../qml" as Ost
import "../qml/focus_within.mjs" as FocusWithin

// A search result's preview by keyboard (SearchPreview.qml, TASK-0857): its
// header's buttons are one Tab stop, Left and Right along those that show,
// each pressed once; More options opens its menu; closed, the keyboard is
// back where it was as the preview opened. Real key events, offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 900
    height: 500

    Ost.Theme { id: theme }
    Backend { id: backend }
    ChatBackend { id: chatBackend }
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend; made.active = true }

    Rectangle { id: before; objectName: "before"; y: 470; width: 20; height: 20; activeFocusOnTab: true }
    Rectangle { id: result; objectName: "result"; x: 40; y: 470; width: 20; height: 20; activeFocusOnTab: true }
    Loader {
        id: made
        active: false
        width: 500; height: 460
        // (No result in it: the header without the conversation.)
        sourceComponent: Ost.SearchPreview {
            visible: false
            chatName: "Ann"
            onClosed: { t.asked.push("closed"); visible = false }
            onGoTo: t.asked.push("goTo")
            onPopOut: t.asked.push("popOut")
        }
    }
    Rectangle { id: after; objectName: "after"; x: 80; y: 470; width: 20; height: 20; activeFocusOnTab: true }

    KeyTestCase {
        id: t
        name: "SearchPreviewKeys"
        scene: top
        readonly property Ost.SearchPreview v: made.item as Ost.SearchPreview
        property var asked: []

        function show(channel) {
            v.place = channel ? { team: { id: "t", name: "Team" }, channel: { id: "c", name: "Channel" } } : null
            v.visible = true
            waitForRendering(v)
        }
        function init() {
            guard()
            made.active = false
            made.active = true
            asked = []
            result.forceActiveFocus()
        }

        function test_a_posts_header() {
            show(true)
            tabs(["Go to channel"])
            keyClick(Qt.Key_Return)
            keyClick(Qt.Key_Right)
            on("Open in new window")
            keyClick(Qt.Key_Space)
            compare(asked, ["goTo", "popOut"], "each once")
            keyClick(Qt.Key_Right)
            on("More options")
            keyClick(Qt.Key_End)
            on("Close")
            keyClick(Qt.Key_Right)
            on("Close", "no round")
            keyClick(Qt.Key_Tab)
            onStop("after", "one stop")
            keyClick(Qt.Key_Backtab)
            on("Close", "the one left")
            keyClick(Qt.Key_Home)
            on("Go to channel")
        }

        function test_a_chats_header() {
            show(false)
            tabs(["More chat options"])
            keyClick(Qt.Key_Return)
            onStop("Go to chat", "its menu, on the first row")
            keyClick(Qt.Key_Escape)
            on("More chat options")
            compare(asked, [])
            keyClick(Qt.Key_Space)
            onStop("Go to chat")
            keyClick(Qt.Key_Return)
            compare(asked, ["goTo"])
            on("More chat options")
            keyClick(Qt.Key_Right)
            on("Close")
        }

        function test_closed_back_to_the_result() {
            show(false)
            tabs(["More chat options"])
            keyClick(Qt.Key_Right)
            keyClick(Qt.Key_Return)
            compare(asked, ["closed"])
            onStop("result")
        }

        function test_closed_with_the_result_gone() {
            show(false)
            tabs(["More chat options"])
            result.visible = false
            v.visible = false
            onStop("after", "on after the preview")
            result.visible = true
        }

        function test_the_mouse_takes_no_focus() {
            show(true)
            mouseClick(named(v, "Open in new window")[0])
            compare(asked, ["popOut"])
            verify(result.activeFocus)
        }
    }

    // The conversation itself, made: the header first, then on into it. (Its
    // stand-ins hold next to nothing: its own warnings aren't this test's.)
    KeyTestCase {
        name: "SearchPreviewWithItsConversation"
        scene: top
        when: t.completed

        function init() {
            // (No warning fails it: its stand-ins' aren't this test's.)
            guard(/(?!)/)
            made.active = false
            made.active = true
            result.forceActiveFocus()
        }
        function cleanup() { guarded(); made.active = false }

        function test_the_header_comes_before_the_conversation() {
            const v = made.item as Ost.SearchPreview
            v.hit = { id: "1", thread: "19:them@unq.gbl.spaces" }
            v.visible = true
            verify(v.conv, "the conversation is made")
            tabs(["More chat options"])
            keyClick(Qt.Key_Tab)
            verify(FocusWithin.within(focused(), v.conv), "then into the conversation")
        }
    }
}
