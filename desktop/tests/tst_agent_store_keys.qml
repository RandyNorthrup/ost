// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import com.ost.desktop
import "../qml" as Ost

// Add an agent and Add a tab by keyboard (AgentStore.qml, TASK-0857): the
// search box, the grid of apps, each collection's See all and cards, and the
// footer's buttons are a Tab stop each, the arrows going from app to app. See
// all goes to Back, and Back to that See all. Real key events, offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1000
    height: 720

    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ appPicture: "" }) }
    AppHostBackend { id: appHostBackend }
    Component.onCompleted: { Backends.core = backend; Backends.appHost = appHostBackend }

    Rectangle { id: opener; objectName: "opener"; width: 20; height: 20; activeFocusOnTab: true }
    Ost.AgentStore { id: store }

    KeyTestCase {
        id: t
        name: "AgentStoreKeys"
        property var opened: []
        property var tabApps: []
        property int answers: 0
        property int manages: 0
        property int stores: 0
        Connections {
            target: store
            function onOpenApp(id) { t.opened.push(id) }
            function onPickTabApp(app) { t.tabApps.push(app.id) }
            function onManageApps() { t.manages++ }
            function onGetMoreApps() { t.stores++ }
        }
        function apps(letter, n) { return Array.from({ length: n }, (_, i) => ({ id: letter + i, name: letter + i, short: "", icon: "" })) }
        function answer(installed, more) {
            appHostBackend.agentStoreJson = JSON.stringify({ conversation: "19:c", mode: store.mode, kind: store.kind, n: ++answers, installed: apps("I", installed),
                collections: [{ title: "First", apps: apps("F", 5) }, { title: "Second", apps: apps("S", 4) }].concat(more || []) })
            waitForRendering(top)
        }
        function start(installed) {
            opener.forceActiveFocus()
            store.show("19:c", false)
            tryVerify(() => store.opened)
            onStop("Search for agents and bots")
            answer(installed)
            store.flickRef.contentY = 0
        }
        function startTabs(installed) {
            opener.forceActiveFocus()
            store.showTabs("19:c", "chat", "")
            tryVerify(() => store.opened)
            onStop("Search for apps")
            answer(installed)
        }
        function init() { guard(); opened = []; tabApps = []; manages = stores = 0 }
        function cleanup() { guarded(); store.close(); tryVerify(() => !store.visible) }
        function seen() {
            const y = focused().mapToItem(store.flickRef, 0, 0).y
            return y >= 0 && y + focused().height <= store.flickRef.height
        }

        function test_tab_order() {
            start(2)
            tabs(["I0", "See all First", "F0", "See all Second", "S0", "Manage your apps", "Close", "Get more apps"])
            verify(!named(store.contentItem, "Clear search").length, "no Clear without a query")
            keyClick(Qt.Key_Tab)
            onStop("Search for agents and bots", "round")
            keyClick(Qt.Key_Backtab)
            on("Get more apps")
        }

        function test_the_arrows_and_enter() {
            start(12)
            tabs(["I0"])
            keyClick(Qt.Key_Right)
            on("I1")
            keyClick(Qt.Key_Down)
            on("I9", "eight to a row")
            keyClick(Qt.Key_Down)
            on("I9", "the last row")
            keyClick(Qt.Key_Left)
            on("I8")
            keyClick(Qt.Key_Up)
            on("I0")
            keyClick(Qt.Key_End)
            on("I11")
            keyClick(Qt.Key_Return)
            compare(opened, ["I11"])
            tabs(["See all First", "F0"])
            keyClick(Qt.Key_Down)
            on("F1")
            verify(seen(), "scrolled to")
            keyClick(Qt.Key_Space)
            compare(opened, ["I11", "F1"])
            tabs(["See all Second"])
            keyClick(Qt.Key_Backtab)
            on("F1", "back on the card left")
        }

        function test_see_all_and_back() {
            start(2)
            tabs(["I0", "See all First", "F0", "See all Second"])
            keyClick(Qt.Key_Return)
            compare(store.seeAll.title, "Second")
            on("Back")
            keyClick(Qt.Key_Backtab)
            on("S0")
            keyClick(Qt.Key_End)
            on("S3")
            verify(seen(), "scrolled to")
            keyClick(Qt.Key_Return)
            compare(opened, ["S3"])
            tabs(["Back", "Close", "Get more apps", "S3", "Back"])
            keyClick(Qt.Key_Space)
            compare(store.seeAll, null)
            on("See all Second", "back where it was opened")
            verify(seen(), "in sight")
        }

        // Far down the page, longer than the list See all showed.
        function test_back_to_a_see_all_far_down() {
            start(2)
            answer(2, ["T", "U", "V"].map(x => ({ title: x, apps: apps(x, 3) })))
            for (let i = 0; i < 30 && focusName() !== "See all V"; i++) keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_Return)
            on("Back")
            waitForRendering(top)
            keyClick(Qt.Key_Return)
            on("See all V")
            // (From the next frame on: the list is laid out only then.)
            tryVerify(() => seen(), 1000, "in sight")
        }

        function test_search_results_and_clear() {
            start(2)
            for (const c of "pol") keyClick(c)
            const found = list => { appHostBackend.agentSearchJson = JSON.stringify({ query: "pol", results: list }); waitForRendering(top) }
            found(apps("R", 4))
            tabs(["Clear search", "R0"])
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Down)
            on("R2")
            found([{ id: "new", name: "New", short: "", icon: "" }].concat(apps("R", 4)))
            on("R2", "with its app")
            keyClick(Qt.Key_Up)
            on("R1", "on from its new place")
            found(apps("R", 1))
            on("R0", "gone: the one in its place")
            found([])
            onStop("Search for agents and bots", "none left")
            tabs(["Clear search"])
            keyClick(Qt.Key_Return)
            onStop("Search for agents and bots")
            compare(store.query, "")
            compare(opened, [])
        }

        // Add a tab: See all in the grid shows the rest; the keyboard stays on
        // the button, now See less.
        function test_a_tabs_grid() {
            startTabs(10)
            tabs(["I0"])
            keyClick(Qt.Key_Right)
            keyClick(Qt.Key_Return)
            compare(tabApps, ["I1"])
            keyClick(Qt.Key_End)
            on("See all")
            keyClick(Qt.Key_Return)
            compare(store.gridAll, true)
            on("See less")
            keyClick(Qt.Key_Left)
            on("I9")
            keyClick(Qt.Key_Right)
            keyClick(Qt.Key_Space)
            compare(store.gridAll, false)
            on("See all")
        }

        function test_the_footer() {
            start(0)
            keyClick(Qt.Key_Backtab)
            on("Get more apps")
            keyClick(Qt.Key_Return)
            compare(stores, 1)
            tryVerify(() => opener.activeFocus)
            start(0)
            for (let i = 0; i < 3; i++) keyClick(Qt.Key_Backtab)
            on("Manage your apps")
            keyClick(Qt.Key_Space)
            compare(manages, 1)
            tryVerify(() => !store.visible)
            start(0)
            for (let i = 0; i < 2; i++) keyClick(Qt.Key_Backtab)
            on("Close")
            keyClick(Qt.Key_Return)
            tryVerify(() => !store.visible)
            tryVerify(() => opener.activeFocus)
        }

        function test_esc_and_the_mouse() {
            start(2)
            const card = named(store.contentItem, "F1")
            compare(card.length, 1)
            mouseClick(card[0], 200, 40)
            compare(opened, ["F1"])
            onStop("Search for agents and bots", "a click leaves the focus")
            tabs(["I0"])
            keyClick(Qt.Key_Escape)
            tryVerify(() => !store.visible)
            tryVerify(() => opener.activeFocus)
        }
    }
}
