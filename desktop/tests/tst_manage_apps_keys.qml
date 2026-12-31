// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import com.ost.desktop
import "../qml" as Ost

// Manage your apps by keyboard (ManageAppsView.qml, TASK-0857): Back, the
// toolbar and Find by name are a Tab stop each, the apps one: Up and Down
// through them and an opened one's places, Right to an app's ···, Left back.
// Real key events, offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1200
    height: 800

    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ appPicture: "" }) }
    AppHostBackend { id: appHostBackend }
    Component.onCompleted: { Backends.core = backend; Backends.appHost = appHostBackend; made.active = true }

    Rectangle { id: before; objectName: "before"; width: 20; height: 20; activeFocusOnTab: true }
    Loader {
        id: made
        active: false
        y: 30; width: 1200; height: 700
        sourceComponent: Ost.ManageAppsView {}
    }
    Rectangle { id: after; objectName: "after"; y: 760; width: 20; height: 20; activeFocusOnTab: true }

    KeyTestCase {
        id: t
        name: "ManageAppsKeys"
        scene: top
        readonly property var v: made.item
        property int backs: 0
        property int stores: 0
        property var viewed: []

        Connections {
            target: t.v
            function onBack() { t.backs++ }
            function onGetMoreApps() { t.stores++ }
            function onViewDetails(id) { t.viewed.push(id) }
        }
        function app(id, name, personal, teams) {
            return { id: id, name: name, developer: "Maker", icon: "", link: "https://example.invalid/" + id, personal: personal, teams: (teams || []).map(x => ({ thread: "19:" + x, name: x })) }
        }
        function three() { return [app("p", "Polls", true, ["Design", "Ops"]), app("w", "Whiteboard", false, ["Ops"]), app("z", "Zoo", true)] }
        function answer(apps) { appHostBackend.storeReply(v.call, JSON.stringify({ apps: apps })); waitForRendering(v) }
        function asked(op) { return appHostBackend.mockCalls.filter(c => c[1] === op) }
        /// The stop, and what it is about.
        function at() { const d = focused().Accessible.description; return focusName() + (d ? " / " + d : "") }
        function init() {
            guard()
            theme.highContrast = false
            made.active = false
            made.active = true
            backs = stores = 0
            viewed = []
            before.forceActiveFocus()
            answer(three())
            appHostBackend.mockCalls = []
        }
        function toApps() {
            for (let i = 0; i < 6; i++) keyClick(Qt.Key_Tab)
            on("Polls")
        }

        function test_tab_order() {
            tabs(["Back", "Get more apps", "Upload an app", "Sort"])
            keyClick(Qt.Key_Tab)
            onStop("Find by name")
            tabs(["Polls"])
            keyClick(Qt.Key_Tab)
            onStop("after", "the apps are one stop")
            keyClick(Qt.Key_Backtab)
            on("Polls")
            keyClick(Qt.Key_Backtab)
            onStop("Find by name")
        }

        function test_the_header_presses_once() {
            tabs(["Back"])
            keyClick(Qt.Key_Return)
            compare(backs, 1)
            tabs(["Get more apps"])
            keyClick(Qt.Key_Space)
            compare(stores, 1)
            keyClick(Qt.Key_Return)
            compare(stores, 2)
            tabs(["Upload an app", "Sort"])
            keyClick(Qt.Key_Return)
            tryVerify(() => focusName() === "Recently used", 1000, "the menu, on its first row")
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Return)
            compare(v.sort, "az")
            on("Sort", "the menu gives the focus back")
        }

        function test_an_app_opens_and_its_places() {
            toApps()
            keyClick(Qt.Key_Down)
            on("Whiteboard")
            keyClick(Qt.Key_Up)
            keyClick(Qt.Key_Return)
            verify(v.expanded.p, "Enter opens it")
            on("Polls")
            keyClick(Qt.Key_Down)
            on("Remove")
            compare(at(), "Remove / Personal app")
            keyClick(Qt.Key_Down)
            compare(at(), "Remove / Design")
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Down)
            on("Whiteboard", "on to the next app")
            keyClick(Qt.Key_Home)
            keyClick(Qt.Key_Space)
            verify(!v.expanded.p, "Space closes it")
            keyClick(Qt.Key_Down)
            on("Whiteboard", "a closed app's places are passed over")
        }

        function test_an_apps_menu() {
            toApps()
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Right)
            on("More options")
            compare(at(), "More options / Whiteboard")
            keyClick(Qt.Key_Down)
            compare(at(), "More options / Zoo", "Down keeps to the column")
            keyClick(Qt.Key_Return)
            tryVerify(() => focusName() === "View details")
            keyClick(Qt.Key_Escape)
            on("More options")
            compare(at(), "More options / Zoo")
            keyClick(Qt.Key_Space)
            tryVerify(() => focusName() === "View details")
            keyClick(Qt.Key_Return)
            compare(viewed, ["z"])
            on("More options")
            keyClick(Qt.Key_Left)
            on("Zoo")
            verify(!v.expanded.z, "none of it opened the app")
        }

        function test_removed_from_a_place() {
            toApps()
            keyClick(Qt.Key_Return)
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Down)
            compare(at(), "Remove / Design")
            keyClick(Qt.Key_Return)
            compare(asked("uninstall").length, 0, "Teams asks first")
            tabs(["Cancel", "Remove"])
            keyClick(Qt.Key_Return)
            compare(asked("uninstall").map(c => JSON.parse(c[3])), [{ app: "p", thread: "19:Design" }])
            on("Remove", "the question closed")
            const left = three()
            left[0].teams = left[0].teams.filter(x => x.name !== "Design")
            appHostBackend.storeReply(v.call + ":rm", "{}")
            answer(left)
            on("Remove")
            compare(at(), "Remove / Ops", "the next place's")
            answer(left.slice(1))
            on("Zoo", "the app gone: the row in its place")
            answer([])
            onStop("Find by name", "none left")
        }

        function test_an_app_above_opened_by_the_mouse() {
            toApps()
            keyClick(Qt.Key_Down)
            mouseClick(named(v, "Polls")[0], 300, 20)
            verify(v.expanded.p)
            on("Whiteboard", "a click takes no focus")
            keyClick(Qt.Key_Down)
            on("Zoo", "on from its new place")
            keyClick(Qt.Key_Up)
            keyClick(Qt.Key_Up)
            compare(at(), "Remove / Ops")
            mouseClick(named(v, "Polls")[0], 300, 20)
            on("Polls", "closed around the keyboard: its app")
            keyClick(Qt.Key_Down)
            on("Whiteboard")
        }

        function test_upload_an_app() {
            tabs(["Back", "Get more apps", "Upload an app"])
            keyClick(Qt.Key_Return)
            tabs(["Close", "Submit an app to your org", "Close"])
            keyClick(Qt.Key_Space)
            on("Upload an app", "back where it was opened")
            keyClick(Qt.Key_Space)
            tabs(["Close"])
            keyClick(Qt.Key_Escape)
            on("Upload an app")
        }

        // High contrast fills a button and an app's row under the mouse with
        // #1AEBFF, where their icons and texts were white (1.5 to 1,
        // TASK-1280).
        function test_icons_and_texts_under_the_mouse_in_high_contrast() {
            theme.highContrast = true
            const faint = []
            const look = (it, what) => {
                mouseMove(it, 10, it.height / 2)
                wait(30)
                for (const ink of faintInk(it)) faint.push(what + ": " + ink)
            }
            const button = name => named(v, name)[0]
            for (const name of ["Back", "Upload an app", "Sort"]) look(button(name), name)
            toApps()
            keyClick(Qt.Key_Return)
            look(focused(), "an app")
            look(button("More options"), "its ···")
            look(button("Remove"), "a place's Remove")
            keyClick(Qt.Key_Tab, Qt.ShiftModifier)
            before.forceActiveFocus()
            tabs(["Back", "Get more apps", "Upload an app"])
            keyClick(Qt.Key_Return)
            tabs(["Close"])
            look(focused(), "Close")
            tabs(["Submit an app to your org"])
            look(focused(), "Submit an app")
            compare(faint, [], "under 3 to 1")
        }

        function test_scrolls_to_the_focus() {
            v.height = 330
            const many = Array.from({ length: 30 }, (_, i) => app("x" + i, "App " + i, true, ["T1", "T2", "T3", "T4", "T5"]))
            answer(many)
            before.forceActiveFocus()
            for (let i = 0; i < 6; i++) keyClick(Qt.Key_Tab)
            const seen = () => { const y = focused().mapToItem(v, 0, 0).y; return y >= 117 && y + focused().height <= v.height }
            keyClick(Qt.Key_End)
            on("App 29")
            verify(seen(), "End")
            keyClick(Qt.Key_Return)
            for (let i = 0; i < 6; i++) keyClick(Qt.Key_Down)
            compare(at(), "Remove / T5")
            verify(seen(), "a place in a tall app")
            answer(many)
            compare(at(), "Remove / T5")
            verify(seen(), "still after they come anew")
            keyClick(Qt.Key_Home)
            on("App 0")
            verify(seen(), "Home")
        }
    }
}
