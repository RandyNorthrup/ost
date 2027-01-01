// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// A Flickable follows the keyboard (TASK-0857): Tab or an arrow that puts the
// focus on an item out of sight scrolls just far enough to show it, as a web
// page does; Qt Quick doesn't by itself. A view gets it by FocusFollow.qml.
// `node --test desktop/tests/focus_scroll.test.mjs`.

import { within } from "./focus_within.mjs";

/// Scrolls `flick` so that `it`, if it's in it, shows whole with `margin`
/// around it (its top, if it's taller than the view). Gives where that left
/// the two, for laidOut(); null if it isn't in it.
export function reveal(flick, it, margin = 8) {
    if (!it || it === flick.contentItem || !within(it, flick.contentItem)) return null;
    const top = it.mapToItem(flick.contentItem, 0, 0).y;
    let y = flick.contentY;
    if (top + it.height + margin > y + flick.height) y = top + it.height + margin - flick.height;
    if (top - margin < y) y = top - margin;
    // (A ListView's content needn't start at 0, and margins can be scrolled to.)
    const first = flick.originY - flick.topMargin;
    const last = flick.originY + flick.contentHeight - flick.height + flick.bottomMargin;
    y = Math.max(first, Math.min(y, last));
    if (y !== flick.contentY) flick.contentY = y;
    return { top, y: flick.contentY, margin };
}

/// The page has been laid out since reveal() or this gave `shown`: shows `it`
/// again if that has moved it (a list has arrived above it). Not once the page
/// has been scrolled meanwhile: null, it's followed no more.
export function laidOut(flick, it, shown) {
    if (!shown || flick.contentY !== shown.y) return null;
    // (Half a pixel: mapToItem goes by way of the window and rounds.)
    const top = it.mapToItem(flick.contentItem, 0, 0).y;
    return Math.abs(top - shown.top) < 0.5 ? shown : reveal(flick, it, shown.margin);
}
