// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The lobby notification by keyboard (LobbyToast.qml, TASK-0857): its buttons
// are Tab stops pressed once by Enter or Space; the toast comes and goes by
// itself, so the focus goes on to Undo when it is muted, back to what had it
// when it goes, and never stays on Admit or Deny when someone else is first.
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 600
    height: 300

    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }) }) }
    Component.onCompleted: { Backends.core = backend }
    Ost.Theme { id: theme }

    // A Tab stop, the toast, a Tab stop.
    Component {
        id: hostC
        Item {
            property alias before: beforeStop
            property alias toast: lobbyToast
            Item { id: beforeStop; objectName: "before"; width: 5; height: 5; activeFocusOnTab: true }
            Ost.LobbyToast {
                id: lobbyToast
                property var log: []
                y: 20
                onAdmit: (id, name) => log = log.concat(["admit " + id])
                onDeny: (id, name) => log = log.concat(["deny " + id])
                onViewLobby: log = log.concat(["view"])
                onChatLobby: log = log.concat(["chat"])
            }
            Item { objectName: "after"; width: 5; height: 5; activeFocusOnTab: true }
        }
    }

    TestCase {
        name: "LobbyToastKeys"
        when: windowShown

        function init() { failOnWarning(/^(?![\s\S]*Invalid image provider: image:\/\/fluent)/) }
        function focused() { return top.Window.activeFocusItem }
        function nameOf(a) { return a ? String(a.Accessible.name) || a.objectName : "" }
        /// Fluent's outline shows on `a`.
        function ringed(a) { return a.children.some(c => c.visible && c.border && c.border.width === 2 && c.color.a === 0) }
        /// The focus is on `name`, with its outline.
        function on(name, why) {
            compare(nameOf(focused()), name, why)
            if (focused().objectName !== name) verify(ringed(focused()), "the outline on " + name)
        }

        readonly property var ann: ({ id: "a", name: "Ann", suspected: false })
        readonly property var ben: ({ id: "b", name: "Ben", suspected: false })
        readonly property var bot: ({ id: "c", name: "Bot", suspected: true })
        function make(lobby, chat) {
            const h = createTemporaryObject(hostC, top)
            verify(h)
            h.toast.lobby = lobby
            h.toast.chatAvailable = !!chat
            waitForRendering(h.toast)
            h.before.forceActiveFocus()
            return h.toast
        }
        function tabTo(name) {
            for (let i = 0; i < 8 && nameOf(focused()) !== name; i++) keyClick(Qt.Key_Tab)
            on(name)
        }

        function test_every_stop_in_reading_order_and_back() {
            const t = make([ann], true)
            mouseClick(findName(t, "Admit"))
            compare(t.log, ["admit a"])
            on("before", "a click doesn't take the focus")
            const names = ["Mute these notifications", "Dismiss", "More info", "Send message to lobby participants", "Deny", "Admit", "after"]
            for (const n of names) { keyClick(Qt.Key_Tab); on(n) }
            for (const n of names.slice(0, -1).reverse()) { keyClick(Qt.Key_Backtab); on(n) }
            keyClick(Qt.Key_Backtab)
            on("before")
        }
        function test_a_suspected_one_and_several() {
            const t = make([bot])
            const at = []
            for (let i = 0; i < 5; i++) { keyClick(Qt.Key_Tab); at.push(nameOf(focused())) }
            compare(at, ["Mute these notifications", "Dismiss", "More info", "Deny", "View Lobby"])
            t.lobby = [ann, ben]
            on("View Lobby")
            keyClick(Qt.Key_Backtab)
            on("Dismiss", "several: neither More info nor Deny")
        }
        function test_enter_and_space_act_once() {
            const t = make([ann], true)
            tabTo("More info")
            keyClick(Qt.Key_Return)
            tabTo("Send message to lobby participants")
            keyClick(Qt.Key_Space)
            tabTo("Deny")
            keyClick(Qt.Key_Enter)
            tabTo("Admit")
            keyClick(Qt.Key_Space)
            compare(t.log, ["view", "chat", "deny a", "admit a"])
        }

        // The one who waited goes and another is first: Enter doesn't admit
        // the other.
        function test_someone_else_first_takes_the_focus_off_admit() {
            const t = make([ann])
            tabTo("Admit")
            t.lobby = [ben]
            on("More info")
            keyClick(Qt.Key_Return)
            compare(t.log, ["view"])
            tabTo("Deny")
            t.lobby = [ben, ann]
            on("View Lobby")
            keyClick(Qt.Key_Return)
            compare(t.log, ["view", "view"])
        }
        function test_more_info_goes_to_view_lobby() {
            const t = make([ann])
            tabTo("More info")
            t.lobby = [ann, ben]
            on("View Lobby")
            t.lobby = [ann]
            on("More info")
        }
        function test_the_last_one_admitted_gives_the_focus_back() {
            const t = make([ann])
            tabTo("Admit")
            keyClick(Qt.Key_Return)
            t.lobby = []
            verify(!t.visible)
            on("before")
        }
        function test_dismiss_gives_the_focus_back() {
            const t = make([ann])
            tabTo("Dismiss")
            keyClick(Qt.Key_Space)
            verify(!t.visible)
            on("before")
        }
        function test_mute_then_undo_then_mute_and_dismiss() {
            const t = make([ann])
            tabTo("Mute these notifications")
            keyClick(Qt.Key_Return)
            verify(t.muted && t.confirming)
            on("Undo")
            keyClick(Qt.Key_Return)
            verify(!t.muted && !t.confirming, "undone")
            on("Mute these notifications")
            keyClick(Qt.Key_Space)
            on("Undo")
            keyClick(Qt.Key_Tab)
            on("Dismiss")
            keyClick(Qt.Key_Return)
            verify(!t.visible && t.muted)
            on("before")
        }
        function findName(it, name) {
            if (it.visible && String(it.Accessible.name) === name) return it
            for (const c of it.children) { const f = findName(c, name); if (f) return f }
            return null
        }
    }
}
