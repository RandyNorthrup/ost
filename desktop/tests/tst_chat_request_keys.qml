// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import com.ost.desktop
import "../qml" as Ost

// A chat request by keyboard (ChatRequestView.qml, TASK-0857): the preview
// link, Block and Accept are a Tab stop each in reading order, the page
// scrolling along; the preview takes the link away and the keyboard is on its
// bar; asking the service the buttons press no more; answered, the keyboard
// goes on. Real key events, offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 700
    height: 720

    Ost.Theme { id: theme }
    Backend { id: backend }
    Component.onCompleted: { Backends.core = backend; made.active = true }

    Rectangle { id: before; objectName: "before"; y: 690; width: 20; height: 20; activeFocusOnTab: true }
    Loader {
        id: made
        active: false
        width: 700; height: 680
        sourceComponent: Ost.ChatRequestView {
            person: ({ mri: "8:orgid:them", name: "Ann", mail: "" })
            onPreview: { t.asked.push("preview"); previewing = true }
            onAccept: { t.asked.push("accept"); busy = true }
            onBlock: { t.asked.push("block"); busy = true }
        }
    }
    Rectangle { id: after; objectName: "after"; x: 40; y: 690; width: 20; height: 20; activeFocusOnTab: true }

    KeyTestCase {
        id: t
        name: "ChatRequestViewKeys"
        scene: top
        readonly property Ost.ChatRequestView v: made.item as Ost.ChatRequestView
        readonly property string link: "preview their messages."
        property var asked: []

        function init() {
            failOnWarning(faults)
            made.height = 680
            made.active = false
            made.active = true
            asked = []
            waitForRendering(v)
            before.forceActiveFocus()
        }

        function test_the_page_in_reading_order() {
            tabs([link, "Block", "Accept"])
            keyClick(Qt.Key_Tab)
            onStop("after")
            keyClick(Qt.Key_Backtab)
            on("Accept")
            compare(named(v, "Block").length, 1, "said once")
        }

        function test_a_low_pane_scrolls_along() {
            made.height = 300
            tabs([link, "Block"])
            const y = focused().mapToItem(v, 0, 0).y
            verify(y >= 0 && y + focused().height <= v.height, "in sight: " + y)
        }

        function test_accept_once_while_it_is_asked() {
            tabs([link, "Block", "Accept"])
            keyClick(Qt.Key_Return)
            keyClick(Qt.Key_Space)
            compare(asked, ["accept"])
            on("Accept", "off, it keeps the focus")
            v.busy = false
            keyClick(Qt.Key_Space)
            compare(asked, ["accept", "accept"], "it failed: once more")
        }

        function test_block_by_space() {
            tabs([link, "Block"])
            keyClick(Qt.Key_Space)
            compare(asked, ["block"])
        }

        function test_the_preview_takes_the_keyboard_to_its_bar_data() {
            return [{ tag: "work", personal: false }, { tag: "personal", personal: true }]
        }
        function test_the_preview_takes_the_keyboard_to_its_bar(d) {
            v.personal = d.personal
            tabs([link])
            keyClick(Qt.Key_Return)
            compare(asked, ["preview"], "once")
            on("Block")
            tabs(["Accept"])
            keyClick(Qt.Key_Tab)
            onStop("after", "the page's own are no stops now")
            keyClick(Qt.Key_Backtab)
            keyClick(Qt.Key_Space)
            compare(asked, ["preview", "accept"])
            v.previewing = false
            on("Block", "the page again")
        }

        function test_answered_the_keyboard_goes_on() {
            tabs([link, "Block", "Accept"])
            keyClick(Qt.Key_Return)
            v.visible = false
            onStop("after")
            keyClick(Qt.Key_Return)
            compare(asked, ["accept"])
        }

        function test_the_mouse_takes_no_focus() {
            mouseClick(named(v, "Block")[0])
            compare(asked, ["block"])
            verify(before.activeFocus)
        }
    }
}
