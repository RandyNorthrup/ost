// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick

// Zooming and panning someone's shared screen, as Teams' viewer does it
// (Teams 26304: the screen-share stream wrapper in module 84048 and its
// zoom controls ZoomUIControls in 147156, enableScreenSharingZoomUIControl
// on outside VDI):
// - five steps, 100, 120, 145, 170 and 200 %;
// - Ctrl+wheel over the content zooms in at the pointer (wheel up) or out;
// - zoomed in, dragging the content pans it (grab / grabbing cursor);
// - Alt+Shift with + or =, - or _, 0 and the arrows zoom in, out, reset and
//   pan 20 px (the shortcuts live in the call window, which calls these);
// - each step is announced: "Zoomed in to {n}%", "Zoomed out to {n}%",
//   "Zoom is reset to 100%".
// Teams scales the stream element with a CSS transform: transform-origin
// at a percentage of the element and scale(n / 100); the container clips.
// Its arithmetic is kept as is (measured in Teams 26304's web client the
// same, 2026-12-09): a Ctrl+wheel step at the pointer ends with the origin
// at 100 % less the pointer's position, and the next drag first mirrors
// the pan point back (calculateAndSetMirrorCoordinates).
Item {
    id: z
    /// What is scaled: the shared screen's frame (its own size).
    property Item target
    /// Zooming is possible now (the content on the stage, not while you
    /// control the presenter's screen).
    property bool enabled_: true
    /// Teams' zoom steps (`WU`).
    readonly property var levels: [100, 120, 145, 170, 200]
    property int level: 0
    readonly property real factor: levels[level] / 100
    readonly property bool zoomed: level > 0
    /// The pan point (Teams' diffX / diffY, in this item's pixels).
    property real diffX: width / 2
    property real diffY: height / 2
    property bool shouldMirror: false
    /// The transform origin, in percent of the target.
    property real originX: 50
    property real originY: 50
    property real startX: 0
    property real startY: 0
    property bool dragging: false
    /// An announcement for screen readers.
    signal announce(string text)

    // Teams: B = 20 px a key press pans; M = 100.
    readonly property real panStep: 20

    function clampPan(mirrored) {
        const w = Math.max(1, width), h = Math.max(1, height)
        const v = 100 - diffX / w * 100, k = 100 - diffY / h * 100
        if (k < 0) diffY = h
        if (v < 0) diffX = w
        if (v > 100) diffX = 0
        if (k > 100) diffY = 0
        pan(mirrored)
    }
    function pan(mirrored) {
        const w = Math.max(1, width), h = Math.max(1, height)
        const rx = diffX / w, ry = diffY / h
        originX = mirrored ? rx * 100 : 100 - rx * 100
        originY = mirrored ? ry * 100 : 100 - ry * 100
    }
    function mirrorIfNeeded() {
        if (!shouldMirror) return
        const w = Math.max(1, width), h = Math.max(1, height)
        diffX = w * (1 - diffX / w)
        diffY = h * (1 - diffY / h)
        shouldMirror = false
    }
    // Teams' zoom runs twice per step: its own call, then again when the
    // stage item's zoom level changes (componentDidUpdate), both ending
    // in validatePositionAndPan without the mirror. So a step always ends
    // with the unmirrored origin, even a Ctrl+wheel step at the pointer.
    function zoomIn() {
        if (!enabled_ || level === levels.length - 1) return
        level++
        clampPan(false)
        stepped(1)
        announce(qsTr("Zoomed in to %1%").arg(levels[level]))
    }
    function zoomOut() {
        if (!enabled_ || level === 0) return
        level--
        clampPan(false)
        stepped(-1)
        announce(qsTr("Zoomed out to %1%").arg(levels[level]))
    }
    function reset() {
        if (!enabled_) return
        level = 0
        resetPan()
        stepped(0)
        announce(qsTr("Zoom is reset to 100%"))
    }
    /// The zoom level changed by this much (Teams moves the focus to the
    /// zoom buttons then: In at 100 % or after zooming in, Out at 200 %
    /// or after zooming out).
    signal stepped(int by)
    function resetPan() {
        // (Bound again: the centre follows a resized stage until a pan.)
        diffX = Qt.binding(() => z.width / 2); diffY = Qt.binding(() => z.height / 2)
        originX = 50; originY = 50
        shouldMirror = false
        dragging = false
    }
    /// Alt+Shift+arrow: Teams' ZoomPanContent* (with the zoom controls on,
    /// an arrow moves the view that way).
    function panBy(dx, dy) {
        if (!enabled_) return
        diffX -= dx * panStep
        diffY -= dy * panStep
        pan(false)
        clampPan(false)
    }
    /// A new share (or none): back to 100 % without a word, as Teams' new
    /// zooming context per stage item.
    function forget() { level = 0; resetPan() }

    // The scale, about the origin, on the target.
    Scale {
        id: zoomScale
        origin.x: z.target ? z.target.width * z.originX / 100 : 0
        origin.y: z.target ? z.target.height * z.originY / 100 : 0
        // (Not while zooming isn't possible: a share flipped into the
        // gallery shows whole; the level comes back with the stage.)
        xScale: z.enabled_ ? z.factor : 1; yScale: z.enabled_ ? z.factor : 1
    }
    onTargetChanged: if (target) target.transform = [zoomScale]

    // Ctrl+wheel (Teams' onMouseWheel): wheel up takes the pointer as the
    // pan point, wheel down the current origin; then a step in or out.
    WheelHandler {
        enabled: z.enabled_
        acceptedModifiers: Qt.ControlModifier
        onWheel: e => {
            if (e.angleDelta.y === 0) return
            // At the last step there's nothing to do (and the pan stays put).
            if (e.angleDelta.y > 0 ? z.level === z.levels.length - 1 : z.level === 0) return
            if (e.angleDelta.y > 0) { z.diffX = e.x; z.diffY = e.y }
            else { z.diffX = z.originX * z.width / 100; z.diffY = z.originY * z.height / 100 }
            z.shouldMirror = true
            if (e.angleDelta.y > 0) z.zoomIn(); else z.zoomOut()
        }
    }
    // Zoomed in: drag to pan.
    MouseArea {
        anchors.fill: parent
        enabled: z.enabled_ && z.zoomed
        acceptedButtons: Qt.LeftButton
        cursorShape: z.dragging ? Qt.ClosedHandCursor : Qt.OpenHandCursor
        onPressed: m => {
            z.mirrorIfNeeded()
            z.dragging = true
            z.startX = m.x - z.diffX; z.startY = m.y - z.diffY
        }
        onPositionChanged: m => {
            if (!z.dragging) return
            z.diffX = m.x - z.startX; z.diffY = m.y - z.startY
            z.clampPan(false)
        }
        onReleased: z.dragging = false
        onCanceled: z.dragging = false
        onExited: z.dragging = false
    }
}
