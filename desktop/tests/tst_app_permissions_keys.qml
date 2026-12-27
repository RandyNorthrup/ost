// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import com.ost.desktop
import "../qml" as Ost

// App permissions by keyboard (AppPermissionsDialog.qml, TASK-0857): Close and
// each permission's switch are a Tab stop; Enter and Space press once; a
// switch keeps the focus when its new state comes back with the whole list.
// Real key events, offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 900
    height: 700

    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ appPicture: "" }) }
    AppHostBackend { id: appHostBackend }
    Component.onCompleted: { Backends.core = backend; Backends.appHost = appHostBackend }

    Rectangle { id: opener; objectName: "opener"; width: 20; height: 20; activeFocusOnTab: true }
    Ost.AppPermissionsDialog { id: dlg }

    KeyTestCase {
        name: "AppPermissionsKeys"

        property var on_: ({})
        /// The backend's answer: every permission with its state now.
        function answer() {
            const row = (kind, title) => ({ kind: kind, title: title, subtitle: "", on: !!on_[kind] })
            appHostBackend.appPermissionsJson = JSON.stringify({ app: "app-1", name: "Notes", items: [row("media", "Media"), row("geolocation", "Location"), row("midi", "Midi")] })
        }
        function flips() { return appHostBackend.mockCalls.filter(c => c[0] === "setAppPermission").map(c => [c[2], c[3]]) }
        function start() {
            on_ = { media: true }
            appHostBackend.mockCalls = []
            opener.forceActiveFocus()
            dlg.show("app-1")
            answer()
            tryVerify(() => dlg.opened)
        }
        function cleanup() { guarded(); dlg.close(); tryVerify(() => !dlg.visible) }

        function test_tab_order() {
            start()
            tabs(["Close", "Media", "Location", "Midi", "Close"])
            keyClick(Qt.Key_Backtab)
            on("Midi", "Shift+Tab goes back")
            compare(flips().length, 0, "moving flips nothing")
        }

        function test_a_switch_flips_once_a_press_and_keeps_the_focus() {
            start()
            tabs(["Close", "Media", "Location"])
            keyClick(Qt.Key_Space)
            compare(flips(), [["geolocation", true]])
            on_ = { media: true, geolocation: true }
            answer()
            on("Location", "the list came anew")
            compare(focused().Accessible.checked, true)
            keyClick(Qt.Key_Return)
            compare(flips(), [["geolocation", true], ["geolocation", false]])
            on_ = { media: true }
            answer()
            on("Location")
            compare(focused().Accessible.checked, false)
            tabs(["Midi"])
        }

        function test_close_and_esc_give_the_focus_back() {
            start()
            tabs(["Close"])
            keyClick(Qt.Key_Return)
            tryVerify(() => !dlg.visible)
            tryVerify(() => opener.activeFocus)
            start()
            tabs(["Close", "Media"])
            keyClick(Qt.Key_Escape)
            tryVerify(() => !dlg.visible)
            tryVerify(() => opener.activeFocus)
            compare(flips().length, 0)
            // Opened again it starts over, not on the switch left.
            start()
            tabs(["Close"])
        }

        function test_the_mouse_flips_without_an_outline() {
            start()
            const sw = named(dlg.contentItem, "Location", Accessible.CheckBox)[0]
            mouseClick(sw)
            compare(flips(), [["geolocation", true]])
            verify(!sw.activeFocus, "a click takes no focus")
        }
    }
}
