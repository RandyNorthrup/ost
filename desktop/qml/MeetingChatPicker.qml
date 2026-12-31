pragma ComponentBehavior: Bound
// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Window
import "focus_within.mjs" as FocusWithin
import "mark_key.mjs" as MarkKey
import "roving.mjs" as Roving

// Teams' "Add a chat as a tab" picker (MeetingChatPeopleTrigger, read in
// Teams' meeting-relevant-people code and measured on winpc 2026-11-27):
// a popover the meeting chat pane's width right under its header, with
// "Select a participant" (a 34 tall field, 9 px in, the brand underline
// while focused) over the meeting's people, or "No one to show here yet".
// Picking someone adds them to the field (several make a group chat);
// Enter or Tab, or closing it any way but Escape, opens the chat as a tab.
// By keyboard (TASK-1419): the field keeps the focus while Up and Down go
// through the people (a screen reader hears each) and Enter or Tab adds the
// one gone to; with nobody to add, Tab goes on. Shift+Tab goes to the people
// picked: one stop, Left and Right along them, Enter or Space takes one out.
Popup {
    id: root
    // (No meeting's people: meeting chats by their titles; what is typed in it stays when a
    // meeting's masking tightens. TASK-0642.)
    property bool keepOnMasking: true
    /// The window's theme, typed (one context lookup for the whole file).
    readonly property Theme th: theme
    /// The meeting's people you can chat with: [{id, name}].
    property var people: []
    /// Picked so far, in order.
    property var selected: []
    signal submitted(var people)
    property bool cancelled: false
    /// The list's room: what's left of the window under the field.
    property real maxListHeight: 300
    padding: 0
    focus: true
    closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutside
    background: FluentSurface { depth: 8; radius: 4; color: root.th.surface }
    readonly property var shown: {
        const q = field.text.trim().toLowerCase()
        return people.filter(p => !selected.some(s => s.id === p.id) && (!q || (p.name || "").toLowerCase().indexOf(q) >= 0))
    }
    /// Open under the pane header the button sits in.
    function openFor(button) {
        const header = button.parent
        parent = header
        x = 0; y = header.height
        width = header.width
        const below = header.mapToItem(null, 0, header.height)
        const winH = header.Window.window ? header.Window.window.height : 640
        maxListHeight = Math.max(80, winH - below.y - 9 - 34 - 6 - 8 - 12)
        selected = []; field.text = ""; marked = ""; cancelled = false
        open()
        field.forceActiveFocus()
    }
    /// The person the arrows went to (their id; mark_key.mjs): the mark stays
    /// on them as people join and leave.
    property string marked: ""
    readonly property int at: MarkKey.at(shown, marked, p => p.id)
    function move(key) {
        const to = Roving.gridStep(key, at, shown.length, 1)
        if (to < 0) return
        marked = shown[to].id
        peopleList.positionViewAtIndex(to, ListView.Contain)
        field.Accessible.announce(shown[to].name)
    }
    /// Enter or Tab in the field: adds the person gone to (gone meanwhile,
    /// the first is marked and said instead); with none, opens the chat, with
    /// the first person when nobody is picked. False: there is nobody.
    function confirm() {
        if (marked) {
            const e = MarkKey.enter(shown, marked, p => p.id)
            if (e && e.take !== undefined) { pick(shown[e.take]); return true }
            marked = e ? shown[0].id : ""
            if (e) { field.Accessible.announce(shown[0].name); return true }
        }
        if (selected.length === 0 && shown.length > 0) pick(shown[0])
        if (selected.length > 0) submit()
        return selected.length > 0
    }
    /// Taken out: the chips are made anew, and the keyboard goes on to the
    /// next one.
    function remove(i) {
        const was = chips.keysAt()
        selected = selected.filter((_, n) => n !== i)
        if (was >= 0) chips.focusChip(was)
    }
    function pick(p) { marked = ""; selected = selected.concat([p]); field.text = ""; field.forceActiveFocus() }
    function submit() { close() }
    onAboutToHide: {
        // Teams: Escape cancels; any other way out opens what was picked.
        if (!cancelled && selected.length > 0) Qt.callLater(root.submitted, selected.slice())
    }
    Shortcut { sequence: "Escape"; enabled: root.visible; onActivated: { root.cancelled = true; root.close() } }

    contentItem: Column {
        width: root.width
        topPadding: 9; bottomPadding: 8
        spacing: 0
        Rectangle {
            id: box
            x: 9; width: root.width - 18; height: Math.max(34, chips.height + 8)
            radius: 4
            color: root.th.input
            border.width: 0.67; border.color: root.th.stroke
            Flow {
                id: chips
                x: 8; y: 4; width: parent.width - 16
                spacing: 4
                // The chips' keyboard group (a Flow, as RovingRow is for a
                // Row); the field is a stop of its own.
                property list<Item> items: [chipRep]
                property Item current: null
                property int lastIndex: -1
                activeFocusOnTab: root.selected.length > 0 || activeFocus
                onActiveFocusChanged: if (activeFocus) Roving.entered(chips)
                // keyboard-group: Left and Right go along the chips, Enter and Space remove one
                Keys.onPressed: e => { e.accepted = Roving.keyPressed(chips, e, Window.activeFocusItem, false, Application.layoutDirection === Qt.RightToLeft, it => it.Accessible.pressAction()) }
                /// The chip the keyboard is on, or -1.
                function keysAt() {
                    for (let i = 0; i < chipRep.count; i++) if (FocusWithin.within(Window.activeFocusItem, chipRep.itemAt(i))) return i
                    return -1
                }
                /// On chip `i`, or the last one; none left, on the field.
                function focusChip(i) { (chipRep.count > 0 ? chipRep.itemAt(Math.min(i, chipRep.count - 1)) : field).forceActiveFocus(Qt.TabFocusReason) }
                Repeater {
                    id: chipRep
                    model: root.selected
                    Rectangle {
                        id: chip
                        required property var modelData
                        required property int index
                        height: 24; radius: 4
                        width: chipRow.implicitWidth + 8
                        color: root.th.pick("#F0F0F0", "#3D3D3D", "#000000")
                        Row {
                            id: chipRow
                            x: 4; anchors.verticalCenter: parent.verticalCenter
                            spacing: 4
                            Avatar { size: 16; name: chip.modelData.name; photoId: chip.modelData.id; anchors.verticalCenter: parent.verticalCenter }
                            Text { textFormat: Text.PlainText; text: chip.modelData.name; font.family: root.th.font; font.pixelSize: 12; color: root.th.text; anchors.verticalCenter: parent.verticalCenter }
                            FluentIcon {
                                name: "dismiss-12"; size: 12; color: root.th.textStrong; anchors.verticalCenter: parent.verticalCenter
                                TapHandler { onTapped: root.remove(chip.index) }  // keyboard: the chip is the stop, Enter or Space takes it out
                                Accessible.ignored: true
                            }
                        }
                        FocusRing { th: root.th }
                        Accessible.onPressAction: root.remove(chip.index)
                        Accessible.role: Accessible.Button
                        Accessible.name: qsTr("Remove %1").arg(chip.modelData.name)
                    }
                }
                FieldLine {
                    id: field
                    th: root.th; label: qsTr("Select a participant")
                    hint: root.selected.length === 0 ? label : ""; hintColor: root.th.textSecondary
                    width: Math.max(80, chips.width - (root.selected.length ? 120 : 0)); height: 24
                    onTextEdited: root.marked = ""
                    Keys.onPressed: e => {
                        if (e.key === Qt.Key_Return || e.key === Qt.Key_Enter) {
                            if (!e.isAutoRepeat) root.confirm()
                            e.accepted = true
                        } else if (e.key === Qt.Key_Tab && !(e.modifiers & Qt.ShiftModifier)) {
                            e.accepted = root.confirm()
                        } else if (e.key === Qt.Key_Down || e.key === Qt.Key_Up) {
                            root.move(e.key); e.accepted = true
                        } else if (e.key === Qt.Key_Backspace && !field.text && root.selected.length > 0) {
                            root.selected = root.selected.slice(0, -1); e.accepted = true
                        }
                    }
                    Accessible.description: qsTr("Enter or Tab to open chat.")
                }
            }
            Rectangle {
                anchors.bottom: parent.bottom; x: 1; width: parent.width - 2; height: field.activeFocus ? 2 : root.th.tableBorder
                color: field.activeFocus ? root.th.brand : root.th.pick("#616161", "#ADADAD", "#FFFFFF")
            }
        }
        Item { width: 1; height: 6 }
        Text {
            visible: root.shown.length === 0
            x: 7; height: 32; verticalAlignment: Text.AlignVCenter
            text: root.people.length === 0 ? qsTr("No one to show here yet") : qsTr("No people found")
            font.family: root.th.font; font.pixelSize: 14
            color: root.th.text
        }
        // The people (40 px rows), scrolling within the window.
        ListView {
            id: peopleList
            width: root.width
            height: Math.min(contentHeight, root.maxListHeight)
            visible: count > 0
            clip: true
            interactive: contentHeight > height
            boundsBehavior: Flickable.StopAtBounds
            model: root.shown
            // keyboard-group: the field's Up, Down, Enter and Tab go through the rows
            ScrollBar.vertical: ScrollBar { policy: ScrollBar.AsNeeded }
            delegate: Rectangle {
                id: opt
                required property var modelData
                required property int index
                readonly property bool marked: index === root.at
                x: 4; width: peopleList.width - 8; height: 40; radius: 4
                color: optHover.hovered || marked ? root.th.menuHover : "transparent"
                Avatar { x: 8; size: 28; name: opt.modelData.name; photoId: opt.modelData.id; anchors.verticalCenter: parent.verticalCenter }
                Text {
                    x: 44; width: parent.width - 52; anchors.verticalCenter: parent.verticalCenter
                    textFormat: Text.PlainText
                    text: opt.modelData.name; elide: Text.ElideRight
                    font.family: root.th.font; font.pixelSize: 14
                    color: root.th.onFill(opt, root.th.text)
                }
                HoverHandler { id: optHover; cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: root.pick(opt.modelData) }
                Rectangle {
                    visible: opt.marked
                    anchors.fill: parent; radius: 4
                    color: "transparent"
                    border.width: 2; border.color: root.th.focusRing(opt)
                }
                Accessible.selected: marked
                Accessible.role: Accessible.ListItem
                Accessible.name: qsTr("Add %1").arg(opt.modelData.name)
            }
        }
    }
}
