// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import "mark_key.mjs" as MarkKey

// The marked row of a list of suggestions under a field that keeps the
// keyboard (TASK-0857.01): Enter takes it, Up and Down move it, and a screen
// reader hears its name, as the focus never leaves the field. The first row
// is marked until the arrows move; the mark stays on its item when the rows
// change under it (mark_key.mjs).
//   SuggestMark { id: mark; field: input; shown: list.visible; rows: list.hits
//                 function keyOf(p) { return p.mail }
//                 function nameOf(p) { return p.name } }
//   Keys.onDownPressed: e => e.accepted = mark.step(1)
QtObject {
    id: mark
    /// The field, whose text the rows are for.
    required property TextInput field
    property bool shown: false
    property var rows: []
    /// A row's key, and what a screen reader hears for it (each list's own).
    function keyOf(row) { return row.id || "" }
    function nameOf(row) { return row.name || "" }
    /// The key of the item the arrows went to ("": none, so the first row).
    property string key: ""
    /// The marked row (-1: the item it was on is gone).
    readonly property int current: key ? MarkKey.at(rows, key, keyOf) : 0

    // Other words typed, or another field: the first row again.
    readonly property string text: field ? field.text : ""
    onTextChanged: key = ""
    onFieldChanged: key = ""
    onShownChanged: if (!shown) key = ""

    /// Up or Down (true: the list took the key).
    function step(by) {
        if (!shown || !rows.length) return false
        const i = Math.max(0, Math.min(rows.length - 1, current + by))
        key = keyOf(rows[i])
        speak(rows[i])
        return true
    }
    /// The row Enter takes, or null. The marked item gone meanwhile, the
    /// first is marked and said, and a second Enter takes it.
    function take() {
        const e = MarkKey.enter(rows, key, keyOf)
        if (!e) return null
        if (e.take !== undefined) return rows[e.take]
        key = keyOf(rows[0])
        speak(rows[0])
        return null
    }
    /// A row's name went to the screen reader.
    signal spoken(string words)
    function speak(row) {
        say.stop()
        if (!field) return
        field.Accessible.announce(nameOf(row))
        spoken(nameOf(row))
    }

    // The first row is said too once the typing has paused: Enter takes it.
    readonly property string first: shown && rows.length ? keyOf(rows[0]) : ""
    onFirstChanged: if (first && !key) say.restart(); else say.stop()
    property Timer say: Timer {
        interval: 600
        onTriggered: if (mark.shown && !mark.key && mark.rows.length) mark.speak(mark.rows[0])
    }
}
