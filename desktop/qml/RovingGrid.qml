// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import "grid_keys.mjs" as GridKeys

// A grid of choices by keyboard (TASK-0857): one Tab stop, the arrow keys
// through `items`, Home and End, Enter or Space pressing the focused one
// (grid_keys.mjs). It holds the items, or the Flickable or Grid they lie in,
// and places nothing itself. Each item has a `stopKey` that tells it from the
// others, a role, a name and a press action:
// `RovingGrid { cols: 6; items: [rep]; Repeater { id: rep … } }`.
FocusScope {
    id: grid
    /// The items, in order (a Repeater stands for its items).
    property list<Item> items
    /// How many to a row.
    property int cols: 1
    /// The chosen item's stopKey: Tab lands there (undefined: on the item left).
    property var chosen: undefined
    /// The arrows choose too: a radio group that a Save follows.
    property bool chooses: false
    /// Where the focus goes when its item is gone (null: the one in its place).
    property Item onward: null
    /// For a grid without even rows: step(key, i, stops), the place the key
    /// goes to (-1: it doesn't move).
    property var step: null
    /// The stopKey and the place of the item the keyboard was on.
    property var at: undefined
    property int atIndex: 0
    readonly property Item focusedItem: Window.activeFocusItem
    /// Forgets the item left: Tab lands on the first, or the chosen one.
    function reset() { at = undefined; atIndex = 0; fresh = true }
    property bool fresh: false
    function settle() { GridKeys.settled(grid, focusedItem) }
    onFocusedItemChanged: if (focusedItem === grid) Qt.callLater(grid.settle)
    onActiveFocusChanged: if (activeFocus) {
        // (A focus scope gives the focus back to the item that had it.)
        GridKeys.entered(grid, fresh ? null : focusedItem)
        fresh = false
    }
    activeFocusOnTab: true
    // keyboard-group: the arrows go through the items, Enter and Space press one
    Keys.onPressed: e => { e.accepted = GridKeys.keyPressed(grid, e, focusedItem, it => it.Accessible.pressAction()) }
}
