.pragma library
// Where the message hover bar (HoverBar.qml) goes along its message. Plain
// functions, so desktop/tests/hover_bar.test.mjs can run them under Node.
//
// Teams (checked on Teams desktop, 2026-12-03, TASK-0475): the bar sits on
// the message's end (right) edge, for your messages and other people's
// alike. Its popover never leaves the message list: when the message is
// narrower than the bar and right-aligning would push it past the list's
// start (an incoming message next to the avatar), it lines up with the
// message's start edge instead; and it is always kept inside the list.

/// The bar's x in the coordinates of the item that holds the message (and
/// spans the visible list from 0 to `areaWidth`): `anchorX`/`anchorWidth`
/// are the message's (bubble's or card's) x and width there.
function barX(anchorX, anchorWidth, barWidth, areaWidth) {
    var x = anchorX + anchorWidth - barWidth;
    // Past the list's start: line up with the message's start instead.
    if (x < 0) x = anchorX;
    // Then keep it inside the list on both sides (the start side wins when
    // the list is narrower than the bar).
    return Math.max(0, Math.min(x, areaWidth - barWidth));
}
