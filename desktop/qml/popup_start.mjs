// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Where the keyboard is in a popup that opens again (TASK-1271). Qt keeps the
// place it had in there when it closed: an Enter meant for something else
// would press the button used last time (Delete, Leave, Remove …). Teams'
// dialogs start at their first control every time.
//
// follow(background, keeper) is called when the popup's background shows or
// hides. As it shows, the places that have the focus of their part of the
// popup are remembered: a field with `focus: true`, the start its
// onAboutToShow chose, or none. As it hides, they get it back, and a place
// that got it since loses it. What the popup does itself as it opens
// (onAboutToShow, onOpened) comes after this and still decides.

/// The items in `item` that hold the focus of their focus scope, outer first,
/// and in `lists` the lists there. A list's current row is none of them: that
/// is another one the next time, and Qt hands on the focus only as it changes.
function places(item, out, lists, list) {
    for (const c of item.children) {
        if (c.focus === true && !(list && list.currentItem === c)) out.push(c);
        const own = typeof c.positionViewAtIndex === "function";
        if (own) lists.push(c);
        places(c, out, lists, own ? c : list);
    }
    return out;
}

/// A start that isn't shown this time (a dialog's page left as it closed)
/// leaves the keyboard to the popup itself: a hidden button takes keys too.
function leaveHidden(start) {
    for (const p of start) if (p.activeFocus && !p.visible) p.focus = false;
}

export function follow(background, keeper) {
    const popup = background ? background.parent : null;
    if (!popup || popup.background !== background || !popup.contentItem) return;
    if (background.visible) {
        keeper.popupStart = places(popup, [], []);
        // (Once all of it shows and has the focus; a function of its own, as
        // callLater runs the same one only once for two popups.)
        Qt.callLater(() => leaveHidden(keeper.popupStart));
        return;
    }
    // (Made, and hidden before it ever showed.)
    if (!keeper.popupStart) return;
    // (A row that is destroyed is no null here: it has no `focus` any more.)
    const start = keeper.popupStart.filter(p => p.focus !== undefined), lists = [];
    for (const p of places(popup, [], lists))
        if (!start.includes(p)) p.focus = false;
    // (Not the row, or the button in one, that was used last.)
    for (const l of lists) if (l.currentItem) l.currentItem.focus = true;
    for (const p of start) p.focus = true;
}
