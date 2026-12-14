// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick

// Rounds the corners of whatever it covers by painting the area outside a
// rounded rectangle in the background colour. Works on every renderer
// (no shaders), so pictures look the same everywhere.
Canvas {
    id: root
    /// The window's theme, typed (one context lookup for the whole file). Not
    /// `th`: views built on this one (or making one) keep their own `th`.
    readonly property Theme fluentTheme: theme
    property real radius: 4
    property color background: root.fluentTheme.hc("white", "#000000")
    /// A squircle over the whole box instead (CSS corner-shape
    /// superellipse(2) with a 50% radius: |x|^4 + |y|^4 = 1), as Teams
    /// draws app tiles.
    property bool squircle: false
    /// The background as a top-to-bottom gradient instead ([{at, color}],
    /// `at` from 0 to 1), for corners over a shaded band.
    property var stops: []
    /// A squircle's outline inside its edge (CSS outline with a negative
    /// offset, e.g. Teams' app tiles: 1 px colorNeutralStrokeAlpha);
    /// transparent for none.
    property color outline: "transparent"
    property real outlineWidth: 0.67
    onStopsChanged: requestPaint()
    onSquircleChanged: requestPaint()
    onRadiusChanged: requestPaint()
    onBackgroundChanged: requestPaint()
    onOutlineChanged: requestPaint()
    onWidthChanged: requestPaint()
    onHeightChanged: requestPaint()
    // The squircle |x|^4 + |y|^4 = 1 over the box, `inset` in from its edge.
    function squirclePath(ctx, inset) {
        const cx = width / 2, cy = height / 2, a = cx - inset, b = cy - inset, steps = 96
        for (let i = 0; i <= steps; i++) {
            const t = i / steps * 2 * Math.PI
            const c = Math.cos(t), s = Math.sin(t)
            const x = cx + a * Math.sign(c) * Math.sqrt(Math.abs(c))
            const y = cy + b * Math.sign(s) * Math.sqrt(Math.abs(s))
            if (i === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y)
        }
        ctx.closePath()
    }
    onPaint: {
        const ctx = getContext("2d")
        ctx.reset()
        const r = Math.min(radius, width / 2, height / 2)
        if (stops && stops.length) {
            const g = ctx.createLinearGradient(0, 0, 0, height)
            for (const s of stops) g.addColorStop(s.at, s.color)
            ctx.fillStyle = g
        } else ctx.fillStyle = background
        ctx.beginPath()
        // The whole box, minus the rounded rectangle (even-odd fill).
        ctx.rect(0, 0, width, height)
        if (squircle) {
            squirclePath(ctx, 0)
            ctx.fillRule = Qt.OddEvenFill
            ctx.fill()
            if (outline.a > 0) {
                ctx.beginPath()
                squirclePath(ctx, outlineWidth / 2)
                ctx.lineWidth = outlineWidth
                ctx.strokeStyle = outline
                ctx.stroke()
            }
            return
        }
        ctx.moveTo(r, 0)
        ctx.lineTo(width - r, 0)
        ctx.arcTo(width, 0, width, r, r)
        ctx.lineTo(width, height - r)
        ctx.arcTo(width, height, width - r, height, r)
        ctx.lineTo(r, height)
        ctx.arcTo(0, height, 0, height - r, r)
        ctx.lineTo(0, r)
        ctx.arcTo(0, 0, r, 0, r)
        ctx.closePath()
        ctx.fillRule = Qt.OddEvenFill
        ctx.fill()
    }
}
