// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

.pragma library
// Where the message hover bar (HoverBar.qml) goes along its message. Plain
// functions, so desktop/tests/hover_bar.test.mjs can run them under Node.
//
// Teams desktop (measured 2026-12-03, TASK-0475, ost-test1's chat with OST
// Test 3, full width and a half-screen window): the bar's end lines up with
// the message's end, for your messages and other people's alike. A message
// narrower than the bar makes it reach further toward the start; when that
// would cross the start of the message list (a short incoming message, next
// to the avatar), the bar is shifted back so it starts exactly at the
// list's edge (Fluent's popover shift, no padding), never under the sidebar.

/// The bar's x in the coordinates of the item that holds the message and
/// spans the visible list, from 0 to `areaWidth`: `anchorX` and
/// `anchorWidth` are the message's (bubble's or card's) x and width there.
/// When the list is narrower than the bar, its start (the reactions) stays
/// in view. On a whole pixel, as Teams' popover is placed (Teams desktop
/// 26334, 2026-12-14: a bubble ending at 838.52 got its 246 px bar at 593;
/// TASK-0785).
function barX(anchorX, anchorWidth, barWidth, areaWidth) {
    var x = Math.round(anchorX + anchorWidth - barWidth);
    return Math.max(0, Math.min(x, areaWidth - barWidth));
}

// Fluent's safe zone (useSafeZoneArea; Teams' hover bar, 318259 `Xc`,
// TASK-0645): leaving a message's bubble, the pointer keeps that message's
// bar up while it heads for the bar, that is while it stays in the convex
// hull of the point where it left and the bar's rectangle (the triangle
// from that point to the bar, and the bar itself). Once it's anywhere else
// the bar goes, and the message it's over gets its own bar at once
// (TASK-0852). `slack` px of tolerance on every edge: a pointer moving
// along the hull's edge, or still on the point it left from, is inside.
function inSafeZone(px, py, ex, ey, rx, ry, rw, rh, slack) {
    var s = slack === undefined ? 1 : slack;
    if (px >= rx - s && px <= rx + rw + s && py >= ry - s && py <= ry + rh + s)
        return true;
    if (Math.abs(px - ex) <= s && Math.abs(py - ey) <= s)
        return true;
    var c = [[rx, ry], [rx + rw, ry], [rx + rw, ry + rh], [rx, ry + rh]];
    for (var i = 0; i < 4; i++) {
        var a = c[i], b = c[(i + 1) % 4];
        if (inTriangle(px, py, ex, ey, a[0], a[1], b[0], b[1], s))
            return true;
    }
    return false;
}

// Whether (px, py) is in the triangle (ax, ay) (bx, by) (cx, cy), or within
// `s` px of one of its sides (the distance to the side itself, not to its
// line: near a sharp corner the line runs on far past the triangle).
function inTriangle(px, py, ax, ay, bx, by, cx, cy, s) {
    var area = (bx - ax) * (cy - ay) - (by - ay) * (cx - ax);
    if (area !== 0) {
        var d1 = (bx - ax) * (py - ay) - (by - ay) * (px - ax);
        var d2 = (cx - bx) * (py - by) - (cy - by) * (px - bx);
        var d3 = (ax - cx) * (py - cy) - (ay - cy) * (px - cx);
        if (area > 0 ? d1 >= 0 && d2 >= 0 && d3 >= 0 : d1 <= 0 && d2 <= 0 && d3 <= 0)
            return true;
    }
    return toSegment(px, py, ax, ay, bx, by) <= s || toSegment(px, py, bx, by, cx, cy) <= s
        || toSegment(px, py, cx, cy, ax, ay) <= s;
}

// The distance from (px, py) to the segment (ax, ay) (bx, by).
function toSegment(px, py, ax, ay, bx, by) {
    var dx = bx - ax, dy = by - ay;
    var len2 = dx * dx + dy * dy;
    var t = len2 === 0 ? 0 : Math.max(0, Math.min(1, ((px - ax) * dx + (py - ay) * dy) / len2));
    var qx = ax + t * dx - px, qy = ay + t * dy - py;
    return Math.sqrt(qx * qx + qy * qy);
}

// The message list's delegates in view: each bubble's place (window
// coordinates), for PerfTest's hover step (TASK-0852). `list` is
// Conversation.qml's ListView; its delegates have bubbleForTest,
// barUpForTest, modelData and mine.
function bubblesInView(list) {
    var out = [];
    var top = list.mapToItem(null, 0, 0).y, bottom = top + list.height;
    for (var i = 0; i < list.count; i++) {
        var d = list.itemAtIndex(i);
        if (!d || !d.bubbleForTest || !d.bubbleForTest.visible)
            continue;
        var b = d.bubbleForTest, p = b.mapToItem(null, 0, 0);
        if (p.y < top || p.y + b.height > bottom)
            continue;
        out.push({ id: d.modelData.id, x: p.x, y: p.y, w: b.width, h: b.height, mine: !!d.mine, row: d.mapToItem(null, 0, 0).x, rowW: d.width });
    }
    return out.sort(function (a, b) { return a.y - b.y; });
}

// The ids of the messages whose hover bar is up.
function barsUp(list) {
    var up = [];
    for (var i = 0; i < list.count; i++) {
        var d = list.itemAtIndex(i);
        if (d && d.barUpForTest)
            up.push(d.modelData.id);
    }
    return up;
}
