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
