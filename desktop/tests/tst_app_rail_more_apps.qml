// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtQuick.Controls.Basic
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The app rail's "View more apps" (AppRail.qml, TASK-0782), whose rows and
// tiles are the file's own inline components: the flyout opens beside its
// tile and inside the window, its rows draw what they stand for, a web
// app's row says the pointer is on it, a click opens it and closes the
// flyout, and a right click opens the row's menu.
Item {
    id: top
    width: 700
    height: 700

    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy" }), appPicture: "" }) }
    SettingsBackend { id: settingsBackend }
    CallBackend { id: callBackend }
    AppHostBackend { id: appHostBackend }
    Component.onCompleted: {
        Backends.core = backend; Backends.call = callBackend
        Backends.settings = settingsBackend; Backends.appHost = appHostBackend
        railMade.active = true
    }
    // (Main.qml's, which the rail reads by id.)
    QtObject { id: avatarHost; property var app: ({ outline: "" }) }
    Loader {
        id: railMade
        active: false
        sourceComponent: Ost.AppRail { width: 68; height: top.height }
    }
    readonly property Ost.AppRail rail: railMade.item as Ost.AppRail
    SignalSpy { id: hovered; target: top.rail; signalName: "appHovered" }

    TestCase {
        name: "AppRailMoreApps"
        when: windowShown

        readonly property var bad: /ReferenceError|TypeError|is not defined|Required property|Cannot assign|Unable to assign \[undefined\]/

        function init() { failOnWarning(bad); top.rail.closeMenusForTest(); hovered.clear() }
        function cleanup() { top.rail.closeMenusForTest() }
        /// The flyout's row that reads `label`.
        function row(item, label) {
            if (typeof item.warmUp === "function" && item.entry.label === label && item.visible) return item
            for (let i = 0; i < item.children.length; i++) { const f = row(item.children[i], label); if (f) return f }
            return null
        }
        function flyout() {
            top.rail.openFlyout()
            tryVerify(() => top.rail.flyoutStateForTest().open, 2000, "the flyout")
            tryVerify(() => top.rail.flyoutRowsForTest().length > 0, 2000, "its rows")
        }

        function test_the_rows_draw_and_open_their_apps() {
            flyout()
            // The first app that isn't pinned (after those that don't fit
            // the bar).
            const app = top.rail.flyoutEntries[0]
            const labels = top.rail.moreAppsFor("").filter(e => !e.divider).map(e => e.label)
            const rows = top.rail.flyoutRowsForTest().map(r => r.label)
            compare(rows, labels.slice(0, rows.length))
            verify(rows.indexOf(app.label) >= 0, "listed: " + rows)
            const win = top.rail.Window.window
            const r = row(win.Overlay.overlay, app.label)
            verify(r, "its row")
            compare([r.width, r.height], [269, 40])
            const at = r.mapToItem(win.contentItem, 0, 0)
            verify(at.x >= top.rail.width, "beside the rail")
            verify(at.y >= 0 && at.y + r.height <= win.height, "inside the window")
            // The pointer on it: Main loads Qt WebEngine ahead.
            mouseMove(r, 60, 20)
            tryCompare(hovered, "count", 1)
            compare(hovered.signalArguments[0][0], app.key)
            verify(top.rail.current !== app.key)
            mouseClick(r, 60, 20)
            compare(top.rail.current, app.key)
            tryVerify(() => !top.rail.flyoutStateForTest().open, 2000, "closed by the pick")
        }

        function test_a_rows_menu_opens_beside_it_in_the_window() {
            flyout()
            const app = top.rail.flyoutEntries[0]
            const labels = top.rail.flyoutMenuForTest(app.key).filter(l => l !== "|")
            verify(labels.length > 0, "the app has a menu")
            const win = top.rail.Window.window
            const r = row(win.Overlay.overlay, app.label)
            const at = r.mapToItem(win.contentItem, 60, 20)
            mouseClick(r, 60, 20, Qt.RightButton)
            tryVerify(() => !!menu(), 2000, "the row's menu")
            const m = menu()
            compare(Math.round(m.x), Math.round(at.x))
            verify(m.y >= 0 && m.y + m.implicitHeight <= win.height + 0.5, "inside the window")
            compare(m.items.filter(e => !e.separator).map(e => e.label), labels)
        }
        /// The open menu of a row.
        function menu() {
            for (let i = 0; i < top.rail.resources.length; i++) {
                const o = top.rail.resources[i]
                if (o.entries !== undefined && o.items !== undefined && o.opened) return o
            }
            return null
        }
    }
}
