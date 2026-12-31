// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// qml-test-screens: {"screens":[{"name":"DP-1","x":0,"y":0,"width":1600,"height":900},{"name":"DP-2","x":1600,"y":0,"width":1920,"height":1080}]}

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost
import "../qml/work_area.mjs" as WorkArea

// A call's small windows and its share go by their own monitor (TASK-1251),
// here with two side by side, where Qt's desktopAvailableWidth and
// desktopAvailableHeight say 3520 x 1080 on both: the compact call window in
// the corner of the call window's monitor and inside it when dragged, the
// suggestion under it, the sizes sent with a share, and Annotate's window
// over the monitor that is shared. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 400; height: 300
    Ost.Theme { id: theme }
    readonly property var coreReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy" }), shareGate: JSON.stringify({ enabled: true, tip: "" }) })
    Backend { id: backend; mockReturns: top.coreReturns }
    ChatBackend { id: chatBackend }
    CallBackend { id: callBackend; mockReturns: ({ phoneNumberCheck: JSON.stringify({ enabled: false }), contentBoardFrameUrl: "https://example.invalid/annotation-board" }) }
    SettingsBackend { id: settingsBackend }
    FilesBackend { id: filesBackend }
    AppHostBackend { id: appHostBackend }
    CalendarBackend { id: calendarBackend }
    QtObject { id: window; property var appTheme: theme; property bool callsDark: false; property var syncedProps: ({}); property bool zoomShortcuts: false }
    Ost.VideoEffectsState { id: videoEffects }
    QtObject { id: avatarHost; property var app: ({}) }
    Component.onCompleted: {
        Backends.core = backend; Backends.chat = chatBackend; Backends.call = callBackend
        Backends.settings = settingsBackend; Backends.files = filesBackend; Backends.appHost = appHostBackend; Backends.calendar = calendarBackend
    }

    // A monitor whose place and size change while it's in use.
    QtObject { id: monitor; property string name: "DP-9"; property int virtualX: 0; property int virtualY: 0; property int width: 1920; property int height: 1080; property int desktopAvailableWidth: 1920; property int desktopAvailableHeight: 1040 }
    // The work area's height each time it's asked for.
    QtObject { id: panelTool; property var heights: [1040, 860, 840, 800, 780]; function workArea(name) { return Qt.rect(0, 0, 1280, heights.shift()) } }

    TestCase {
        name: "CallMonitorWorkArea"
        when: windowShown

        readonly property var dp1: Qt.application.screens[0]
        readonly property var dp2: Qt.application.screens[1]
        /// Panels: 46 px at the left monitor's bottom; 32 px at the right
        /// one's top and 44 at its bottom.
        readonly property var panels: ({ workArea: name => name === "DP-1" ? Qt.rect(0, 0, 1600, 854) : Qt.rect(1600, 32, 1920, 1004) })

        // (One call window for all of them: making one takes seconds.)
        property var made: null
        function initTestCase() {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/CallWindow.qml"))
            compare(c.status, Component.Ready, c.errorString())
            made = c.createObject(top, { peer: "OST Test 1" })
            verify(made)
        }
        function cleanupTestCase() { made.destroy() }
        function callWindow(screen) {
            const cw = made.compactViewForTest()
            for (const tool of [made.windowToolForTest(), cw.windowToolForTest()]) tool.mockReturns = {}
            cw.layered = false; cw.dragged = false; cw.rightGap = 6.67; cw.bottomGap = 35
            made.sharing = false
            callBackend.callContentJson = "{}"
            made.screen = screen
            cw.screen = Qt.binding(() => made.screen)
            return made
        }
        function place(w) { return [w.screen.name, w.x, w.y] }

        // What the tests stand on.
        function test_0_the_two_monitors() {
            compare(Qt.application.screens.length, 2)
            for (const s of [dp1, dp2]) compare([s.desktopAvailableWidth, s.desktopAvailableHeight], [3520, 1080], s.name)
            compare([dp2.name, dp2.virtualX, dp2.virtualY, dp2.width, dp2.height], ["DP-2", 1600, 0, 1920, 1080])
        }

        function test_the_small_window_is_in_its_own_monitors_corner() {
            const w = callWindow(dp1), cw = w.compactViewForTest()
            compare(place(cw), ["DP-1", 1072, 617])
            w.screen = dp2
            compare(place(cw), ["DP-2", 1600 + 1392, 797])
            cw.windowToolForTest().mockReturns = panels
            compare(place(cw), ["DP-2", 1600 + 1392, 32 + 721], "between the panels")
            w.screen = dp1
            compare(place(cw), ["DP-1", 1072, 571], "above the panel")
        }

        // Shown on one monitor before, it still follows the call window to the
        // other: Qt 6.10 left it where it was, with a binding loop.
        function test_shown_before_it_still_follows() {
            failOnWarning(/Binding loop/)
            const w = callWindow(dp2), cw = w.compactViewForTest()
            cw.show()
            compare(place(cw), ["DP-2", 1600 + 1392, 797])
            cw.hide()
            w.screen = dp1
            compare(place(cw), ["DP-1", 1072, 617], "hidden")
            cw.show()
            compare(place(cw), ["DP-1", 1072, 617], "shown there")
            w.screen = dp2
            compare(place(cw), ["DP-2", 1600 + 1392, 797], "while it shows")
            cw.hide()
        }
        // A panel changed and Qt didn't hear of it.
        function test_shown_again_it_goes_by_the_panels_there_are() {
            const w = callWindow(dp1), cw = w.compactViewForTest()
            let panel = 46
            cw.windowToolForTest().mockReturns = { workArea: () => Qt.rect(0, 0, 1600, 900 - panel) }
            cw.show()
            compare(place(cw), ["DP-1", 1072, 571])
            panel = 100
            cw.hide()
            cw.show()
            compare(place(cw), ["DP-1", 1072, 517], "above the larger panel")
            cw.hide()
        }

        function margins(cw) { return cw.windowToolForTest().mockCalls.filter(c => c[0] === "layerPlace").pop() }
        function test_dragged_it_stays_on_its_monitor() {
            const w = callWindow(dp2), cw = w.compactViewForTest()
            cw.windowToolForTest().mockReturns = panels
            cw.layered = true
            cw.moveBy(-5000, -5000)
            compare(margins(cw), ["layerPlace", 2 | 8, 0, 0, 1920 - 521, 1004 - 248], "the monitor's far corner")
            compare(place(cw), ["DP-2", 1600, 32])
            cw.moveBy(100, 50)
            compare(margins(cw), ["layerPlace", 2 | 8, 0, 0, 1399 - 100, 756 - 50], "back by as much as the pointer")
            // The call window goes to the smaller monitor: the small one is
            // inside that one, and the next drag starts from where it is.
            cw.windowToolForTest().mockCalls = []
            w.screen = dp1
            compare(place(cw), ["DP-1", 0, 0])
            tryVerify(() => !!margins(cw), 1000, "placed on the smaller monitor")
            compare(margins(cw), ["layerPlace", 2 | 8, 0, 0, 1600 - 521, 854 - 248], "the smaller monitor's far corner")
            cw.moveBy(100, 50)
            compare(margins(cw), ["layerPlace", 2 | 8, 0, 0, 1079 - 100, 606 - 50], "from where it is")
            cw.moveBy(5000, 5000)
            compare(margins(cw), ["layerPlace", 2 | 8, 0, 0, 0, 0])
            compare(place(cw), ["DP-1", 1600 - 521, 854 - 248])
        }

        // Under X11 the window system drags it. Qt says the other monitor once
        // the window's middle is on that one, here with the call window's.
        function test_dragged_by_the_window_system_it_stays_there() {
            const w = callWindow(dp2), cw = w.compactViewForTest()
            cw.dragged = true
            cw.x = 1300; cw.y = 500
            w.screen = dp1
            wait(20)
            compare(place(cw), ["DP-1", 1300, 500], "on the other monitor")
            cw.place()
            compare(place(cw), ["DP-1", 1300, 500], "shown again")
            // Its monitor is unplugged: Qt gives it the one that is left.
            w.screen = dp2
            tryCompare(cw, "x", 1600 + 1392, 1000)
            compare(place(cw), ["DP-2", 1600 + 1392, 797], "back in the corner")
        }
        // Dragged to the other monitor, and that one is unplugged; the call
        // window stays where it is.
        function test_dragged_and_its_monitor_goes() {
            const w = callWindow(dp2), cw = w.compactViewForTest()
            cw.dragged = true
            cw.screen = dp1
            cw.x = 300; cw.y = 200
            wait(20)
            compare(place(cw), ["DP-1", 300, 200])
            cw.screen = dp2
            tryCompare(cw, "x", 1600 + 1392, 1000)
            compare(place(cw), ["DP-2", 1600 + 1392, 797], "back in the corner")
        }
        // The window is kept for the next call, its place isn't.
        function test_each_call_starts_in_the_corner_data() { return [{ tag: "moved by the window system", layered: false, over: "ended" }, { tag: "by its margins", layered: true, over: "" }] }
        function test_each_call_starts_in_the_corner(d) {
            const w = callWindow(dp1), cw = w.compactViewForTest()
            w.state = "connected"
            cw.layered = d.layered
            if (d.layered) cw.moveBy(-772, -417); else { cw.dragged = true; cw.x = 300; cw.y = 200 }
            compare(place(cw), ["DP-1", 300, 200], "dragged")
            // The same call: parked, back from a breakout room, let in from
            // the lobby.
            for (const s of ["parked", "connecting", "lobby"]) {
                w.state = s; w.state = "connected"
                compare(place(cw), ["DP-1", 300, 200], "back from " + s)
            }
            w.state = d.over
            compare(place(cw), ["DP-1", 1072, 617], "the call is over")
            w.state = "connecting"; w.state = "connected"
            compare(place(cw), ["DP-1", 1072, 617], "the next one")
            w.state = ""
        }
        // (While you share a screen it is Teams' gallery, 190 x 285.)
        function test_a_share_puts_it_back_in_the_corner() {
            const w = callWindow(dp1), cw = w.compactViewForTest()
            w.state = "connected"
            cw.dragged = true; cw.x = 300; cw.y = 200
            w.presentingState = { source: "screen", control: {} }
            share(w, "screen", { x: 0, y: 0, width: 1600, height: 900 })
            compare(place(cw).concat(cw.width, cw.height), ["DP-1", 1403, 580, 190, 285])
            cw.dragged = true; cw.x = 300; cw.y = 200
            w.sharing = false
            compare(place(cw), ["DP-1", 300, 200], "its end leaves it where it is")
            w.presentingState = { mode: "ContentOnly", control: {} }
            w.state = ""
        }
        function test_the_title_bar_hands_the_drag_to_the_window_system() {
            const cw = callWindow(dp1).compactViewForTest()
            cw.show()
            waitForRendering(cw.contentItem)
            mousePress(cw.contentItem, 200, 12)
            for (const x of [210, 230, 260]) mouseMove(cw.contentItem, x, 12, 20, Qt.LeftButton)
            verify(cw.dragged)
            mouseRelease(cw.contentItem, 260, 12)
            cw.hide()
        }

        function test_the_suggestion_is_centred_on_that_monitor() {
            const w = callWindow(dp2)
            w.showMonitorSuggestion()
            const s = w.monitorSuggestionForTest()
            compare(place(s), ["DP-2", 1600 + Math.round((1920 - s.width) / 2), 70])
            s.windowTool.mockReturns = panels
            compare(place(s), ["DP-2", 1600 + Math.round((1920 - s.width) / 2), 32 + 70], "70 px below the panel")
            w.closeMonitorSuggestion()
            w.screen = dp1
            w.showMonitorSuggestion()
            compare(place(w.monitorSuggestionForTest()), ["DP-1", Math.round((1600 - s.width) / 2), 70])
            w.closeMonitorSuggestion()
        }

        // `source` shared from a call window on the left monitor; `at` is
        // where the portal says the shared screen is.
        function share(w, source, at) {
            backend.mockReturns = Object.assign({ sharedSourceType: source, sharedScreenJson: at ? JSON.stringify(at) : "" }, top.coreReturns)
            callBackend.mockCalls = []
            w.sharing = true
        }
        function sent() { return callBackend.mockCalls.filter(c => c[0] === "setShareScreen") }
        function test_a_share_sends_its_own_monitors_sizes_data() {
            return [
                { tag: "the call window's own monitor", source: "screen", at: { x: 0, y: 0, width: 1600, height: 900 }, plain: [1600, 900, 900, 1], panel: [1600, 900, 854, 1] },
                { tag: "the other one", source: "screen", at: { x: 1600, y: 0, width: 1920, height: 1080 }, plain: [1920, 1080, 1080, 1], panel: [1920, 1080, 1004, 1] },
                { tag: "a window", source: "window", at: null, plain: [1600, 900, 900, 1], panel: [1600, 900, 854, 1] },
            ]
        }
        function test_a_share_sends_its_own_monitors_sizes(d) {
            const w = callWindow(dp1)
            share(w, d.source, d.at)
            compare(sent(), [["setShareScreen"].concat(d.plain)])
            w.sharing = false
            w.windowToolForTest().mockReturns = panels
            share(w, d.source, d.at)
            compare(sent(), [["setShareScreen"].concat(d.panel)], "with panels")
        }

        function find(item, test) {
            if (test(item)) return item
            for (const k of item.children || []) { const f = find(k, test); if (f) return f }
            return null
        }
        function annotate(w) {
            callBackend.callContentJson = JSON.stringify({ mine: { content: { type: "annotation" } }, board: { url: "https://example.invalid/board" } })
            return find(w.contentItem, i => i instanceof Loader && i.item && i.item.title === "OST annotation").item
        }
        function told() {
            const t = JSON.parse(callBackend.mockCalls.filter(c => c[0] === "contentBoardFrameUrl").pop()[3])
            return [t.sharedScreenWidth, t.sharedScreenFullHeight]
        }
        function test_annotate_is_over_the_shared_monitor() {
            const w = callWindow(dp1)
            share(w, "screen", { x: 1600, y: 0, width: 1920, height: 1080 })
            const board = annotate(w)
            compare(place(board).concat(board.width, board.height), ["DP-2", 1600, 0, 1920, 1080])
            compare(told(), ["1920", "1080"])
        }
        // Where the portal doesn't say which monitor it is: the call window's
        // as the share began, and the board stays there when that one moves.
        function test_annotate_stays_when_the_call_window_moves() {
            const w = callWindow(dp1)
            share(w, "screen", null)
            const board = annotate(w)
            w.screen = dp2
            compare(place(board).concat(board.width, board.height), ["DP-1", 0, 0, 1600, 900])
            compare(told(), ["1600", "900"])
        }

        // A binding that asks for a monitor's work area asks again when the
        // monitor's place or size or a panel changes, though the answer is the
        // tool's.
        readonly property var followed: WorkArea.monitorWorkArea(panelTool, monitor)
        function test_a_binding_follows_the_monitor() {
            compare(followed.height, 1040)
            monitor.height = 900
            compare(followed.height, 860, "its size")
            monitor.virtualX = 1600
            compare(followed.height, 840, "its place")
            monitor.desktopAvailableHeight = 980
            compare(followed.height, 800, "a panel at its bottom")
            monitor.desktopAvailableWidth = 1880
            compare(followed.height, 780, "one at its side")
        }
    }
}
