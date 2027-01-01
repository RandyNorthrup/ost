// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import "card_grid.mjs" as Cards

// Cards in rows, a Repeater's in the Flow, Grid or Column put in here, as one
// Tab stop (TASK-0857): the arrows go from card to card, Home and End to the
// first and the last, Enter or Space presses one through its accessible press
// action. Tab comes back to the card left. The keyboard follows its card when
// they are made anew, or goes to the one in its place:
//     CardGrid { cards: rep; keys: apps.map(a => a.id); columns: 3; Flow { Repeater { id: rep … } } }
// It is as large as what is put in it.
FocusScope {
    id: grid
    /// What makes the cards: each item is one, or has it as its `card`.
    property Repeater cards: null
    /// What tells the cards apart, in their order.
    property list<string> keys
    property int columns: 1
    /// The keyboard was here and no card is left for it.
    signal emptied()
    /// The keyboard's card, and its place.
    property string at: ""
    property int atIndex: 0

    implicitWidth: childrenRect.width; implicitHeight: childrenRect.height
    readonly property Item focusedItem: Window.activeFocusItem
    onFocusedItemChanged: if (focusedItem === grid) Qt.callLater(grid.settle)
    // (Other cards came while the keyboard was elsewhere: it starts over.)
    onKeysChanged: if (!activeFocus && keys.indexOf(at) < 0) { at = ""; atIndex = 0 }
    function settle() {
        if (focusedItem !== grid) return
        const i = Cards.land(Array.from(keys), at, atIndex)
        if (i < 0 || !goTo(i)) grid.emptied()
    }
    function cardPlace(i: int): var { return cards ? cards.itemAt(i) : null }
    /// The focus on card `i`; false if it isn't there.
    function goTo(i: int): bool {
        const made = cardPlace(i)
        if (!made) return false
        const card = made.card || made
        at = keys[i]
        atIndex = i
        card.forceActiveFocus(Qt.TabFocusReason)
        return true
    }
    activeFocusOnTab: keys.length > 0 || activeFocus
    // keyboard-group: the arrows go from card to card, Enter and Space press one
    Keys.onPressed: e => {
        if (e.modifiers & (Qt.ControlModifier | Qt.AltModifier | Qt.MetaModifier) || focusedItem === grid) return
        if (e.key === Qt.Key_Return || e.key === Qt.Key_Enter || e.key === Qt.Key_Space) {
            e.accepted = true
            // (A held key presses once.)
            if (!e.isAutoRepeat) focusedItem.Accessible.pressAction()
            return
        }
        const n = Cards.move(e.key, atIndex, keys.length, columns, Application.layoutDirection === Qt.RightToLeft)
        if (n < 0) return
        e.accepted = true
        goTo(n)
    }
}
