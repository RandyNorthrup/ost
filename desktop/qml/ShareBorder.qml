// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtQuick.Window

// Teams' sharer border (measured on testpc1 2026-12-10, Teams desktop
// 26334 sharing a test pattern window): while you share, Teams frames what
// you share with its own window (ScreenBorderWindow, owned by ms-teams,
// always on top, display affinity 0x11 so it stays out of the capture),
// exactly over the shared window's visible frame, drawing 2 px of yellow
// inside it: the outer pixel #F1D832, the inner #FFE640. It goes when the
// share stops.
// OST: a shared screen's monitor (where the portal says it is), or a
// shared window's frame (the window the portal's restore data names, its
// frame followed through KWin's scripting). On Wayland an overlay-layer
// surface on that monitor, against its edges (exclusive zone -1); a window
// of its own elsewhere (no transient parent: it stays when the call window
// minimizes). Transparent to the pointer, and kept out of what's shared
// where KWin can (a layer surface has no title, so by its place).
Window {
    id: sb
    // A call's window goes on as it is when the account changes: its popups
    // stay (ost_close_popups_for_account, Codex on #976).
    readonly property bool keepsAccount: true
    /// The app's backend (handed in: this file reads no globals).
    property var host
    /// The shared monitor (a Qt screen), for a screen share.
    property var target: null
    /// The shared window's frame {x, y, width, height} (the desktop's
    /// logical pixels), for a window share.
    property var frame: null
    /// The desktop's screens (handed in).
    property var screens: []
    title: "OST sharing border"
    flags: Qt.Tool | Qt.FramelessWindowHint | Qt.WindowStaysOnTopHint | Qt.WindowTransparentForInput | Qt.WindowDoesNotAcceptFocus
    transientParent: null
    color: "transparent"
    /// The screen the frame is on (its centre's).
    function screenOf(f) {
        var cx = f.x + f.width / 2, cy = f.y + f.height / 2
        var all = sb.screens
        return all.find(s => cx >= s.virtualX && cx < s.virtualX + s.width && cy >= s.virtualY && cy < s.virtualY + s.height) || all[0]
    }
    // (WindowTool is made at run time: qmllint can't see OST's own types.)
    property var tool: null
    property bool layered: false
    /// The frame's place on the desktop (a layer surface's own x and y say
    /// nothing): for keeping it out of the capture.
    property rect placed: Qt.rect(0, 0, 0, 0)
    /// Put the window over the screen or the frame.
    function place() {
        var s = target || (frame ? screenOf(frame) : null)
        if (!s) return
        var r = target ? { x: s.virtualX, y: s.virtualY, width: s.width, height: s.height } : frame
        width = Math.max(1, Math.round(r.width)); height = Math.max(1, Math.round(r.height))
        placed = Qt.rect(Math.round(r.x), Math.round(r.y), width, height)
        // A screen's: anchored to every edge; a window's: top (1) and left
        // (4) at its place on the output.
        if (layered) tool.layerPlace(target ? 1 | 2 | 4 | 8 : 1 | 4, Math.round(r.x - s.virtualX), Math.round(r.y - s.virtualY), 0, 0)
        else { x = Math.round(r.x); y = Math.round(r.y) }
    }
    function exclude() { host.excludeSurfaceFromCapture(placed.x, placed.y, placed.width, placed.height) }
    // (Once more when a moved window's frame has settled: KWin matches the
    // surface by its place, and setting it once keeps it out.)
    property bool settledOnce: false
    onFrameChanged: if (visible) { place(); if (!settledOnce) settle.restart() }
    Timer { id: settle; interval: 1000; onTriggered: { sb.settledOnce = true; sb.exclude() } }
    Component.onCompleted: {
        var s = target || (frame ? screenOf(frame) : null)
        if (!s) return
        screen = s
        tool = Qt.createQmlObject("import com.ost.desktop\nWindowTool {}", sb.contentItem, "shareBorderTool")
        layered = tool.layerPrepare("ost-share-border", 3)
        if (layered) tool.layerOverlay()
        place()
        visible = true
    }
    onVisibleChanged: if (visible) { host.excludeWindowFromCapture(title); exclude() }
    Rectangle { anchors.fill: parent; color: "transparent"; border.width: 1; border.color: "#F1D832" }
    Rectangle { anchors.fill: parent; anchors.margins: 1; color: "transparent"; border.width: 1; border.color: "#FFE640" }
}
