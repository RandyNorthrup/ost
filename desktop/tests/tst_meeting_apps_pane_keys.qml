// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The in-meeting Apps pane by keyboard (MeetingAppsPane.qml, TASK-0857): the
// meeting's apps are one Tab stop with a grid's arrows, the apps to add one
// with Up / Down, Right into a row's links and Add; Enter or Space acts once;
// a list made anew keeps the focus on the same app; Close gives it back.
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 500
    height: 800

    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }) }) }
    Component.onCompleted: { Backends.core = backend }
    Ost.Theme { id: theme }

    AppHostBackend { id: appHost }
    // A Tab stop, the pane, a Tab stop.
    Component {
        id: hostC
        Item {
            width: 500; height: 800
            property alias before: beforeStop
            property alias pane: appsPane
            Item { id: beforeStop; objectName: "before"; activeFocusOnTab: true }
            Ost.MeetingAppsPane {
                id: appsPane
                property var log: []
                width: 360; height: 760
                th: theme; host: appHost; thread: "19:meeting"
                onClosed: { log = log.concat(["closed"]); visible = false }
                onOpenApp: t => log = log.concat(["open " + t.name])
                onAddApp: a => log = log.concat(["add " + a.name])
                onAppDetails: (id, view) => log = log.concat(["details " + id + (view ? " " + view : "")])
                onOpenLink: u => log = log.concat(["link " + u])
                onGetMoreApps: log = log.concat(["more"])
                onManageApps: log = log.concat(["manage"])
            }
            Item { objectName: "after"; activeFocusOnTab: true }
        }
    }

    TestCase {
        name: "MeetingAppsPaneKeys"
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

        function app(name, more) { return Object.assign({ id: "id-" + name, name: name, icon: "", short: "About " + name }, more || {}) }
        readonly property var alpha: app("Alpha", { privacy_url: "https://example.com/p", terms_url: "https://example.com/t" })
        function store(installed, addable) {
            appHost.agentStoreJson = JSON.stringify({ conversation: "19:meeting", mode: "tab", kind: "meetingPanel", loading: false,
                installed: installed.map(n => app(n, { meeting: true })), collections: [{ apps: addable, items: addable }] })
        }
        function make(installed, addable) {
            const h = createTemporaryObject(hostC, top)
            verify(h)
            h.before.forceActiveFocus()
            h.pane.open()
            store(installed, addable)
            waitForRendering(h.pane)
            compare(nameOf(focused()), "Search for apps", "the search box takes the keys at once, as before")
            compare(h.pane.addable.length, addable.length)
            return h.pane
        }
        function tabs(n) { for (let i = 0; i < n; i++) keyClick(Qt.Key_Tab) }
        function inView(p) {
            const y = focused().mapToItem(p, 0, 0).y
            verify(y >= 126 && y + focused().height <= p.height - 56, nameOf(focused()) + " in view, at " + y)
        }

        function test_the_stops_in_reading_order() {
            const p = make(["One", "Two"], [alpha, app("Beta")])
            for (const n of ["One", "Alpha", "Manage apps", "Get more apps", "after"]) { keyClick(Qt.Key_Tab); on(n) }
            keyClick(Qt.Key_Backtab)
            keyClick(Qt.Key_Return)
            keyClick(Qt.Key_Backtab)
            on("Manage apps")
            keyClick(Qt.Key_Space)
            compare(p.log, ["more", "manage"])
            for (const n of ["Alpha", "One"]) { keyClick(Qt.Key_Backtab); on(n) }
            keyClick(Qt.Key_Backtab)
            keyClick(Qt.Key_Backtab)
            on("Close")
            keyClick(Qt.Key_Return)
            compare(p.log, ["more", "manage", "closed"])
            on("before")
        }
        function test_the_grid_of_apps_and_see_all() {
            const names = ["A0", "A1", "A2", "A3", "A4", "A5", "A6", "A7", "A8", "A9", "A10"]
            const p = make(names, [])
            keyClick(Qt.Key_Tab)
            on("A0")
            keyClick(Qt.Key_Right)
            on("A1")
            keyClick(Qt.Key_Down)
            on("A4")
            keyClick(Qt.Key_Space)
            compare(p.log, ["add A4"])
            keyClick(Qt.Key_Left)
            keyClick(Qt.Key_Up)
            on("A0")
            keyClick(Qt.Key_End)
            on("A8")
            keyClick(Qt.Key_Tab)
            on("See all")
            keyClick(Qt.Key_Return)
            on("See less")
            keyClick(Qt.Key_Backtab)
            on("A8", "the app left")
            keyClick(Qt.Key_End)
            on("A10")
            keyClick(Qt.Key_Return)
            compare(p.log, ["add A4", "add A10"])
        }
        function test_a_row_and_what_is_in_it() {
            const p = make([], [alpha, app("Beta")])
            keyClick(Qt.Key_Tab)
            on("Alpha")
            compare(focused().Accessible.description, "About Alpha")
            keyClick(Qt.Key_Return)
            for (const n of ["Privacy", "Terms of use", "Permissions", "Add Alpha"]) { keyClick(Qt.Key_Right); on(n); keyClick(n === "Permissions" ? Qt.Key_Space : Qt.Key_Return) }
            compare(p.log, ["details id-Alpha", "link https://example.com/p", "link https://example.com/t", "details id-Alpha permissions", "add Alpha"])
            keyClick(Qt.Key_Right)
            on("Add Alpha", "the row's last")
            keyClick(Qt.Key_Left)
            on("Permissions")
            keyClick(Qt.Key_Down)
            on("Beta")
            keyClick(Qt.Key_Right)
            on("Permissions", "Beta has no other links")
            keyClick(Qt.Key_Left)
            on("Beta")
            keyClick(Qt.Key_Tab)
            on("Manage apps")
            keyClick(Qt.Key_Backtab)
            on("Beta")
        }
        // Another app gets added elsewhere, then this one: the list is made
        // anew each time.
        function test_a_list_made_anew_keeps_the_app() {
            const p = make([], [alpha, app("Beta"), app("Gamma")])
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_Down)
            on("Beta")
            store([], [app("Beta"), app("Gamma")])
            on("Beta")
            store([], [app("Gamma")])
            on("Gamma", "gone: the one in its place")
            store([], [])
            compare(nameOf(focused()), "Search for apps", "none left: the search box")
            verify(p.visible)
        }
        function test_the_focus_is_scrolled_into_view() {
            const many = []
            for (let i = 10; i < 30; i++) many.push(app("App " + i))
            const p = make([], many)
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_End)
            on("App 29")
            inView(p)
            keyClick(Qt.Key_Home)
            on("App 10")
            inView(p)
        }
        function test_clear_search() {
            const p = make([], [])
            keyClick(Qt.Key_A)
            keyClick(Qt.Key_Tab)
            on("Clear search")
            keyClick(Qt.Key_Space)
            compare(p.query, "")
            compare(nameOf(focused()), "Search for apps")
        }
        function find(it, name) {
            if (it.visible && String(it.Accessible.name) === name) return it
            for (const c of it.children) { const f = find(c, name); if (f) return f }
            return null
        }
        // A click on Add or on a link doesn't open the row's details too, and
        // what the keyboard reaches is what the mouse does.
        function test_clicks_as_before() {
            const p = make([], [alpha])
            for (const n of ["Add Alpha", "Privacy"]) mouseClick(find(p, n))
            mouseClick(find(p, "Alpha"), 40, 20)
            compare(p.log, ["add Alpha", "link https://example.com/p", "details id-Alpha"])
            keyClick(Qt.Key_Tab)
            on("Alpha")
        }
    }
}
