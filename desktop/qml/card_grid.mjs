// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Cards in rows as one Tab stop (TASK-0857), CardGrid.qml's sums: which card
// an arrow goes to, and which one the keyboard is on once the cards were made
// anew. `node --test desktop/tests/card_grid.test.mjs`.

/// The card a key moves to from `at` among `n` cards, `cols` to a row, or -1
/// if it isn't the grid's: Left / Right one card on in reading order (a list,
/// `cols` 1, has none), Up / Down a row, Home and End the first and the last;
/// all stopping at the edges. Down from above a short last row goes to its
/// last card.
/// (roving.mjs's gridStep is for menus and pickers: its lists go round, and
/// it has no right to left.)
export function move(key, at, n, cols, rtl) {
    if (n <= 0) return -1;
    if (key === Qt.Key_Home) return 0;
    if (key === Qt.Key_End) return n - 1;
    if (key === Qt.Key_Up) return at - cols >= 0 ? at - cols : at;
    if (key === Qt.Key_Down) {
        if (at + cols < n) return at + cols;
        return Math.floor(at / cols) < Math.floor((n - 1) / cols) ? n - 1 : at;
    }
    if (cols > 1 && (key === Qt.Key_Left || key === Qt.Key_Right)) {
        const step = (key === Qt.Key_Right) === !rtl ? 1 : -1;
        return Math.max(0, Math.min(at + step, n - 1));
    }
    return -1;
}

/// Where the keyboard is among `keys` (what tells the cards apart): on the
/// card it was on (`at`), else on the one in its place (`atIndex`); -1 with
/// no card left.
export function land(keys, at, atIndex) {
    const i = keys.indexOf(at);
    return i >= 0 ? i : Math.min(Math.max(0, atIndex), keys.length - 1);
}
