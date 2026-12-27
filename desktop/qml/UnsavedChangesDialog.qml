// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls

// The classic webinar and town hall form's question on closing its window
// with something not saved (Teams 26334's own code, its beforeunload; not
// yet compared with Teams on screen): "Unsaved changes", "Do you want to
// save your changes?", Discard changes and Save. Save keeps the window: the
// question goes once it is saved, and stays and says so when it isn't.
// Discard changes closes the window. The X, Esc or a click beside it: back
// to the form. The same dialog asks to save before the navigation goes to
// another page of an event not saved yet (`first`, TASK-1245; Teams' own
// words): Save saves and `saved` opens the page, Cancel or the X goes back.
// Fluent's Dialog: 600 wide, radius 8, padding 24, the title
// 20/28, the text 14/20, buttons 32 tall and at least 96 wide.
Popup {
    id: root
    /// The window's theme.
    required property Theme th
    /// Whether Save can be pressed (the form has a title and isn't saving).
    property bool canSave: true
    /// "Save your details first", for another page of the navigation.
    property bool first: false
    readonly property string heading: first ? qsTr("Save your details first", "virtualEvents:kcyd14aez") : qsTr("Unsaved changes")
    signal save()
    signal discarded()
    /// Saved from here, the dialog closed.
    signal saved()
    /// Save was pressed here, and not answered yet.
    property bool asked: false
    property bool failed: false
    /// Why, as the window's notice says it.
    property string why: ""
    /// The save's answer.
    function answered(ok, reason) {
        if (!asked) return
        asked = false
        if (!ok) { why = reason || ""; failed = true; return }
        close()
        saved()
    }
    parent: Overlay.overlay
    modal: true; dim: true; focus: true
    anchors.centerIn: Overlay.overlay
    width: 600; padding: 24
    closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutside
    Overlay.modal: Rectangle { color: root.th.dialogScrim }
    onAboutToShow: { asked = false; failed = false; why = "" }
    // (Closed while it saves: the save goes on, and nothing waits for it.)
    onClosed: asked = false
    onOpened: closeButton.forceActiveFocus()
    background: FluentSurface { depth: 64; radius: 8; color: root.th.surface }
    contentItem: Column {
        spacing: 8
        Accessible.role: Accessible.Dialog
        Accessible.name: root.heading
        Item {
            width: parent.width; height: 32
            Text { anchors.verticalCenter: parent.verticalCenter; textFormat: Text.PlainText; text: root.heading; font.family: root.th.font; font.pixelSize: 20; font.weight: Font.DemiBold; color: root.th.text; Accessible.role: Accessible.Heading; Accessible.name: text }
            EventButton { id: closeButton; objectName: "unsavedClose"; th: root.th; anchors.right: parent.right; width: 32; pad: 6; icon: "dismiss-20"; Accessible.name: qsTr("Close"); onClicked: root.close() }
        }
        Text { width: parent.width; wrapMode: Text.Wrap; textFormat: Text.PlainText; text: root.first ? qsTr("Please fill out and save your details before continuing.", "virtualEvents:kaujkb9wq") : qsTr("Do you want to save your changes?"); font.family: root.th.font; font.pixelSize: 14; lineHeight: 20; lineHeightMode: Text.FixedHeight; color: root.th.text }
        Text {
            id: problem
            objectName: "unsavedProblem"
            visible: root.failed
            width: parent.width; wrapMode: Text.Wrap; textFormat: Text.PlainText
            text: root.first && root.why ? root.why : qsTr("Unable to save changes. Let's try again.")
            font.family: root.th.font; font.pixelSize: 14; lineHeight: 20; lineHeightMode: Text.FixedHeight; color: root.th.danger
            onVisibleChanged: if (visible) Accessible.announce(text)
            Accessible.role: Accessible.AlertMessage; Accessible.name: text
        }
        Item { width: 1; height: 8 }
        Row {
            anchors.right: parent.right
            spacing: 8
            EventButton { objectName: "unsavedDiscard"; th: root.th; outlined: true; width: Math.max(96, implicitWidth); text: root.first ? qsTr("Cancel") : qsTr("Discard changes"); onClicked: { root.close(); if (!root.first) root.discarded() } }
            EventButton { objectName: "unsavedSave"; th: root.th; primary: true; width: Math.max(96, implicitWidth); text: qsTr("Save"); usable: root.canSave && !root.asked; onClicked: { root.failed = false; root.asked = true; root.save() } }
        }
    }
}
