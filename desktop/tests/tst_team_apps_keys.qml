// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import com.ost.desktop
import "../qml" as Ost

// Manage team ▸ Apps by keyboard (TeamAppsView.qml, TASK-0857): the buttons
// above and the search box are a Tab stop each, the apps one, Up and Down
// along their ··· buttons; the webhook's dialog goes through its fields, Tab
// leaving the description. An app removed hands the keyboard to the next one.
// Real key events, offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1000
    height: 760

    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ appPicture: "" }) }
    ChatBackend { id: chatBackend }
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend; made.active = true }

    Rectangle { anchors.fill: parent; color: theme.surface }
    Rectangle { id: before; objectName: "before"; width: 20; height: 20; activeFocusOnTab: true }
    Loader {
        id: made
        active: false
        y: 30; width: 1000; height: 680
        sourceComponent: Ost.TeamAppsView { teamId: "team-1"; teamThread: "19:t"; owner: true }
    }
    Rectangle { id: after; objectName: "after"; y: 730; width: 20; height: 20; activeFocusOnTab: true }

    KeyTestCase {
        id: t
        name: "TeamAppsKeys"
        scene: top
        readonly property var v: made.item
        property int answers: 0
        property int stores: 0
        readonly property var three: [{ id: "a", name: "Alpha" }, { id: "b", name: "Beta" }, { id: "c", name: "Gamma" }]

        Connections { target: t.v; function onGetMoreApps() { t.stores++ } }

        function answer(op, data) {
            chatBackend.channelActionResult = JSON.stringify({ op: op, channel: v.scope, ok: true, data: data, n: ++answers })
            waitForRendering(v)
        }
        function asked(op) { return chatBackend.mockCalls.filter(c => c[1] === op) }
        /// Whose ··· the focus is on.
        function app() { return focusName() === "More options" ? focused().Accessible.description : "" }
        function init() {
            guard()
            theme.highContrast = false
            made.active = false
            made.active = true
            stores = 0
            before.forceActiveFocus()
            answer("team-apps", { apps: three })
            chatBackend.mockCalls = []
        }
        function toApps() {
            for (let i = 0; i < 5; i++) keyClick(Qt.Key_Tab)
            on("More options")
        }

        function test_tab_order() {
            tabs(["Get more apps", "Create an outgoing webhook", "Sort"])
            keyClick(Qt.Key_Tab)
            onStop("Find by name")
            tabs(["More options"])
            compare(app(), "Alpha")
            keyClick(Qt.Key_Tab)
            onStop("after", "the apps are one stop")
            keyClick(Qt.Key_Backtab)
            compare(app(), "Alpha")
            keyClick(Qt.Key_Backtab)
            onStop("Find by name")
        }

        function test_the_buttons_press_once() {
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_Return)
            compare(stores, 1)
            keyClick(Qt.Key_Space)
            compare(stores, 2)
            tabs(["Create an outgoing webhook", "Sort"])
            keyClick(Qt.Key_Space)
            compare([v.sorted, v.descending], [true, false])
            keyClick(Qt.Key_Return)
            compare(v.descending, true)
            on("Sort")
        }

        function test_the_arrows_and_an_apps_menu() {
            toApps()
            keyClick(Qt.Key_Down)
            compare(app(), "Beta")
            keyClick(Qt.Key_End)
            compare(app(), "Gamma")
            keyClick(Qt.Key_Down)
            compare(app(), "Gamma", "the last")
            keyClick(Qt.Key_Home)
            compare(app(), "Alpha")
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Tab)
            onStop("after")
            keyClick(Qt.Key_Backtab)
            compare(app(), "Beta", "back on the one left")
            const menu = v.rowMenuForTest()
            keyClick(Qt.Key_Return)
            tryVerify(() => menu.opened)
            compare(menu.app.name, "Beta")
            keyClick(Qt.Key_Escape)
            tryVerify(() => !menu.visible)
            on("More options")
            compare(app(), "Beta")
        }

        function test_removed_the_next_one_has_the_focus() {
            toApps()
            keyClick(Qt.Key_Down)
            const menu = v.rowMenuForTest()
            keyClick(Qt.Key_Space)
            tryVerify(() => menu.opened)
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Return)
            tryVerify(() => !menu.visible)
            compare(asked("team-app-remove").map(c => c[4]), ["b"])
            on("More options")
            answer("team-apps", { apps: three.filter(a => a.id !== "b") })
            on("More options")
            compare(app(), "Gamma", "the next one's button")
            answer("team-apps", { apps: three })
            compare(app(), "Gamma", "with it to its new place")
            answer("team-apps", { apps: [] })
            onStop("Find by name", "none left")
            compare(asked("team-app-remove").length, 1)
        }

        // A private channel with no app left shows Open app store in their place.
        function test_a_channels_last_app() {
            v.channelThread = "19:c"
            answer("channel-apps", { apps: [three[0]] })
            before.forceActiveFocus()
            tabs(["Get more apps", "Sort"])
            keyClick(Qt.Key_Tab)
            tabs(["More options"])
            answer("channel-apps", { apps: [] })
            on("Open app store")
            keyClick(Qt.Key_Return)
            compare(stores, 1)
            keyClick(Qt.Key_Tab)
            onStop("after", "the only stop")
        }

        function test_the_webhook_dialog() {
            tabs(["Get more apps", "Create an outgoing webhook"])
            keyClick(Qt.Key_Return)
            const d = v.webhookForTest()
            tryVerify(() => d.opened)
            onStop("Name")
            keyClick(Qt.Key_N)
            keyClick(Qt.Key_Tab)
            onStop("Callback URL")
            for (const c of "https://example.invalid") keyClick(c)
            keyClick(Qt.Key_Tab)
            onStop("Description")
            const text = focused()
            keyClick(Qt.Key_D)
            tabs(["Choose File"])
            compare(text.text, "d", "no tab typed")
            keyClick(Qt.Key_Backtab)
            onStop("Description")
            tabs(["Choose File", "Cancel", "Create"])
            keyClick(Qt.Key_Return)
            tryVerify(() => !d.visible)
            compare(asked("team-webhook").length, 1)
            compare(JSON.parse(asked("team-webhook")[0][4]).name, "n")
            on("Create an outgoing webhook", "back where it was opened")
            keyClick(Qt.Key_Space)
            tryVerify(() => d.opened)
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_Tab)
            tabs(["Choose File", "Cancel"])
            keyClick(Qt.Key_Tab)
            onStop("Name", "Create is off: no stop")
            keyClick(Qt.Key_Escape)
            tryVerify(() => !d.visible)
            on("Create an outgoing webhook")
            compare(asked("team-webhook").length, 1)
        }

        // High contrast draws primary buttons white: their outline is black.
        function test_the_outline_in_high_contrast() {
            v.channelThread = "19:c"
            answer("channel-apps", { apps: [] })
            theme.highContrast = true
            before.forceActiveFocus()
            tabs(["Open app store"])
            ringSeenOn(focused().color)
        }

        // An app's ··· on its row under the mouse: #1AEBFF, where the icon was
        // white (1.5 to 1, TASK-1280).
        function test_an_apps_button_on_its_row_in_high_contrast() {
            theme.highContrast = true
            toApps()
            const more = focused(), row = more.parent
            compare(faintInk(more), [], "at rest")
            mouseMove(row, row.width / 2, 32)
            tryVerify(() => Qt.colorEqual(row.color, theme.menuHover))
            compare(faintInk(more), [], "the row under the mouse")
            mouseMove(more, 16, 16)
            wait(30)
            compare(faintInk(more), [], "the button under the mouse")
        }

        function test_scrolls_to_the_focus() {
            v.height = 300
            answer("team-apps", { apps: Array.from({ length: 12 }, (_, i) => ({ id: "x" + i, name: "App " + String.fromCharCode(65 + i) })) })
            toApps()
            keyClick(Qt.Key_End)
            compare(app(), "App L")
            const y = focused().mapToItem(v, 0, 0).y
            verify(y >= 68 && y + focused().height <= v.height, "in sight: " + y)
        }

        function test_the_mouse_takes_no_focus() {
            const more = named(v, "More options")[1]
            mouseClick(more)
            const menu = v.rowMenuForTest()
            tryVerify(() => menu.opened)
            compare(menu.app.name, "Beta")
            menu.close()
            tryVerify(() => !menu.visible)
            onStop("before")
        }
    }
}
