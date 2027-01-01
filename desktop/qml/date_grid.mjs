// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// A date popup's days by keyboard (TASK-1162), as Fluent's Calendar has them,
// which Teams' and Outlook's date fields open: the arrows move a day or a
// week, and the month turns only when they leave the weeks shown; Home and
// End go to the week's ends, Page Up and Page Down to the same weekday in the
// first and the last week shown. No key reaches a day that can't be picked.
// Read in Teams 26334's scripts and tried on Fluent's own page (2026-12-31).
//
// DatePickerField.qml and OutlookEmailReminder.qml use it; `first` is the
// first day of the month they show. `node --test desktop/tests/`.

const plus = (d, by) => new Date(d.getFullYear(), d.getMonth(), d.getDate() + by);

/// The `i`th day shown, from 0: whole weeks, from Sunday.
export function shown(first, i) {
    return plus(first, i - first.getDay());
}

/// How many weeks are shown.
export function weeks(first) {
    return Math.ceil((first.getDay() + new Date(first.getFullYear(), first.getMonth() + 1, 0).getDate()) / 7);
}

/// Where the day `d` is among the days shown, or -1. (Rounded: a day the
/// clocks change on has 23 or 25 hours.)
export function slot(first, d) {
    const i = Math.round((plus(d, 0) - shown(first, 0)) / 86400000);
    return i >= 0 && i < 7 * weeks(first) ? i : -1;
}

/// The day the key event `e` goes to from the day `c`, `c` itself when there
/// is none, or null when the key isn't the grid's. `lo` and `hi`: the first
/// and the last day that can be picked; `rtl`: the layout is right to left.
export function dayFor(e, c, first, lo, hi, rtl) {
    if (e.modifiers & (Qt.ControlModifier | Qt.AltModifier | Qt.MetaModifier)) return null;
    const near = d => (d < lo ? lo : d > hi ? hi : d);
    const paged = edge => near(plus(edge, c.getDay() - edge.getDay()));
    let d;
    switch (e.key) {
    case Qt.Key_Left: d = plus(c, rtl ? 1 : -1); break;
    case Qt.Key_Right: d = plus(c, rtl ? -1 : 1); break;
    case Qt.Key_Up: d = plus(c, -7); break;
    case Qt.Key_Down: d = plus(c, 7); break;
    case Qt.Key_Home: d = plus(c, -c.getDay()); if (d < lo) d = lo; break;
    case Qt.Key_End: d = plus(c, 6 - c.getDay()); if (d > hi) d = hi; break;
    case Qt.Key_PageUp: return paged(near(shown(first, 0)));
    case Qt.Key_PageDown: return paged(near(shown(first, 7 * weeks(first) - 1)));
    default: return null;
    }
    // Only a step that leaves the range is refused: a day already outside it
    // (Go to today, where today can't be picked) still moves.
    const off = x => x < lo || x > hi;
    return off(d) && !off(c) ? c : d;
}
