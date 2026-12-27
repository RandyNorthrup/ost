// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// A press in a popup is the popup's alone (TASK-1288). Qt goes on offering it
// to the pointer handlers of everything that lies beneath, dimmed or not: a
// TapHandler there taps too, a DragHandler there takes the drag away from the
// button or the list it began on. PopupShield, in every popup's background,
// stops the taps, and tells the page's drags (AppDrag) here to leave the
// press alone.

const drags = new Set();
let room = 200;
/// The drags that leave the press being handed out alone, with the devices
/// each is for; null between presses.
let held = null;

/// (A destroyed one has no parent any more, not even null.)
function gone(drag) { return drag.parent === undefined; }

/// (A list makes and destroys its rows as it scrolls.)
function dropGone() {
    for (const d of drags) if (gone(d)) drags.delete(d);
    room = 2 * drags.size + 200;
}

/// A drag of the app, as it is made. True, for its property's binding.
export function enrol(drag) {
    drags.add(drag);
    if (drags.size > room) Qt.callLater(dropGone);
    return true;
}

/// The popup's own item that `background` is the background of, or null (a
/// card, a panel in a page).
export function popupOf(background) {
    const popup = background ? background.parent : null;
    return popup && popup.background === background ? popup : null;
}

let made = null;

/// Whether `background` is a popup's and shows (no card, none that hides).
/// (In this order: a card made with its `visible` bound hears of a change
/// before that is settled, and asking for it then is a binding loop.)
export function shows(background) { return popupOf(background) !== null && background.visible; }

/// The PopupShield (`file`) for a popup's background.
export function shield(background, file) {
    if (!made) made = Qt.createComponent(file);
    return made.createObject(background);
}

function isIn(popup, item) {
    for (let i = item; i; i = i.parent) if (i === popup) return true;
    return false;
}

/// The press is over, or handed out: each drag is for its devices again.
export function release() {
    const left = held || [];
    held = null;
    for (const [d, devices] of left) if (!gone(d)) d.acceptedDevices = devices;
}

/// `popup` is being pressed: each drag that isn't in it leaves this press
/// alone. Only while Qt hands the press out: a drag that didn't take it then
/// never hears of its moves. So this ends by itself, also when the popup or
/// its window is gone before the press is over and nobody would say so. (And
/// with the press: after a stall the next one can come before that, and Qt
/// asks the drags it is for before it tells the popup.) A popup beneath this
/// one is told of the press after it, and changes nothing.
export function press(popup) {
    if (held) return;
    held = new Map();
    Qt.callLater(release);
    for (const d of drags) {
        if (gone(d) || isIn(popup, d.parent)) continue;
        // (In this order: one that couldn't be told isn't waited for.)
        const devices = d.acceptedDevices;
        d.acceptedDevices = 0;
        held.set(d, devices);
    }
}
