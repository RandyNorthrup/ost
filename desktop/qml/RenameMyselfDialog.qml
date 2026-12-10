import QtQuick
import QtQuick.Controls
import "roster_sections.mjs" as RosterSections

// theme and the other context objects Main.qml and Rust register are
// invisible to qmllint.
// qmllint disable unqualified

// Teams' Edit display name (roster-rename-myself-dialog, from the People
// pane's ··· on yourself; TASK-0623): the title with Close, "Edit your
// display name for this meeting" and a Learn more link, the "Display name"
// label over a box (placeholder "New Name", at most 100 characters,
// holding your name for the meeting), "Invalid character" under it for a
// character Teams refuses, then Cancel and Save (off while the name is
// refused; Enter saves). Its size follows BreakoutTextDialog's (Teams'
// Fluent dialog); not measured against Teams (the test tenant's meetings
// don't enable renaming).
Popup {
    id: root
    parent: Overlay.overlay
    modal: true; focus: true
    padding: 0
    width: 500; height: 252 + (error ? 20 : 0)
    anchors.centerIn: Overlay.overlay
    closePolicy: Popup.CloseOnEscape
    background: FluentSurface { depth: 64; radius: 8; color: theme.surface }
    Overlay.modal: Rectangle { color: Qt.rgba(0, 0, 0, 0.4) }
    property string current: ""
    signal confirmed(string name)
    readonly property bool error: RosterSections.invalidName(field.text)
    function show(name) { current = name || ""; field.text = current; open(); field.forceActiveFocus(); field.selectAll() }
    function save() { if (error) return; close(); confirmed(field.text.trim()) }

    Text {
        x: 24.67; y: 24.67; width: root.width - 89.33; height: 31.33
        verticalAlignment: Text.AlignVCenter
        elide: Text.ElideRight
        text: qsTr("Edit display name", "calling:kbimxwmi6")
        font.family: theme.font; font.pixelSize: 20; font.weight: Font.DemiBold
        color: theme.text
        Accessible.role: Accessible.Heading
        Accessible.name: text
    }
    Rectangle {
        id: hcFill1
        x: root.width - 56.67; y: 24.67; width: 32; height: 31.33; radius: 4
        color: closeHover.hovered ? theme.menuHover : "transparent"
        FluentIcon { anchors.centerIn: parent; name: "dismiss-20"; size: 20; color: theme.onFill(hcFill1, theme.textStrong) }
        HoverHandler { id: closeHover; cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: root.close() }
        Accessible.role: Accessible.Button
        Accessible.name: qsTr("Close")
    }
    Text {
        id: subtitle
        x: 24.67; y: 68; width: root.width - 49.33
        wrapMode: Text.Wrap
        textFormat: Text.StyledText
        text: theme.esc(qsTr("Edit your display name for this meeting"))
              + " <a href=\"https://aka.ms/edit-participant-name-documentation\">" + theme.esc(qsTr("Learn more")) + "</a>"
        linkColor: theme.brandForeground1
        font.family: theme.font; font.pixelSize: 12
        color: theme.textStrong
        onLinkActivated: link => backend.openExternal(link)
        HoverHandler { cursorShape: subtitle.hoveredLink ? Qt.PointingHandCursor : Qt.ArrowCursor }
    }
    Text {
        id: label
        x: 24.67; y: subtitle.y + subtitle.height + 16
        text: qsTr("Display name")
        font.family: theme.font; font.pixelSize: 12
        color: theme.text
    }
    Rectangle {
        id: hcFill2
        x: 24.67; y: label.y + label.height + 4; width: root.width - 49.33; height: 32; radius: 4
        color: theme.surface
        border.color: root.error ? theme.danger : theme.stroke; border.width: root.error ? 1 : 0.67
        Rectangle {
            anchors.bottom: parent.bottom; anchors.horizontalCenter: parent.horizontalCenter
            width: parent.width - 2; height: field.activeFocus ? 2 : 0.67
            color: root.error ? theme.danger : field.activeFocus ? theme.brand : theme.textSecondary
        }
        TextInput {
            id: field
            x: 12; width: parent.width - 24 - (root.error ? 20 : 0); height: 32
            verticalAlignment: TextInput.AlignVCenter
            maximumLength: 100
            font.family: theme.font; font.pixelSize: 14; color: theme.onFill(hcFill2, theme.text)
            selectByMouse: true; clip: true
            onAccepted: root.save()
            Accessible.role: Accessible.EditableText
            Accessible.name: label.text
            Accessible.description: root.error ? errorText.text : ""
            Text {
                visible: !field.text.length
                anchors.verticalCenter: parent.verticalCenter
                text: qsTr("New Name")
                font: field.font; color: theme.onFill(hcFill2, theme.textSecondary)
            }
        }
        FluentIcon {
            visible: root.error
            anchors.right: parent.right; anchors.rightMargin: 8; anchors.verticalCenter: parent.verticalCenter
            name: "error-circle-12"; size: 12; color: theme.danger
        }
    }
    Text {
        id: errorText
        visible: root.error
        x: 24.67; y: hcFill2.y + hcFill2.height + 4
        text: qsTr("Invalid character")
        font.family: theme.font; font.pixelSize: 12
        color: theme.danger
        Accessible.role: Accessible.AlertMessage
        Accessible.name: text
    }
    Row {
        x: root.width - 24.67 - width; y: root.height - 24.67 - 31.33; spacing: 8
        Rectangle {
            id: hcFill3
            width: 96; height: 31.33; radius: 4
            color: cancelHover.hovered ? theme.menuHover : theme.surface
            border.color: theme.stroke; border.width: 0.67
            Text { anchors.centerIn: parent; text: qsTr("Cancel"); font.family: theme.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: theme.onFill(hcFill3, theme.text) }
            HoverHandler { id: cancelHover; cursorShape: Qt.PointingHandCursor }
            TapHandler { onTapped: root.close() }
            Accessible.role: Accessible.Button
            Accessible.name: qsTr("Cancel")
        }
        Rectangle {
            id: hcFill4
            width: 96; height: 31.33; radius: 4
            color: root.error ? theme.bgDisabled : okHover.hovered ? theme.brandHover : theme.brandFill
            Text { anchors.centerIn: parent; text: qsTr("Save"); font.family: theme.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: theme.onFill(hcFill4, root.error ? theme.disabled : theme.textOnBrand) }
            HoverHandler { id: okHover; cursorShape: root.error ? Qt.ArrowCursor : Qt.PointingHandCursor }
            TapHandler { enabled: !root.error; onTapped: root.save() }
            Accessible.role: Accessible.Button
            Accessible.name: qsTr("Save")
        }
    }
}
