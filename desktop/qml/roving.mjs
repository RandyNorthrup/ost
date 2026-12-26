// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Fluent's arrow-key group (TASK-0857), as Teams keeps its toolbars and its
// app bar: the group is one Tab stop; the arrow keys move the focus through
// its items (Left / Right, or Up / Down for a column), Home and End go to the
// first and the last, Enter or Space presses the focused item, and Tab or
// Shift+Tab leave the group. Back in, the focus is on the item the arrows
// left, or on the one set as `current` (a tab list's selected tab), or, if
// that was made anew meanwhile (a Repeater's model changed), the item in its
// place.
// Measured in Teams desktop 26334.1703 on testpc1 (2026-12-17): the app bar
// (Up / Down, Home / End, round from the last app to the first; Left and
// Right do nothing) and the compose box's formatting toolbar (Left / Right,
// Home / End, stopping at either end).
//
// The group is the Row or Column that already holds its items (RovingRow.qml,
// RovingColumn.qml): a Tab stop with a key handler, no object of its own.
// Its items take no Tab focus of their own; an item in it that does (Teams'
// Send, a toolbar of one) is a Tab stop beside the group's, and Enter or
// Space press it too. These functions are the group's behaviour; the QML
// passes what only QML can read (the window's focus item, an item's
// accessible press action). `node --test desktop/tests/`.

/// The items the arrows go to now, in order: `items` with each Repeater
/// standing for its items, the hidden and disabled ones left out (disabled:
/// `enabled` false, or an item's own `disabled` true, as ToolButton32's,
/// which stays enabled for its hover tooltip).
export function stops(items) {
    const out = [];
    for (const it of items) {
        if (it && typeof it.itemAt === "function" && typeof it.count === "number") {
            for (let i = 0; i < it.count; i++) out.push(it.itemAt(i));
        } else {
            out.push(it);
        }
    }
    return out.filter(it => it && it.visible && it.enabled && it.disabled !== true);
}

/// The stop in `s` that holds `it` (or is it), looking no further up than
/// `group`; null if none does.
export function stopOf(group, s, it) {
    for (let p = it; p && p !== group; p = p.parent) {
        if (s.includes(p)) return p;
    }
    return null;
}

/// Whether `it` is inside `group` (an item its Repeater has let go isn't).
export function holds(group, it) {
    for (let p = it; p; p = p.parent) {
        if (p === group) return true;
    }
    return false;
}

function focusOn(group, s, it, reason) {
    group.current = it;
    group.lastIndex = s.indexOf(it);
    it.forceActiveFocus(reason);
}

/// The group itself took the focus (Tab or Shift+Tab into it): on to its
/// current item, the item in the place of one made anew meanwhile, or the
/// first. (A Row or Column isn't a focus scope, so an item of it given the
/// focus directly, as a menu gives it back on Esc, becomes current when Tab
/// leaves from it: keyPressed.)
export function entered(group) {
    const s = stops(group.items);
    if (s.length === 0) return;
    let to = s[0];
    if (s.includes(group.current)) to = group.current;
    else if (group.lastIndex >= 0 && !holds(group, group.current)) to = s[Math.min(group.lastIndex, s.length - 1)];
    focusOn(group, s, to, Qt.TabFocusReason);
}

