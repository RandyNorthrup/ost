// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// A Flickable follows the keyboard (TASK-0857): Tab or an arrow that puts the
// focus on an item out of sight scrolls just far enough to show it, as a web
// page does; Qt Quick doesn't by itself. The view says
//     readonly property Item focusedItem: Window.activeFocusItem
//     onFocusedItemChanged: FocusScroll.reveal(flick, focusedItem)
// `node --test desktop/tests/focus_scroll.test.mjs`.

import { within } from "./focus_within.mjs";

/// Scrolls `flick` so that `it`, if it's in it, shows whole with `margin`
/// around it (its top, if it's taller than the view).
export function reveal(flick, it, margin = 8) {
    if (!it || it === flick.contentItem || !within(it, flick.contentItem)) return;
    const top = it.mapToItem(flick.contentItem, 0, 0).y;
    let y = flick.contentY;
    if (top + it.height + margin > y + flick.height) y = top + it.height + margin - flick.height;
    if (top - margin < y) y = top - margin;
    // (A ListView's content needn't start at 0, and margins can be scrolled to.)
    const first = flick.originY - flick.topMargin;
    const last = flick.originY + flick.contentHeight - flick.height + flick.bottomMargin;
    y = Math.max(first, Math.min(y, last));
    if (y !== flick.contentY) flick.contentY = y;
}
