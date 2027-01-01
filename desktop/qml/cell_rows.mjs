// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Rows with buttons in them as one Tab stop (TASK-0857): Up and Down go from
// row to row in the same column, Home and End to the first and the last,
// Left and Right along a row's cells, Enter or Space presses the cell. The
// rows are often made anew, whenever their data comes in: the keyboard goes
// back to its row, or, if that is gone, to the first cell of the one that took
// its place: on the cell it was on, a second Enter, pressed as nothing had
// happened yet, would call, unblock or hide somebody else.
//
// `list` is what holds the rows, a focus scope (a ListView, or a FocusScope
// around a Repeater's), so that it has the focus itself when the row under the
// keyboard goes:
//     count                 how many rows
//     keyOf(i)              what tells row i from the others (an id)
//     rowAt(i)              row i, made and laid out: its `cells` in order
//     at, atIndex, col      the keyboard's row, its place, its cell (start
//                           with "", 0, 0)
//     actsAtOnce            (if so) a row's first cell does something that
//                           can't stand next in line for that Enter either
//     emptied()             the keyboard was here and no row is left for it
// It calls settled() when it or a row gets the focus (as a view does with its
// current row, or Tab with the list), and keyPressed() from its
// Keys.onPressed. `node --test desktop/tests/cell_rows.test.mjs`.

import { within } from "./focus_within.mjs";

/// Whether the focus came to the list, but to none of a row's cells yet.
export function unsettled(list, focused) {
    return !!focused && (focused === list || (focused.cells !== undefined && within(focused, list)));
}

/// The focus on cell `c` of row `i`, or the row's nearest one.
export function goTo(list, i, c) {
    if (i < 0 || i >= list.count) return;
    const row = list.rowAt(i);
    if (!row) return;
    const cells = Array.from(row.cells).filter(x => x && x.visible && x.enabled);
    if (cells.length === 0) return;
    list.at = list.keyOf(i);
    list.atIndex = i;
    list.col = Math.max(0, Math.min(c, cells.length - 1));
    cells[list.col].forceActiveFocus(Qt.TabFocusReason);
}

/// The focus to the row it was on, or to the start of the one in its place.
export function settled(list, focused) {
    if (!unsettled(list, focused)) return;
    if (list.count === 0) {
        list.emptied();
        return;
    }
    let i = 0;
    while (i < list.count && list.keyOf(i) !== list.at) i++;
    if (i < list.count) goTo(list, i, list.col);
    else if (list.at !== "" && list.actsAtOnce) {
        list.at = "";
        list.emptied();
    } else goTo(list, Math.min(list.atIndex, list.count - 1), 0);
}

/// A key reached the list (`rtl`: the layout is right to left; `press(item)`:
/// its accessible press action). Whether the list took it.
export function keyPressed(list, e, focused, rtl, press) {
    if (e.modifiers & (Qt.ControlModifier | Qt.AltModifier | Qt.MetaModifier)) return false;
    if (e.key === Qt.Key_Return || e.key === Qt.Key_Enter || e.key === Qt.Key_Space) {
        if (!focused || unsettled(list, focused)) return false;
        if (!e.isAutoRepeat) press(focused);
        return true;
    }
    const next = rtl ? Qt.Key_Left : Qt.Key_Right;
    if (e.key === Qt.Key_Down) goTo(list, list.atIndex + 1, list.col);
    else if (e.key === Qt.Key_Up) goTo(list, list.atIndex - 1, list.col);
    else if (e.key === Qt.Key_Home) goTo(list, 0, list.col);
    else if (e.key === Qt.Key_End) goTo(list, list.count - 1, list.col);
    else if (e.key === Qt.Key_Left || e.key === Qt.Key_Right) goTo(list, list.atIndex, Math.max(0, list.col + (e.key === next ? 1 : -1)));
    else return false;
    return true;
}
