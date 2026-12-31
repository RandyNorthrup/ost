// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// A grid of choices as one Tab stop (TASK-0857): cards, pictures, emoji,
// stickers. Left and Right go along it in reading order, Up and Down a row,
// Home and End to its first and last, stopping at the ends; Enter or Space
// presses. Its items are often made anew (a search, pictures coming in): the
// keyboard goes back to its own item, told by the item's `stopKey`. When that
// is gone the focus goes to the grid's `onward` item, if it has one: on what
// took its place, a second Enter, pressed as nothing had happened yet, would
// send another sticker.
// RovingGrid.qml is the group; EmojiPanel.qml uses step() for its sections.
// `node --test desktop/tests/grid_keys.test.mjs`.

import { stops, stopOf } from "./roving.mjs";

/// Where `key` goes from `at` ({ s, i }: section, place in it; null: none
/// yet) in sections of `counts` items, `cols` to a row: { s, i }, or null for
/// a key that doesn't move (the place itself at an end). A shorter row takes
/// Up and Down on its last item.
export function step(key, at, counts, cols) {
    const back = key === Qt.Key_Left || key === Qt.Key_Up;
    if (!back && key !== Qt.Key_Right && key !== Qt.Key_Down && key !== Qt.Key_Home && key !== Qt.Key_End) return null;
    const full = counts.map((n, s) => s).filter(s => counts[s] > 0);
    if (full.length === 0) return null;
    const first = { s: full[0], i: 0 };
    const last = { s: full[full.length - 1], i: counts[full[full.length - 1]] - 1 };
    if (key === Qt.Key_Home) return first;
    if (key === Qt.Key_End) return last;
    if (!at || !(at.i < counts[at.s])) return back ? last : first;
    const next = full[full.indexOf(at.s) + (back ? -1 : 1)];
    const n = counts[at.s];
    if (key === Qt.Key_Right) return at.i + 1 < n ? { s: at.s, i: at.i + 1 } : next === undefined ? at : { s: next, i: 0 };
    if (key === Qt.Key_Left) return at.i > 0 ? { s: at.s, i: at.i - 1 } : next === undefined ? at : { s: next, i: counts[next] - 1 };
    const row = Math.floor(at.i / cols), col = at.i % cols, rows = Math.ceil(n / cols);
    if (key === Qt.Key_Down) {
        if (row + 1 < rows) return { s: at.s, i: Math.min(at.i + cols, n - 1) };
        return next === undefined ? at : { s: next, i: Math.min(col, counts[next] - 1) };
    }
    if (row > 0) return { s: at.s, i: at.i - cols };
    if (next === undefined) return at;
    const m = counts[next];
    return { s: next, i: Math.min((Math.ceil(m / cols) - 1) * cols + col, m - 1) };
}

/// Pictures of any size laid out in rows or columns, for RovingGrid's `step`:
/// `s` are their items ({ x, y, width, height }), in order. Left and Right go
/// along that order, Home and End to the first and last, Up and Down to the
/// nearest one above or below its middle (none below: the last, if it lies lower).
/// `gap` is the space between two: a middle over it is over the nearer one.
export function tileStep(key, i, s, gap) {
    if (key === Qt.Key_Home) return 0;
    if (key === Qt.Key_End) return s.length - 1;
    if (key !== Qt.Key_Left && key !== Qt.Key_Right && key !== Qt.Key_Up && key !== Qt.Key_Down) return -1;
    if (i < 0) return 0;
    if (key === Qt.Key_Left) return Math.max(0, i - 1);
    if (key === Qt.Key_Right) return Math.min(s.length - 1, i + 1);
    const at = s[i], mid = at.x + at.width / 2, half = gap / 2 + 0.5, down = key === Qt.Key_Down;
    let to = -1;
    s.forEach((t, k) => {
        // (Half a pixel, here and below: rows are laid out in fractions.)
        if (mid < t.x - half || mid > t.x + t.width + half) return;
        if (down ? t.y < at.y + at.height - 0.5 : t.y + t.height > at.y + 0.5) return;
        if (to < 0 || (down ? t.y < s[to].y : t.y > s[to].y)) to = k;
    });
    if (to >= 0) return to;
    return down && s[s.length - 1].y >= at.y + at.height - 0.5 ? s.length - 1 : i;
}

/// Left for Right where the items run from right to left on the screen.
export function turned(key, s, cols) {
    if (key !== Qt.Key_Left && key !== Qt.Key_Right) return key;
    if (cols < 2 || s.length < 2 || s[1].mapToItem(null, 0, 0).x >= s[0].mapToItem(null, 0, 0).x) return key;
    return key === Qt.Key_Left ? Qt.Key_Right : Qt.Key_Left;
}

function focusOn(grid, s, i, reason) {
    grid.at = s[i].stopKey;
    grid.atIndex = i;
    s[i].forceActiveFocus(reason);
}

/// Tab came in: on the chosen item, the one the arrows left, or the first.
export function entered(grid, focused) {
    const s = stops(grid.items);
    if (s.length === 0) return;
    let i = grid.chosen === undefined ? -1 : s.findIndex(x => x.stopKey === grid.chosen);
    if (i < 0) i = s.indexOf(stopOf(grid, s, focused));
    if (i < 0 && grid.at !== undefined) {
        i = s.findIndex(x => x.stopKey === grid.at);
        if (i < 0) i = Math.min(grid.atIndex, s.length - 1);
    }
    focusOn(grid, s, Math.max(0, i), Qt.TabFocusReason);
}

/// The focus fell back to the grid itself: its item was made anew, or is gone.
export function settled(grid, focused) {
    if (focused !== grid) return;
    const s = stops(grid.items);
    const i = s.findIndex(x => x.stopKey === grid.at);
    if (i >= 0) focusOn(grid, s, i, Qt.OtherFocusReason);
    else if (grid.onward) grid.onward.forceActiveFocus(Qt.OtherFocusReason);
    else if (s.length > 0) focusOn(grid, s, Math.min(grid.atIndex, s.length - 1), Qt.OtherFocusReason);
}

/// A key reached the grid (`press(item)`: its accessible press action).
/// Whether the grid took it.
export function keyPressed(grid, e, focused, press) {
    if (e.modifiers & (Qt.ControlModifier | Qt.AltModifier | Qt.MetaModifier)) return false;
    const s = stops(grid.items);
    const it = stopOf(grid, s, focused);
    if (e.key === Qt.Key_Return || e.key === Qt.Key_Enter || e.key === Qt.Key_Space) {
        if (!it) return false;
        // (A held key presses once.)
        if (!e.isAutoRepeat) press(it);
        return true;
    }
    if (s.length === 0) return false;
    const i = s.indexOf(it);
    const key = turned(e.key, s, grid.cols);
    const to = grid.step ? grid.step(key, i, s) : (p => p ? p.i : -1)(step(key, i < 0 ? null : { s: 0, i }, [s.length], grid.cols));
    if (to < 0) return false;
    if (to !== i) {
        focusOn(grid, s, to, e.key === Qt.Key_Left || e.key === Qt.Key_Up || e.key === Qt.Key_Home ? Qt.BacktabFocusReason : Qt.TabFocusReason);
        if (grid.chooses) press(s[to]);
    }
    return true;
}
