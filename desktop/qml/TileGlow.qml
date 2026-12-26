// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick

// Teams' camera-off background: soft radial gradients (CallWindow's
// tileBackground gives them: {x, y, color, stop}, x and y in % of the
// tile), each an ellipse to the farthest corner, CSS-style, clipped to the
// tile's rounded corners. Over the tile's own colour.
Canvas {
    id: glow
    property var spec: []
    property real radius: 6
    onSpecChanged: requestPaint()
    onWidthChanged: requestPaint()
    onHeightChanged: requestPaint()
    onPaint: {
        const ctx = getContext("2d")
        ctx.reset()
        const w = width, h = height
        // Round the corners as the surface does.
        ctx.beginPath(); ctx.roundedRect(0, 0, w, h, glow.radius, glow.radius); ctx.clip()
        for (const g of glow.spec || []) {
            const cx = w * g.x / 100, cy = h * g.y / 100
            const rx = Math.max(Math.abs(cx), Math.abs(w - cx)) * Math.SQRT2
            const ry = Math.max(Math.abs(cy), Math.abs(h - cy)) * Math.SQRT2
            if (rx <= 0 || ry <= 0) continue
            ctx.save()
            ctx.translate(cx, cy)
            ctx.scale(1, ry / rx)
            const grad = ctx.createRadialGradient(0, 0, 0, 0, 0, rx)
            grad.addColorStop(0, g.color)
            grad.addColorStop(Math.min(1, g.stop / 100), "transparent")
            ctx.fillStyle = grad
            ctx.fillRect(-cx, -cy * rx / ry, w, h * rx / ry)
            ctx.restore()
        }
    }
}
