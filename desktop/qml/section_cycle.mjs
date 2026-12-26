// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// F6 / Shift+F6 (Ctrl+F6, Ctrl+Shift+F6; the calendar's Ctrl+Shift+Tab):
// the window's sections in turn (Main.qml sections() and cycleSection,
// TASK-1111); inside the calendar its Ctrl+F6 goes round the calendar's
// own sections (CalendarView ownSections). `node --test desktop/tests/`.

/// `item` is `outer` or inside it.
export function within(item, outer) {
    for (let p = item; p; p = p.parent) if (p === outer) return true;
    return false;
}

/// `item` is in a popup (a menu, a dialog: Qt Quick puts every popup in
/// the window's overlay).
export function inPopup(item) {
    for (let p = item; p; p = p.parent) if (String(p).indexOf("QQuickOverlay") === 0) return true;
    return false;
}

/// The next section `step` (1 or -1) away from the one with the keyboard:
/// `list` is [[its root, focus it]], in order (sections() leaves out
/// what isn't there; a root not visible is passed over). Each is tried
/// in turn until one takes the keyboard; that item, or null (none did,
/// or the keyboard is in a popup, which keeps it).
export function cycle(list, focused, step) {
    const shown = list.filter(x => x && x[0] && x[0].visible);
    const n = shown.length;
    if (!n) return null;
    const f = focused();
    if (f && inPopup(f)) return null;
    let at = -1;
    for (let i = n - 1; i >= 0; i--) if (f && within(f, shown[i][0])) { at = i; break; }
    if (at < 0 && step < 0) at = 0;
    for (let k = 1; k <= n; k++) {
        const s = shown[((at + step * k) % n + n) % n];
        s[1]();
        const now = focused();
        if (now && within(now, s[0])) return now;
    }
    return null;
}
