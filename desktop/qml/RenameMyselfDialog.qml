// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls
import "roster_sections.mjs" as RosterSections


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
    // (No meeting's people: your own name; what is typed in it stays when a
    // meeting's masking tightens. TASK-0642.)
    property bool keepOnMasking: true
    /// The window's theme and backend (its creator passes them in).
    property Theme th
    property var core: null
    parent: Overlay.overlay
    modal: true; focus: true
    padding: 0
    width: 500; height: 252 + (error ? 20 : 0)
    anchors.centerIn: Overlay.overlay
    closePolicy: Popup.CloseOnEscape
    background: FluentSurface { depth: 64; radius: 8; color: root.th.surface }
    Overlay.modal: Rectangle { color: root.th.dialogScrim }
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
        font.family: root.th.font; font.pixelSize: 20; font.weight: Font.DemiBold
        color: root.th.text
        Accessible.role: Accessible.Heading
        Accessible.name: text
    }
    KeyStop {
        id: closeStop
        th: root.th; label: qsTr("Close")
        x: root.width - 56.67; y: 24.67; width: 32; height: 31.33; radius: 4
        color: hovered ? root.th.menuHover : "transparent"
        onClicked: root.close()
        FluentIcon { anchors.centerIn: parent; name: "dismiss-20"; size: 20; color: root.th.onFill(closeStop, root.th.textStrong) }
    }
    Text {
        id: subtitle
        x: 24.67; y: 68; width: root.width - 49.33
        wrapMode: Text.Wrap
        textFormat: Text.StyledText
        text: root.th.esc(qsTr("Edit your display name for this meeting"))
              + " <a href=\"https://aka.ms/edit-participant-name-documentation\">" + root.th.esc(qsTr("Learn more")) + "</a>"
        linkColor: root.th.brandForeground1
        font.family: root.th.font; font.pixelSize: 12
        color: root.th.textStrong
        onLinkActivated: link => root.core.openExternal(link)
        LinkStop { th: root.th; label: qsTr("Learn more"); onFollowed: root.core.openExternal("https://aka.ms/edit-participant-name-documentation") }
        HoverHandler { cursorShape: subtitle.hoveredLink ? Qt.PointingHandCursor : Qt.ArrowCursor }
    }
    Text {
        id: label
        x: 24.67; y: subtitle.y + subtitle.height + 16
        text: qsTr("Display name")
        font.family: root.th.font; font.pixelSize: 12
        color: root.th.text
    }
    Rectangle {
        id: hcFill2
        x: 24.67; y: label.y + label.height + 4; width: root.width - 49.33; height: 32; radius: 4
        color: root.th.surface
        border.color: root.error ? root.th.danger : root.th.stroke; border.width: root.error ? 1 : 0.67
        Rectangle {
            anchors.bottom: parent.bottom; anchors.horizontalCenter: parent.horizontalCenter
            width: parent.width - 2; height: field.activeFocus ? 2 : root.th.tableBorder
            color: root.error ? root.th.danger : field.activeFocus ? root.th.brand : root.th.textSecondary
        }
        FieldLine {
            id: field
            th: root.th
            x: 12; width: parent.width - 24 - (root.error ? 20 : 0); height: 32
            label: qsTr("Display name")
            hint: qsTr("New Name")
            hintColor: root.th.onFill(hcFill2, root.th.textSecondary)
            color: root.th.onFill(hcFill2, root.th.text)
            maximumLength: 100
            onAccepted: root.save()
            Accessible.description: root.error ? errorText.text : ""
        }
        FluentIcon {
            visible: root.error
            anchors.right: parent.right; anchors.rightMargin: 8; anchors.verticalCenter: parent.verticalCenter
            name: "error-circle-12"; size: 12; color: root.th.danger
        }
    }
    Text {
        id: errorText
        visible: root.error
        x: 24.67; y: hcFill2.y + hcFill2.height + 4
        text: qsTr("Invalid character")
        font.family: root.th.font; font.pixelSize: 12
        color: root.th.danger
        Accessible.role: Accessible.AlertMessage
        Accessible.name: text
    }
    Row {
        x: root.width - 24.67 - width; y: root.height - 24.67 - 31.33; spacing: 8
        DialogStop { th: root.th; label: qsTr("Cancel"); height: 31.33; onClicked: root.close() }
        DialogStop { th: root.th; label: qsTr("Save"); primary: true; enabledState: !root.error; height: 31.33; onClicked: root.save() }
    }
}
