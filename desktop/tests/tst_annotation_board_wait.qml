// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Annotate's window waits for its board (AnnotationOverlay.qml, TASK-1151):
// until Whiteboard says the board loaded (its loadingCallback, or its
// toolbar asking for click-through) the window takes no pointer at all (an
// input region of a negative size: nowhere), so clicks reach the windows
// below while it loads. Then it takes the pointer as Whiteboard asks: the
// whole window, or only the toolbar in click-through mode, including a
// click-through asked for before. When the board fails to load (Whiteboard's
// loadingCallback without success, a failure event, a failure the host
// finds) or hasn't loaded within the time limit, the window gives up once;
// the call window then drops it at once, stops Annotate and shows Teams'
// content error. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 400; height: 300
    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }), shareGate: JSON.stringify({ enabled: true, tip: "" }) }) }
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

    Component { id: overlayComponent; Ost.AnnotationOverlay { visible: false } }

    TestCase {
        name: "AnnotationBoardWait"
        when: windowShown

        function find(item, test) {
            if (!item) return null
            if (test(item)) return item
            const kids = item.children || []
            for (let i = 0; i < kids.length; ++i) { const f = find(kids[i], test); if (f) return f }
            return null
        }
        function boardOf(win) { return find(win.contentItem, i => i.appName === "Whiteboard") }
        // Where the window was told to take the pointer, in order.
        function regions() { return backend.mockCalls.filter(c => c[0] === "setWindowInputRegion").map(c => c.slice(2).join()) }
        function shown(props) {
            backend.mockCalls = []
            const w = createTemporaryObject(overlayComponent, top, props || {})
            verify(w)
            const seen = []
            w.failed.connect(r => seen.push(r))
            w.visible = true
            verify(boardOf(w), "the board's WebApp")
            return { win: w, board: boardOf(w), failed: seen }
        }
        function event(o, name, value) { o.board.hostEvent(name, JSON.stringify(value)) }

        function test_no_pointer_until_the_board_is_there() {
            const o = shown()
            compare(regions(), ["0,0,-1,-1"], "nowhere while the board loads")
            event(o, "readyForUrl", {})
            event(o, "whiteboardUrl", { url: "https://example.invalid/board", passThrough: null })
            compare(regions(), ["0,0,-1,-1"], "still nowhere before the board says it loaded")
            event(o, "loading", { success: true, error: "" })
            compare(regions(), ["0,0,-1,-1", "0,0,0,0"], "the whole window once it loaded")
            compare(o.failed, [])
        }

        function test_its_click_through_follows_whiteboard_once_the_board_is_there() {
            const o = shown()
            event(o, "loading", { success: true, error: "" })
            event(o, "startClickThroughMode", { toolbar: { x: 10.4, y: 20, width: 300, height: 48 } })
            event(o, "stopClickThroughMode", { toolbar: null })
            compare(regions(), ["0,0,-1,-1", "0,0,0,0", "10,20,300,48", "0,0,0,0"])
        }

        function test_a_toolbar_asking_for_click_through_means_the_board_is_there() {
            const o = shown({ loadLimit: 100 })
            event(o, "startClickThroughMode", { toolbar: { x: 10, y: 20, width: 300, height: 48 } })
            compare(regions(), ["0,0,-1,-1", "10,20,300,48"])
            wait(250)
            compare(o.failed, [], "no time limit once the board is there")
        }

        function test_a_board_that_fails_to_load_gives_up_once() {
            const o = shown()
            event(o, "loading", { success: false, error: "no token" })
            compare(o.failed, ["loading no token"])
            event(o, "loading", { success: true, error: "" })
            event(o, "failure", { reason: "late" })
            compare(o.failed, ["loading no token"], "once")
            compare(regions(), ["0,0,-1,-1", "0,0,-1,-1"], "never takes the pointer")
        }

        // A failure after the board was there gives up too (a broken board
        // mustn't keep taking every click), once, and the window takes no
        // pointer again, whatever Whiteboard asks after.
        function test_a_board_failing_after_it_loaded_gives_up_once() {
            const o = shown({ loadLimit: 100 })
            event(o, "loading", { success: true, error: "" })
            event(o, "startClickThroughMode", { toolbar: { x: 10, y: 20, width: 300, height: 48 } })
            event(o, "failure", { reason: "AuthFailed" })
            compare(o.failed, ["failure AuthFailed"])
            event(o, "stopClickThroughMode", { toolbar: null })
            event(o, "loading", { success: false, error: "late" })
            wait(250)
            compare(o.failed, ["failure AuthFailed"], "once, and no time limit after")
            compare(regions(), ["0,0,-1,-1", "0,0,0,0", "10,20,300,48", "0,0,-1,-1", "0,0,-1,-1"])
        }
        // Whiteboard's notifyFailure after its notifySuccess: Teams' app
        // host ignores it (failure only while loading), so it is ignored
        // here too; a failure before its success, or the host's own, isn't.
        function test_whiteboards_failure_after_its_success_is_ignored_as_teams_does() {
            const o = shown()
            event(o, "success", {})
            event(o, "loading", { success: true, error: "" })
            o.board.hostEvents = ["success", "failure"]
            event(o, "failure", { reason: "Other" })
            compare(o.failed, [], "ignored")
            compare(regions(), ["0,0,-1,-1", "0,0,0,0"])
            event(o, "loading", { success: false, error: "board gone" })
            compare(o.failed, ["loading board gone"], "the board's own failure still gives up")
        }
        function test_a_failed_load_after_the_toolbar_counted_gives_up() {
            const o = shown()
            event(o, "startClickThroughMode", { toolbar: { x: 10, y: 20, width: 300, height: 48 } })
            event(o, "loading", { success: false, error: "no board" })
            compare(o.failed, ["loading no board"])
            compare(regions(), ["0,0,-1,-1", "10,20,300,48", "0,0,-1,-1"])
        }

        function test_whiteboards_failure_event_gives_up() {
            const o = shown()
            event(o, "failure", { reason: "ssrToken" })
            compare(o.failed, ["failure ssrToken"])
        }

        function test_a_failure_the_host_finds_gives_up() {
            const o = shown()
            o.board.hostEvents = ["failure"]
            tryCompare(o, "failed", ["failure"], 2000)
        }

        // WebApp's order for an event (hostBridge.event): its name into
        // hostEvents first, then the signal. The event's failure, with its
        // reason, is the one that gives up.
        function test_a_failure_events_reason_is_kept_in_webapps_order() {
            const o = shown()
            o.board.hostEvents = o.board.hostEvents.concat(["failure"])
            o.board.hostEvent("failure", JSON.stringify({ reason: "ssrToken" }))
            wait(50)
            compare(o.failed, ["failure ssrToken"])
        }
        // The window going (its deletion queued) before the deferred check
        // runs: nothing to do, and no TypeError from it.
        function test_a_host_failure_as_the_window_goes_is_quiet() {
            failOnWarning(/AnnotationOverlay\.qml.*(TypeError|of null|is not a function)/)
            const o = shown()
            o.win.destroy()
            o.board.hostEvents = ["failure"]
            wait(100)
        }

        function test_a_board_not_there_within_the_time_limit_gives_up() {
            const o = shown({ loadLimit: 100 })
            tryVerify(() => o.failed.length > 0, 3000, "gives up at the time limit")
            compare(o.failed, ["time limit"])
            compare(regions(), ["0,0,-1,-1", "0,0,-1,-1"])
        }

        function test_a_board_there_in_time_stops_the_time_limit() {
            const o = shown({ loadLimit: 150 })
            event(o, "loading", { success: true, error: "" })
            wait(350)
            compare(o.failed, [])
        }

        // The call window: Annotate on over our shared screen makes the
        // window; its board failing drops it at once, stops Annotate, and
        // shows Teams' "Can't display content" until dismissed.
        function visibleTexts(item, out) {
            if (!item || item.visible === false) return out
            if (typeof item.text === "string" && item.text !== "") out.push(item.text)
            for (let i = 0; i < item.children.length; ++i) visibleTexts(item.children[i], out)
            return out
        }
        function test_the_call_window_stops_annotate_and_says_so() {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/CallWindow.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const w = createTemporaryObject(c, top, {})
            verify(w)
            callBackend.callContentJson = JSON.stringify({ mine: { content: { type: "annotation" } }, board: { url: "https://example.invalid/board" } })
            w.sharing = true
            verify(w.annotating)
            const loader = find(w.contentItem, i => i instanceof Loader && i.item && i.item.title === "OST annotation")
            verify(loader, "Annotate's window is made")
            const board = boardOf(loader.item)
            verify(board)
            const all = () => visibleTexts(w.contentItem, [])
            verify(all().indexOf("Can’t display content") < 0)
            callBackend.mockCalls = []
            board.hostEvent("loading", JSON.stringify({ success: false, error: "no token" }))
            compare(callBackend.mockCalls.filter(m => m[0] === "contentShareStop").length, 1, "Annotate stops")
            verify(!loader.active, "its window goes at once")
            verify(loader.item === null)
            verify(all().indexOf("Can’t display content") >= 0, JSON.stringify(all().filter(t => t.length < 60)))
            verify(all().indexOf("There was a problem displaying the content.") >= 0)
            // The board was there, then broke: the same. (A new Annotate
            // drops the last one's notice first.)
            callBackend.callContentJson = "{}"
            verify(w.annotationFailedNotice, "kept after Annotate ends")
            callBackend.callContentJson = JSON.stringify({ mine: { content: { type: "annotation" } }, board: { url: "https://example.invalid/board" } })
            verify(!w.annotationFailedNotice, "a new Annotate drops the last notice")
            verify(all().indexOf("Can’t display content") < 0)
            tryVerify(() => loader.active && loader.item !== null, 3000, "made again for the next Annotate")
            const board2 = boardOf(loader.item)
            board2.hostEvent("loading", JSON.stringify({ success: true, error: "" }))
            callBackend.mockCalls = []
            board2.hostEvent("failure", JSON.stringify({ reason: "AuthFailed" }))
            compare(callBackend.mockCalls.filter(m => m[0] === "contentShareStop").length, 1, "Annotate stops after a late failure")
            verify(!loader.active, "its window goes at once after a late failure")
            verify(all().indexOf("Can’t display content") >= 0)
            // Annotate ends (the session's state says so): a later Annotate
            // makes the window again.
            callBackend.callContentJson = "{}"
            verify(!w.annotating)
            callBackend.callContentJson = JSON.stringify({ mine: { content: { type: "annotation" } }, board: { url: "https://example.invalid/board" } })
            tryVerify(() => loader.active && loader.item !== null, 3000, "made again for the next Annotate")
            // Its board fails; the call ends with the notice up (the
            // window stays on its end screen); a new call drops it.
            boardOf(loader.item).hostEvent("failure", JSON.stringify({ reason: "AuthFailed" }))
            verify(w.annotationFailedNotice)
            callBackend.callContentJson = "{}"
            w.state = "connected"
            w.state = "ended"
            verify(w.annotationFailedNotice, "still up on the end screen")
            w.state = "calling"
            verify(!w.annotationFailedNotice, "a new call drops the last call's notice")
            verify(all().indexOf("Can’t display content") < 0)
            // A failure that comes once Annotate is already off (its window
            // on its way out): no notice, nothing stopped.
            callBackend.mockCalls = []
            w.annotationBoardFailed()
            verify(!w.annotationFailedNotice, "no notice once Annotate is off")
            compare(callBackend.mockCalls.filter(m => m[0] === "contentShareStop").length, 0)
        }

        // From the failure until Annotate is off no second window is made
        // over the screen, not even for a moment as the session's state
        // changes: the loader's address and the reset hang on the same
        // change, in no promised order. The next Annotate makes its own.
        function test_a_failed_board_makes_no_second_window() {
            const annotate = JSON.stringify({ mine: { content: { type: "annotation" } }, board: { url: "https://example.invalid/board" } })
            const made = () => backend.mockCalls.filter(m => m[0] === "prepareAnnotationOverlay").length
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/CallWindow.qml"))
            compare(c.status, Component.Ready, c.errorString())
            callBackend.callContentJson = "{}"
            const w = createTemporaryObject(c, top, {})
            verify(w)
            w.sharing = true
            backend.mockCalls = []
            callBackend.callContentJson = annotate
            compare(made(), 1, "Annotate's window is made")
            const loader = find(w.contentItem, i => i instanceof Loader && i.item && i.item.title === "OST annotation")
            verify(loader)
            boardOf(loader.item).hostEvent("loading", JSON.stringify({ success: false, error: "no token" }))
            compare(made(), 1, "none made as it fails")
            callBackend.callContentJson = "{}"
            verify(!w.annotating)
            wait(50)
            compare(made(), 1, "none made as Annotate goes off")
            verify(!loader.active)
            callBackend.callContentJson = annotate
            compare(made(), 2, "one for the next Annotate")
            verify(loader.active && loader.item !== null)
        }
    }
}
