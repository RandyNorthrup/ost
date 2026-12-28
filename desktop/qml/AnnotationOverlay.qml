// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import com.ost.desktop
import QtQuick.Window

// Teams' annotation window while you annotate your shared screen
// (annotation-app's CallingAnnotationContainer; docs/spec/content-sharing.md
// §4): a transparent, frameless, always-on-top window over the whole
// screen, kept out of what's shared, hosting Whiteboard's annotation board
// (screenSharer=1, the shared screen's size). Whiteboard's toolbar asks for
// "click-through" (startClickThroughMode [toolbar]): then only its toolbar
// takes the pointer and the rest goes to the windows below, as Teams'
// window shrinking to the toolbar does.
//
// Until the board is there (Whiteboard's loadingCallback with success, or
// its toolbar asking for click-through) the window takes no pointer at
// all, so nothing on the screen is blocked while it loads. When the board
// fails (to load, or later), or hasn't loaded within loadLimit, it gives
// up: failed(), and the call window stops Annotate and says so
// (TASK-1151; Teams' own window keeps the share's bounds and stays when
// the board fails).
Window {
    id: win
    // A call's window goes on as it is when the account changes: its popups
    // stay (ost_close_popups_for_account, Codex on #976).
    readonly property bool keepsAccount: true
    title: "OST annotation"
    color: "transparent"
    flags: Qt.FramelessWindowHint | Qt.WindowStaysOnTopHint | Qt.Tool
    /// The board's address with Teams' parameters.
    property string frameUrl: ""
    property string thread: ""
    property string meetingTitle: ""
    signal boardReported(string url, var passThrough)
    property bool layered: false
    /// The board is there: the window takes the pointer as Whiteboard asks.
    property bool boardLoaded: false
    /// Whiteboard's click-through toolbar ({x, y, width, height}), or null
    /// for the whole window: applied once the board is there.
    property var clickThrough: null
    /// How long the board has to load (ms) before Annotate gives up.
    property int loadLimit: 60000
    /// The board didn't load (Whiteboard's failure, or loadLimit passed).
    signal failed(string reason)
    property bool gaveUp: false
    /// Whiteboard said it initialized (notifySuccess).
    property bool appSucceeded: false
    Component.onCompleted: {
        const s = screen || Application.screens[0]
        x = s.virtualX; y = s.virtualY; width = s.width; height = s.height
        layered = Backends.core.prepareAnnotationOverlay(title)
    }
    // Nowhere (a negative size) before the board is there and once given
    // up; else the toolbar in click-through mode, or the whole window (a 0
    // size).
    function applyInputRegion() {
        if (!boardLoaded || gaveUp) { Backends.core.setWindowInputRegion(title, 0, 0, -1, -1); return }
        const t = clickThrough || {}
        Backends.core.setWindowInputRegion(title, Math.round(t.x || 0), Math.round(t.y || 0), Math.round(t.width || 0), Math.round(t.height || 0))
    }
    function boardThere() {
        if (boardLoaded || gaveUp) return
        loadTimer.stop()
        boardLoaded = true
        applyInputRegion()
    }
    // Whiteboard's failure gives up at any time, the board there or not
    // (a broken board mustn't keep taking every click); the time limit
    // only runs until it's there. Once: the window takes no pointer again.
    function giveUp(reason) {
        if (gaveUp) return
        loadTimer.stop()
        gaveUp = true
        Backends.core.setWindowInputRegion(title, 0, 0, -1, -1)
        console.warn("APPHOST Whiteboard annotation board " + (boardLoaded ? "failed: " : "not loaded: ") + reason)
        failed(reason)
    }
    onVisibleChanged: if (visible) {
        Backends.core.excludeWindowFromCapture(title)
        applyInputRegion()
        if (!boardLoaded && !gaveUp) loadTimer.restart()
    }
    Timer { id: loadTimer; interval: win.loadLimit; onTriggered: if (!win.boardLoaded) win.giveUp("time limit") }
    WebApp {
        id: board
        anchors.fill: parent
        transparentPage: true
        showHeader: false
        appName: "Whiteboard"
        appId: "95de633a-083e-42f5-b444-a4295d8e9314"
        location: win.meetingTitle
        home: win.frameUrl
        teamsHost: true
        deepNaa: false
        frameContext: "meetingStage"
        hostThread: win.thread
        hostContext: ({ entityId: "", subEntityId: "" })
        // A failure the host itself finds (Whiteboard blocked by the
        // organization) comes with no event; it comes before the app runs.
        // WebApp adds an event's name to hostEvents before it emits the
        // event: checked after it (Qt.callLater), so the event's own
        // failure, with its reason, comes first.
        onHostEventsChanged: if (!win.appSucceeded && hostEvents.indexOf("failure") >= 0) Qt.callLater(() => { if (win && !win.appSucceeded) win.giveUp("failure") })
        onHostEvent: (name, json) => {
            let r = {}
            try { r = JSON.parse(json) } catch (e) {}
            if (name === "whiteboardUrl" && r.url) win.boardReported(r.url, r.passThrough)
            // Whiteboard's loadingCallback: the board loaded, or not.
            else if (name === "loading") { if (r.success) win.boardThere(); else win.giveUp("loading " + (r.error || "failed")) }
            else if (name === "success") win.appSucceeded = true
            // Whiteboard's notifyFailure after its notifySuccess: Teams'
            // app host ignores it (its state machine allows failure only
            // while loading: "Not allowed to process notify failure
            // event"), so it doesn't break the board. Every other failure
            // gives up, the board there or not.
            else if (name === "failure") {
                if (win.appSucceeded && r.reason !== "address" && r.reason !== "ssrToken")
                    console.info("APPHOST Whiteboard failure after success, ignored as Teams does: " + (r.reason || ""))
                else win.giveUp("failure " + (r.reason || ""))
            }
            // Whiteboard's click-through: only its toolbar keeps the pointer
            // (its toolbar is drawn: the board is there).
            else if (name === "startClickThroughMode" || name === "stopClickThroughMode") {
                win.clickThrough = name === "startClickThroughMode" ? (r.toolbar || {}) : null
                if (win.boardLoaded) win.applyInputRegion(); else win.boardThere()
            }
        }
    }
}
