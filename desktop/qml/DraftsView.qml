// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic
import "cell_rows.mjs" as CellRows
import "draft_keys.mjs" as DraftKeys

// Quick views > Drafts, as Teams desktop lays it out (measured at 1x): a
// 380 px white list of chats with unsent text, and a hint beside it.
// By keyboard (TASK-0857): the Channels and Chats filters are one Tab stop,
// Left and Right along them, and the drafts one, Up, Down, Home and End along
// them (from the view too, as it opens); Enter or Space opens one, whatever
// Settings say about opening as you go, as opening a draft leaves this view
// for its chat. A draft that goes hands the keyboard to the one in its place.
Rectangle {
    id: root
    /// The window's theme, typed (one context lookup for the whole file).
    readonly property Theme th: theme
    /// [{id, name, peerMri, text, time}], newest first.
    property var drafts: []
    property string teamsJson: ""
    signal openDraft(string id, string name)
    property string chip: ""
    // (A reply's draft is its channel's.)
    readonly property var shown: drafts.filter(d => !chip || (chip === "channels") === DraftKeys.inChannel(d.id, root.teamsJson))
    color: root.th.surface
    // (The view has the focus as it opens: the first arrow goes to a draft,
    // and Tab to its filters: Qt would go from it to the window's first stop.)
    Keys.onPressed: e => {
        if (root.Window.activeFocusItem !== root || e.modifiers & (Qt.ControlModifier | Qt.AltModifier | Qt.MetaModifier)) return
        if (e.key === Qt.Key_Down || e.key === Qt.Key_Home) CellRows.goTo(list, 0, 0)
        else if (e.key === Qt.Key_Up || e.key === Qt.Key_End) CellRows.goTo(list, list.count - 1, 0)
        else if (e.key === Qt.Key_Tab) chips.forceActiveFocus(Qt.TabFocusReason)
        else return
        e.accepted = true
    }
    // Fluent's keyboard outline (strokeFocus2, 2 px) on what has the focus.
    component FocusOutline: Rectangle {
        anchors.fill: parent; radius: 4
        visible: parent.activeFocus
        color: "transparent"
        /// What it is drawn on (Theme.focusRing).
        property var over: parent
        border.width: 2; border.color: root.th.focusRing(over)
    }
    // A draft's row: what the arrows go to in it.
    component DraftRow: Item {
        required property var modelData
        required property list<Item> cells
    }
    onVisibleChanged: if (visible) forceActiveFocus()

    Rectangle {
        id: pane
        width: 380; height: parent.height
        color: root.th.surface
        Rectangle { anchors.right: parent.right; width: 1; height: parent.height; color: root.th.dividerSoft }

        Text {
            x: 32; y: 19
            text: qsTr("Drafts")
            font.family: root.th.font; font.pixelSize: 16; font.weight: Font.Bold
            color: root.th.text
        }
        RovingRow {
            id: chips
            items: [chipRep]
            x: 32; y: 69
            spacing: 4
            Repeater {
                id: chipRep
                model: [{ key: "channels", label: qsTr("Channels") }, { key: "chats", label: qsTr("Chats") }]
                delegate: Rectangle {
                    id: dchip
                    required property var modelData
                    readonly property bool on: root.chip === modelData.key
                    height: 24; radius: 12
                    width: chipText.implicitWidth + 16
                    color: on ? root.th.hc(root.th.brandTint, root.th.hcHighlight) : (dch.hovered ? root.th.rowHover : "transparent")
                    border.color: on ? root.th.brand : root.th.stroke
                    HoverHandler { id: dch; cursorShape: Qt.PointingHandCursor }
                    function flip() { root.chip = on ? "" : modelData.key }
                    TapHandler { onTapped: dchip.flip() }
                    FocusOutline { radius: 12 }
                    Accessible.onPressAction: dchip.flip()
                    Accessible.onToggleAction: dchip.flip()
                    Text {
                        id: chipText
                        anchors.centerIn: parent
                        textFormat: Text.PlainText
                        text: dchip.modelData.label
                        font.family: root.th.font; font.pixelSize: root.th.small
                        color: root.th.onFill(dchip, dchip.on ? root.th.brand : root.th.textStrong)
                    }
                    Accessible.role: Accessible.CheckBox
                    Accessible.name: modelData.label
                    Accessible.checked: on
                }
            }
        }

        ListView {
            id: list
            y: 106
            width: parent.width - 1; height: parent.height - y
            clip: true
            model: root.shown
            boundsBehavior: Flickable.StopAtBounds
            ScrollBar.vertical: ScrollBar { policy: ScrollBar.AsNeeded }
            // One Tab stop (cell_rows.mjs): the keyboard's draft and its place.
            property string at: ""
            property int atIndex: 0
            property int col: 0
            function keyOf(i) { return root.shown[i].id }
            function rowAt(i) {
                forceLayout()
                // (The current row stays made while it's scrolled away.)
                currentIndex = i
                positionViewAtIndex(i, ListView.Contain)
                return itemAtIndex(i)
            }
            function emptied() { chips.forceActiveFocus(Qt.OtherFocusReason) }
            function settle() { CellRows.settled(list, focusedItem) }
            readonly property Item focusedItem: Window.activeFocusItem
            onFocusedItemChanged: if (CellRows.unsettled(list, focusedItem)) Qt.callLater(list.settle)
            activeFocusOnTab: count > 0 || activeFocus
            keyNavigationEnabled: false
            highlightMoveDuration: 0
            // keyboard-group: the arrows go through the drafts, Enter and Space open one
            Keys.onPressed: e => { e.accepted = CellRows.keyPressed(list, e, focusedItem, Application.layoutDirection === Qt.RightToLeft, it => it.Accessible.pressAction()) }
            delegate: DraftRow {
                id: item
                cells: [face]
                width: list.width; height: 60
                Rectangle {
                    id: hcFill1
                    x: 16; width: parent.width - 32; height: parent.height; radius: root.th.radius
                    color: itemHover.hovered ? root.th.hc(root.th.pane, root.th.hcHighlight) : "transparent"
                }
                Avatar {
                    x: 32; y: 16
                    size: 32; name: item.modelData.name || "?"
                    photoId: item.modelData.peerMri || ""
                }
                Text {
                    x: 80; y: 13; width: parent.width - 80 - 56
                    textFormat: Text.PlainText
                    text: item.modelData.name || qsTr("Chat")
                    elide: Text.ElideRight
                    font.family: root.th.font; font.pixelSize: root.th.base; font.weight: Font.DemiBold
                    color: root.th.onFill(hcFill1, root.th.text)
                }
                Text {
                    x: 80; y: 37; width: parent.width - 80 - 56
                    textFormat: Text.PlainText
                    text: qsTr("You: %1").arg(item.modelData.text.replace(/\s+/g, " "))
                    elide: Text.ElideRight
                    font.family: root.th.font; font.pixelSize: root.th.base; font.italic: true
                    color: root.th.onFill(hcFill1, root.th.text)
                }
                Item {
                    id: face
                    anchors.fill: parent
                    HoverHandler { id: itemHover; cursorShape: Qt.PointingHandCursor }
                    function open() { root.openDraft(item.modelData.id, item.modelData.name) }
                    TapHandler { onTapped: face.open() }
                    FocusOutline { anchors.leftMargin: 16; anchors.rightMargin: 16; radius: root.th.radius; over: hcFill1 }
                    Accessible.role: Accessible.Button
                    Accessible.name: qsTr("Draft to %1").arg(item.modelData.name)
                    Accessible.onPressAction: face.open()
                }
            }
        }
        // Nothing pending (Teams web 2026-11-27, Drafts is always listed):
        // Teams' 192 px check picture centred in the pane from 101 down to
        // 100 above its bottom, and "You have no draft messages." (16/24
        // bold) 20 under it.
        Item {
            id: emptyArea
            visible: root.shown.length === 0
            y: 101; width: parent.width - 1; height: parent.height - 101 - 100
            Image {
                id: emptyPicture
                x: (parent.width - width) / 2; y: (parent.height - height) / 2
                width: 192; height: 192
                source: "../assets/illustrations/drafts-empty.png"
                sourceSize: Qt.size(192, 192)
            }
            Text {
                x: 21; y: emptyPicture.y + emptyPicture.height + 20; width: parent.width - 42
                horizontalAlignment: Text.AlignHCenter
                wrapMode: Text.Wrap
                text: qsTr("You have no draft messages.")
                font.family: root.th.font; font.pixelSize: 16; font.weight: Font.Bold
                lineHeight: 24; lineHeightMode: Text.FixedHeight
                color: root.th.text
            }
        }
    }

    Column {
        visible: root.shown.length > 0
        anchors.centerIn: hint
        spacing: 16
        FluentIcon { anchors.horizontalCenter: parent.horizontalCenter; name: "drafts-20"; size: 64; color: root.th.brand }
        Text {
            text: qsTr("Select a draft to edit and send.")
            font.family: root.th.font; font.pixelSize: 16; font.weight: Font.DemiBold
            color: root.th.text
        }
    }
    Item { id: hint; anchors { left: pane.right; right: parent.right; top: parent.top; bottom: parent.bottom } }
}
