// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic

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
    function take(p) { chosen(p); box.text = ""; box.forceActiveFocus() }

    Flow {
        id: chips
        visible: picker.people.length > 0
        x: 1; y: 1; width: picker.width - 2; spacing: 2
        Repeater {
            model: picker.people
            Rectangle {
                id: chip
                required property var modelData
                required property int index
                width: chipName.implicitWidth + 37 + 32; height: 28; radius: 16
                color: picker.chipFill
                SharePointPicture { x: 1; size: 28; source: picker.photoSource; name: chip.modelData.DisplayText; photoId: picker.photoOf(chip.modelData) }
                Text { id: chipName; x: 37; anchors.verticalCenter: parent.verticalCenter; textFormat: Text.PlainText; text: chip.modelData.DisplayText; font.family: picker.fontFamily; font.pixelSize: 14; color: picker.ink }
                Rectangle {
                    x: parent.width - 32; width: 32; height: 28; radius: 16; color: removeHover.hovered ? picker.hover : "transparent"
                    FluentIcon { anchors.centerIn: parent; name: "dismiss-20"; size: 16; color: picker.accent }
                    HoverHandler { id: removeHover; cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: picker.removed(chip.index) }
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
        onTextChanged: picker.typed(text)
        Keys.onReturnPressed: if (picker.suggestions.length) picker.take(picker.suggestions[0])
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
        visible: picker.suggestions.length > 0 && box.activeFocus
        x: 0; y: box.y + 39
        width: 370; height: Math.min(150, picker.suggestions.length * 54); padding: 0
        closePolicy: Popup.NoAutoClose; focus: false
        background: FluentSurface { depth: 8; radius: 2; color: picker.surface }
        ListView {
            id: suggestionList
            anchors.fill: parent; clip: true
            model: picker.suggestions
            boundsBehavior: Flickable.StopAtBounds
            delegate: Rectangle {
                id: suggestion
                required property var modelData
                width: suggestionList.contentHeight > suggestionList.height ? 355 : 370; height: 54
                color: suggestionHover.hovered ? picker.hover : "transparent"
                SharePointPicture { x: 12; y: 7; size: 40; source: picker.photoSource; name: suggestion.modelData.DisplayText; photoId: suggestion.modelData.EntityType === "User" ? picker.photoOf(suggestion.modelData) : "" }
                Text { x: 60; y: 17; textFormat: Text.PlainText; text: suggestion.modelData.DisplayText; font.family: picker.fontFamily; font.pixelSize: 14; color: picker.ink }
                HoverHandler { id: suggestionHover; cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: picker.take(suggestion.modelData) }
                Accessible.role: Accessible.ListItem
                Accessible.name: suggestion.modelData.DisplayText
            }
        }
    }
}
