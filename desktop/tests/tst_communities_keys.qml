// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import com.ost.desktop
import "../qml" as Ost

// Teams free's Communities by keyboard (CommunitiesView.qml, TASK-0857): the
// retirement banner's link and buttons, Create your own and the dialog's
// buttons are a Tab stop each, the templates one with the arrows along them.
// Real key events, offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1100
    height: 800

    Ost.Theme { id: theme }
    Backend { id: backend }
    Component.onCompleted: Backends.core = backend

    Rectangle { id: before; objectName: "before"; width: 20; height: 20; activeFocusOnTab: true }
    Loader {
        id: made
        active: false
        y: 30; width: 1000; height: 700
        // (Its animation and picture asked of no server.)
        sourceComponent: Ost.CommunitiesView { cdn: "file:///nonexistent/" }
    }
    Rectangle { id: after; objectName: "after"; y: 760; width: 20; height: 20; activeFocusOnTab: true }

    KeyTestCase {
        id: t
        name: "CommunitiesKeys"
        scene: top
        readonly property var v: made.item
        property int chats: 0
        property int learned: 0
        Connections {
            target: t.v
            function onStartGroupChat() { t.chats++ }
            function onLearnMore() { t.learned++ }
        }
        function init() {
            guard()
            made.active = false
            made.active = true
            waitForRendering(v)
            before.forceActiveFocus()
            chats = 0
            learned = 0
        }
        readonly property var banner: ["Learn more about Communities retirement", "Start chat", "Dismiss"]
        readonly property string school: "template item 1 of 3 - School"
        readonly property string business: "template item 2 of 3 - Business"
        readonly property string life: "template item 3 of 3 - Life"
        function opened(yes) { tryVerify(() => v.stateForTest().dialog === yes) }

        function test_order() {
            tabs(banner.concat(["Create your own", school]))
            keyClick(Qt.Key_Tab)
            onStop("after")
            keyClick(Qt.Key_Backtab)
            on(school)
            keyClick(Qt.Key_Backtab)
            on("Create your own")
        }

        function test_banner_once_each() {
            tabs([banner[0]])
            keyClick(Qt.Key_Return)
            compare(learned, 1)
            keyClick(Qt.Key_Space)
            compare(learned, 2)
            tabs(["Start chat"])
            keyClick(Qt.Key_Space)
            compare(chats, 1)
            keyClick(Qt.Key_Enter, Qt.KeypadModifier)
            compare(chats, 2)
            tabs(["Dismiss"])
            keyClick(Qt.Key_Return)
            compare(v.bannerShown, false)
            on("Create your own", "the banner went: on after it")
            compare(v.stateForTest().dialog, false)
            keyClick(Qt.Key_Backtab)
            onStop("before")
        }

        function test_dismissed_by_mouse() {
            mouseClick(named(v, "Dismiss")[0])
            compare(v.bannerShown, false)
            compare(focusName(), "before", "the mouse moves no focus")
        }

        function test_templates() {
            tabs(banner.concat(["Create your own", school]))
            keyClick(Qt.Key_Left)
            on(school, "stops at the end")
            keyClick(Qt.Key_Right)
            on(business)
            keyClick(Qt.Key_End)
            on(life)
            keyClick(Qt.Key_Home)
            keyClick(Qt.Key_Right)
            keyClick(Qt.Key_Tab)
            onStop("after")
            keyClick(Qt.Key_Backtab)
            on(business, "the one left")
            compare(v.stateForTest().dialog, false, "the arrows open nothing")
            keyClick(Qt.Key_Space)
            opened(true)
            on("Close")
            keyClick(Qt.Key_Escape)
            opened(false)
            on(business)
        }

        function test_dialog() {
            tabs(banner.concat(["Create your own"]))
            keyClick(Qt.Key_Return)
            opened(true)
            on("Close")
            tabs(["Learn more"])
            keyClick(Qt.Key_Return)
            compare(learned, 1)
            opened(true)
            tabs(["Create", "Close"])
            keyClick(Qt.Key_Backtab)
            on("Create")
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_Space)
            opened(false)
            on("Create your own")
            compare(chats, 0)
            keyClick(Qt.Key_Space)
            opened(true)
            tabs(["Learn more", "Create"])
            keyClick(Qt.Key_Return)
            opened(false)
            compare(chats, 1)
        }

        function test_dialog_by_mouse() {
            mouseClick(named(v, "Create your own")[0])
            opened(true)
            verify(!outline(focused()) || !outline(focused()).visible, "no outline")
            tabs(["Close"])
            keyClick(Qt.Key_Escape)
            opened(false)
        }
    }
}
