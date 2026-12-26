// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick

// A monthly or yearly repeat's day choices (TASK-1098) as one keyboard
// group, as a radio group is: one Tab stop that lands on the picked choice,
// Up / Down, Home / End, Space or Enter picking (RovingColumn). A pick makes
// the rows anew (their words follow the series' first day), so the focus
// goes on to the picked one.
RovingColumn {
    id: list
    /// The rows: MeetingForm's choiceRows ({text, on, th, pick}).
    property var rows: []
    items: [rep]
    /// `row` picked (`focused`: its radio had the focus, a key's pick).
    function pickRow(row, focused) {
        row.pick()
        if (focused)
            Qt.callLater(list.focusPicked)
    }
    function focusPicked() {
        for (let i = 0; i < rep.count; i++) {
            const it = rep.itemAt(i) as RepeatChoiceRadio
            if (it && it.on) {
                list.current = it
                list.lastIndex = i
                it.forceActiveFocus(Qt.OtherFocusReason)
                return
            }
        }
    }
    Repeater {
        id: rep
        model: list.rows
        // (Here, not in the delegate: the radios are made anew with every
        // change of the rows, and the group's own reads stay its own.)
        onItemAdded: (i, item) => {
            const radio = item as RepeatChoiceRadio
            const row = list.rows[i]
            radio.picked.connect(() => list.pickRow(row, radio.activeFocus))
            if (radio.on) {
                list.current = radio
                list.lastIndex = i
            }
        }
        RepeatChoiceRadio {
            required property var modelData
            th: modelData.th; text: modelData.text; on: modelData.on
            // (The group is the Tab stop, not each radio.)
            activeFocusOnTab: false
        }
    }
}
