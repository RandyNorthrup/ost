// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic
import "focus_within.mjs" as FocusWithin
import "mark_key.mjs" as MarkKey
import "roving.mjs" as Roving

// OneDrive's people picker in Link settings' "People you choose", as Copy
// link's sheet opens it in Teams (testpc2, 2026-12-08): the people as
// 28 tall chips (#F3F2F1, radius 16: picture, name 14/20, a 32 x 28
// remove button with a 16 px accent dismiss), then the box, 34 tall, 12 px,
// "To: Name, group, or email" or "Add another" in #605E5C, over a 1 px line
// (the text colour, the accent while typing, #A4262C with "Please enter a
// name or an email address."). What is typed asks for suggestions, shown
// under the box: 370 wide, 54 a person (a 40 px picture, the name at 60),
// three and a bit before the list scrolls. Pictures are SharePoint's
// (its grey figure for someone without a photo). The dialog keeps the people and
// does the asking; this draws them.
// By keyboard (TASK-0857): the chips are one Tab stop, Left and Right along
// them, Enter or Space removing one and going on to the next; then the box,
// which keeps the focus while Up and Down go through the suggestions (a screen
// reader hears each), Enter picks one (the first, if none was gone to), and
// Esc closes them until more is typed.
Item {
    id: picker
    /// The people chosen and the suggestions: SharePoint people picker
    /// entries ({DisplayText, EntityData: {ObjectId}, …}).
    property var people: []
    property var suggestions: []
    /// "Please enter a name or an email address." (Apply with no one).
    property bool error: false
    /// The dialog's colours and font.
    property color ink
    property color soft
    property color accent
    property color hover
    property color chipFill
    property color errorColor
    property color surface
    property string fontFamily
    /// An entry's picture as SharePoint's dialogs show it (SharePointPicture:
    /// "sp:<address>").
    function photoOf(e) {
        const mail = e && (e.EntityData && e.EntityData.Email || e.Description || String(e.Key || "").split("|").pop()) || ""
        return mail.indexOf("@") > 0 ? "sp:" + mail : ""
    }
    /// The backend, for SharePointPicture.
    property var photoSource: null
    readonly property alias input: box
    signal typed(string text)
    signal chosen(var person)
    signal removed(int index)

    readonly property real chipsHeight: people.length ? chips.height + 9 : 0
    height: chipsHeight + 35 + (error ? 20 : 0)
    // Fluent's keyboard outline (strokeFocus2, 2 px) on what has the focus.
    component FocusOutline: Rectangle {
        anchors.fill: parent; radius: 4
        visible: parent.activeFocus
        color: "transparent"
        border.width: 2; border.color: picker.ink
    }
    property bool closed: false
    /// The suggestion the arrows went to (its Key; mark_key.mjs): when more
    /// come in, the mark stays on that person, so that Enter doesn't take
    /// whoever took the place. With none, Enter takes the first; gone, Enter
    /// only marks the first.
    property string marked: ""
    /// Where it is (-1: none, or gone); Esc closed them.
    readonly property int at: MarkKey.at(suggestions, marked, s => s.Key)
    function enter() {
        const e = MarkKey.enter(suggestions, marked, s => s.Key)
        if (!e) return
        if (e.take !== undefined) { take(suggestions[e.take]); return }
        marked = suggestions[0].Key || ""
        box.Accessible.announce(suggestions[0].DisplayText)
    }
    /// Taken out: the chips are made anew, and the keyboard goes on to the
    /// next one.
    function remove(i) {
        const was = chips.keysAt()
        removed(i)
        if (was >= 0) chips.focusChip(was)
    }
    function move(key) {
        const to = Roving.gridStep(key, at, suggestions.length, 1)
        if (to < 0) return
        marked = suggestions[to].Key || ""
        suggestionList.positionViewAtIndex(to, ListView.Contain)
        box.Accessible.announce(suggestions[to].DisplayText)
    }
    function take(p) { chosen(p); box.text = ""; box.forceActiveFocus() }

    Flow {
        id: chips
        visible: picker.people.length > 0
        x: 1; y: 1; width: picker.width - 2; spacing: 2
        // The chips' keyboard group (a Flow, as RovingRow is for a Row);
        // the field is a stop of its own.
        property list<Item> items: [chipRep]
        property Item current: null
        property int lastIndex: -1
        activeFocusOnTab: picker.people.length > 0 || activeFocus
        onActiveFocusChanged: if (activeFocus) Roving.entered(chips)
        // keyboard-group: Left and Right go along the chips, Enter and Space remove one
        Keys.onPressed: e => { e.accepted = Roving.keyPressed(chips, e, Window.activeFocusItem, false, Application.layoutDirection === Qt.RightToLeft, it => it.Accessible.pressAction()) }
        /// The chip the keyboard is on, or -1.
        function keysAt() {
            for (let i = 0; i < chipRep.count; i++) if (FocusWithin.within(Window.activeFocusItem, chipRep.itemAt(i))) return i
            return -1
        }
        /// On chip `i`, or the last one; none left, on the field.
        function focusChip(i) { (chipRep.count > 0 ? chipRep.itemAt(Math.min(i, chipRep.count - 1)) : box).forceActiveFocus(Qt.TabFocusReason) }
        Repeater {
            id: chipRep
            model: picker.people
            Rectangle {
                id: chip
                required property var modelData
                required property int index
                width: chipName.implicitWidth + 37 + 32; height: 28; radius: 16
                color: picker.chipFill
                onActiveFocusChanged: if (activeFocus) chipRemove.forceActiveFocus(Qt.TabFocusReason)
                SharePointPicture { x: 1; size: 28; source: picker.photoSource; name: chip.modelData.DisplayText; photoId: picker.photoOf(chip.modelData) }
                Text { id: chipName; x: 37; anchors.verticalCenter: parent.verticalCenter; textFormat: Text.PlainText; text: chip.modelData.DisplayText; font.family: picker.fontFamily; font.pixelSize: 14; color: picker.ink }
                Rectangle {
                    id: chipRemove
                    x: parent.width - 32; width: 32; height: 28; radius: 16; color: removeHover.hovered ? picker.hover : "transparent"
                    FluentIcon { anchors.centerIn: parent; name: "dismiss-20"; size: 16; color: picker.accent }
                    HoverHandler { id: removeHover; cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: picker.remove(chip.index) }
                    FocusOutline { radius: 14 }
                    Accessible.onPressAction: picker.remove(chip.index)
                    Accessible.role: Accessible.Button
                    Accessible.name: qsTr("Remove %1").arg(chip.modelData.DisplayText)
                }
            }
        }
    }
    TextInput {
        id: box
        y: picker.chipsHeight; width: picker.width; height: 34
        verticalAlignment: TextInput.AlignVCenter
        font.family: picker.fontFamily; font.pixelSize: 12; color: picker.ink
        clip: true
        activeFocusOnTab: true
        onTextChanged: { picker.marked = ""; picker.closed = false; picker.typed(text) }
        Keys.onDownPressed: e => { if (found.visible) picker.move(e.key) }
        Keys.onUpPressed: e => { if (found.visible) picker.move(e.key) }
        // (Esc is the sheet's once they are closed.)
        Keys.onEscapePressed: e => { e.accepted = found.visible; picker.closed = true }
        function takeFound(e) { if (!picker.closed && !e.isAutoRepeat) picker.enter() }
        Keys.onReturnPressed: e => takeFound(e)
        Keys.onEnterPressed: e => takeFound(e)
        Text { visible: !box.text; anchors.verticalCenter: parent.verticalCenter; text: picker.people.length ? qsTr("Add another") : qsTr("To: Name, group, or email"); font: box.font; color: picker.soft }
        Accessible.role: Accessible.EditableText
        Accessible.name: picker.people.length ? qsTr("Add another") : qsTr("To: Name, group, or email")
    }
    Rectangle {
        y: box.y + box.height; width: picker.width; height: 1
        color: picker.error ? picker.errorColor : box.activeFocus ? picker.accent : picker.ink
    }
    Item {
        visible: picker.error
        y: box.y + box.height + 1; width: picker.width; height: 20
        FluentIcon { x: 4; y: 6; size: 12; name: "error-circle-12"; color: picker.errorColor }
        Text { x: 19; y: 4; textFormat: Text.PlainText; text: qsTr("Please enter a name or an email address."); font.family: picker.fontFamily; font.pixelSize: 12; color: picker.errorColor }
        Accessible.role: Accessible.AlertMessage
        Accessible.name: qsTr("Please enter a name or an email address.")
    }
    Popup {
        id: found
        visible: picker.suggestions.length > 0 && box.activeFocus && !picker.closed
        x: 0; y: box.y + 39
        width: 370; height: Math.min(150, picker.suggestions.length * 54); padding: 0
        closePolicy: Popup.NoAutoClose; focus: false
        background: FluentSurface { depth: 8; radius: 2; color: picker.surface }
        ListView {
            id: suggestionList
            anchors.fill: parent; clip: true
            model: picker.suggestions
            boundsBehavior: Flickable.StopAtBounds
            // keyboard-group: the box's Up, Down, Enter and Esc go through the rows
            delegate: Rectangle {
                id: suggestion
                required property var modelData
                required property int index
                width: suggestionList.contentHeight > suggestionList.height ? 355 : 370; height: 54
                color: suggestionHover.hovered || index === picker.at ? picker.hover : "transparent"
                SharePointPicture { x: 12; y: 7; size: 40; source: picker.photoSource; name: suggestion.modelData.DisplayText; photoId: suggestion.modelData.EntityType === "User" ? picker.photoOf(suggestion.modelData) : "" }
                Text { x: 60; y: 17; textFormat: Text.PlainText; text: suggestion.modelData.DisplayText; font.family: picker.fontFamily; font.pixelSize: 14; color: picker.ink }
                HoverHandler { id: suggestionHover; cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: picker.take(suggestion.modelData) }
                FocusOutline { visible: suggestion.index === picker.at }
                Accessible.selected: index === picker.at
                Accessible.role: Accessible.ListItem
                Accessible.name: suggestion.modelData.DisplayText
            }
        }
    }
}