/// A key reached the group (`focused`: the window's focus item; `vertical`:
/// a column; `rtl`: the layout is right to left; `press(item)`: its
/// accessible press action). Whether the group took it.
export function keyPressed(group, e, focused, vertical, rtl, press) {
    if (e.modifiers & (Qt.ControlModifier | Qt.AltModifier | Qt.MetaModifier)) return false;
    if (e.key === Qt.Key_Tab || e.key === Qt.Key_Backtab) {
        // Tab or Shift+Tab out: back in, the focus goes to the item it left,
        // whether the arrows or a menu giving the focus back put it there;
        // in a tab list with a selected item shown, to that one instead.
        const s = stops(group.items);
        const at = stopOf(group, s, focused);
        if (at) {
            const back = group.selected && s.includes(group.selected) ? group.selected : at;
            group.current = back;
            group.lastIndex = s.indexOf(back);
        }
        return false;
    }
    if (e.key === Qt.Key_Return || e.key === Qt.Key_Enter || e.key === Qt.Key_Space) {
        // (A Control's button is clicked; anything else gets its press action.)
        if (!focused || focused === group || !holds(group, focused)) return false;
        // A held key presses once: its repeats are taken, not pressed, as
        // the app's key filter does everywhere else (arrows may repeat).
        if (e.isAutoRepeat) return true;
        if (typeof focused.click === "function") focused.click();
        else press(focused);
        return true;
    }
    const next = vertical ? Qt.Key_Down : rtl ? Qt.Key_Left : Qt.Key_Right;
    const back = vertical ? Qt.Key_Up : rtl ? Qt.Key_Right : Qt.Key_Left;
    // (`homeEnd` false: Home and End aren't the group's; unset, they are.)
    const homeEnd = group.homeEnd !== false;
    if (e.key !== next && e.key !== back && !(homeEnd && (e.key === Qt.Key_Home || e.key === Qt.Key_End))) return false;
    const s = stops(group.items);
    if (s.length === 0) return false;
    // (Arrows only on the group's own items: on Send, a Tab stop beside the
    // group's, they do nothing, as in Teams.)
    const at = stopOf(group, s, focused);
    if (!at && focused !== group) return false;
    let n;
    if (e.key === Qt.Key_Home) n = 0;
    else if (e.key === Qt.Key_End) n = s.length - 1;
    else {
        const step = e.key === next ? 1 : -1;
        const i = at ? s.indexOf(at) : -1;
        n = i < 0 ? (step > 0 ? 0 : s.length - 1) : i + step;
        if (n < 0 || n >= s.length) {
            if (!group.wrap) return true;
            n = (n + s.length) % s.length;
        }
    }
    focusOn(group, s, s[n], e.key === back || e.key === Qt.Key_Home ? Qt.BacktabFocusReason : Qt.TabFocusReason);
    return true;
}

/// A popup's rows or grid by an arrow key (the format bar's menus and
/// pickers, TASK-0857): the index the key moves the focus to from `at` (-1:
/// none focused yet) among `n` stops, or -1 if the key doesn't move it.
/// `cols` 1 is a list, as Fluent's menus: Down / Up go round, Home / End,
/// Left / Right aren't moves. `cols` more than 1 is a grid after `lead`
/// stops of a row each (the colour picker's No highlight above its
/// swatches): Left / Right step in reading order, Down / Up a row, all
/// stopping at the edges, Up from the grid's first row onto the last lead
/// stop; Home and End the first and the last stop.
export function gridStep(key, at, n, cols, lead = 0) {
    if (n <= 0) return -1;
    if (key === Qt.Key_Home) return 0;
    if (key === Qt.Key_End) return n - 1;
    if (at < 0 || at >= n) {
        return key === Qt.Key_Down || key === Qt.Key_Right ? 0 : key === Qt.Key_Up || key === Qt.Key_Left ? n - 1 : -1;
    }
    if (cols <= 1) {
        if (key === Qt.Key_Down) return (at + 1) % n;
        if (key === Qt.Key_Up) return (at - 1 + n) % n;
        return -1;
    }
    if (key === Qt.Key_Right) return Math.min(at + 1, n - 1);
    if (key === Qt.Key_Left) return Math.max(at - 1, 0);
    if (at < lead) {
        if (key === Qt.Key_Down) return Math.min(at + 1, n - 1);
        if (key === Qt.Key_Up) return Math.max(at - 1, 0);
        return -1;
    }
    const g = at - lead;
    if (key === Qt.Key_Down) return g + cols < n - lead ? at + cols : at;
    if (key === Qt.Key_Up) return g - cols >= 0 ? at - cols : lead > 0 ? lead - 1 : at;
    return -1;
}
