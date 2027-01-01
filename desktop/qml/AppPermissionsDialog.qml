// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import com.ost.desktop
import QtQuick.Controls.Basic
import "key_press.mjs" as KeyPress

// Teams' App permissions (a tab's ··· ▸ App permissions), measured on
// winpc 2026-11-09 for OneNote in OST Test Team: 600 wide, padding 24,
// radius 8. The header: the app's 28 px icon and its name (16/22
// semibold) 44 in, Close at the right. For apps Teams pre-approves, "This
// app has permissions enabled by default for your convenience. Adjust
// these permissions at any time. Learn more" (12/16) 49 down. Then a row
// per device permission the app asks for, 111 down: a 20 px icon, the
// title (14/20) 35 in, the subtitle (12/16, light) under it, and a switch
// at the right. Changes stay on this device, as Teams keeps them, and the
// tab's web view honours them.
// By keyboard (TASK-0857): Close and each switch are a Tab stop, Enter or
// Space presses; a switch flipped keeps the focus. Esc closes.
Popup {
    id: root
    /// The window's theme, typed (one context lookup for the whole file).
    readonly property Theme th: theme
    // (Opened again it starts over: the scope would keep the stop left.)
    onAboutToShow: { inside.active = true; inside.item.focus = true }
    property string appId: ""
    readonly property var info: { const p = Backends.appHost.appPermissionsJson ? JSON.parse(Backends.appHost.appPermissionsJson) : null; return p && p.app === appId ? p : null }
    readonly property var asked: info && info.items ? info.items : []
    readonly property var icons: ({ media: "camera-20", geolocation: "location-20", notifications: "alert-20", midi: "music-note-2-20", openExternal: "open-20" })
    function show(id) { appId = id; Backends.appHost.appPermissionsLoad(id); open() }
    modal: true; focus: true
    width: 600; padding: 24
    anchors.centerIn: Overlay.overlay
    closePolicy: Popup.CloseOnEscape
    background: FluentSurface { depth: 64; radius: 8; color: root.th.surface }
    Overlay.modal: Rectangle { color: root.th.dialogScrim }
    // Fluent's keyboard outline (strokeFocus2, 2 px) on what has the focus.
    component FocusOutline: Rectangle {
        /// What it is drawn on (Theme.focusRing).
        property var over: parent
        anchors.fill: parent; radius: 4
        visible: parent.activeFocus
        color: "transparent"
        border.width: 2; border.color: root.th.focusRing(over)
    }
    // What it shows, made when it first opens (TASK-0492).
    contentItem: Loader {
        id: inside
        active: false
        sourceComponent: Component {
            Column {
                spacing: 0
                Item {
                    width: parent.width; height: 31.3
                    Rectangle { width: 28; height: 28; radius: 4; color: "transparent"
                        Image { anchors.fill: parent; source: { Backends.core.emoticonsVersion; return Backends.core.appPicture(root.info && root.info.icon ? root.info.icon : "") }
                            sourceSize: Qt.size(56, 56); fillMode: Image.PreserveAspectFit; asynchronous: true } }
                    Text { x: 44; y: 3; height: 22; verticalAlignment: Text.AlignVCenter; textFormat: Text.PlainText; text: root.info && root.info.name ? root.info.name : ""; font.family: root.th.font; font.pixelSize: 16; font.weight: Font.DemiBold; color: root.th.text; Accessible.role: Accessible.Heading; Accessible.name: text }
                    Rectangle {
                        id: hcFill1
                        anchors.right: parent.right; width: 32; height: 31.3; radius: 4
                        color: closeHover.hovered ? root.th.menuHover : "transparent"
                        FluentIcon { anchors.centerIn: parent; name: "dismiss-20"; size: 20; color: root.th.onFill(hcFill1, root.th.textSecondary) }
                        HoverHandler { id: closeHover; cursorShape: Qt.PointingHandCursor }
                        TapHandler { onTapped: root.close() }
                        Accessible.role: Accessible.Button; Accessible.name: qsTr("Close")
                        activeFocusOnTab: true
                        Keys.onReturnPressed: e => { if (KeyPress.acts(e)) root.close() }
                        Keys.onEnterPressed: e => { if (KeyPress.acts(e)) root.close() }
                        Keys.onSpacePressed: e => { if (KeyPress.acts(e)) root.close() }
                        FocusOutline {}
                        Accessible.onPressAction: root.close()
                    }
                }
                Item { width: 1; height: 18 }
                Text {
                    visible: !!root.info && !!root.info.preapproved
                    width: parent.width; wrapMode: Text.Wrap
                    textFormat: Text.RichText
                    text: "<style>a { color: " + root.th.brandForeground1 + "; text-decoration: none; }</style>" + qsTr("This app has permissions enabled by default for your convenience. Adjust these permissions at any time. <0>%1</0>").arg(qsTr("Learn more")).replace("<0>", "<a href=\"https://go.microsoft.com/fwlink/?linkid=2166702&clcid=0x409\">").replace("</0>", "</a>")
                    linkColor: root.th.brandForeground1
                    onLinkActivated: link => Backends.core.openExternal(link)
                    lineHeight: 16; lineHeightMode: Text.FixedHeight
                    font.family: root.th.font; font.pixelSize: 12; color: root.th.text
                    HoverHandler { cursorShape: parent.hoveredLink ? Qt.PointingHandCursor : Qt.ArrowCursor }
                }
                Item { width: 1; height: 30 }
                Text { visible: !!root.info && !!root.info.loading; text: qsTr("Loading…"); font.family: root.th.font; font.pixelSize: 14; color: root.th.textSecondary }
                Repeater {
                    // (By number: a switch flipped brings the whole list anew,
                    // and rows made anew would lose the keyboard.)
                    model: root.asked.length
                    Item {
                        id: row
                        required property int index
                        readonly property var modelData: root.asked[index] || ({ kind: "", title: "", subtitle: "", on: false })
                        function flip() { Backends.appHost.setAppPermission(root.appId, modelData.kind, !modelData.on) }
                        width: root.availableWidth; height: 40
                        FluentIcon { x: 0; y: 2; name: root.icons[row.modelData.kind] || "shield-keyhole-20"; size: 20; color: root.th.text }
                        Text { x: 35; y: 0; height: 20; verticalAlignment: Text.AlignVCenter; textFormat: Text.PlainText; text: row.modelData.title; font.family: root.th.font; font.pixelSize: 14; color: root.th.text }
                        Text { visible: !!row.modelData.subtitle; x: 35; y: 22.5; height: 16; verticalAlignment: Text.AlignVCenter; textFormat: Text.PlainText; text: row.modelData.subtitle; font.family: root.th.font; font.pixelSize: 12; font.weight: Font.Light; color: root.th.text }
                        // Fluent switch (40 x 20, brand when on).
                        Rectangle {
                            anchors.right: parent.right; anchors.rightMargin: 8; y: 1
                            width: 40; height: 20; radius: 10
                            color: row.modelData.on ? (swHover.hovered ? root.th.brandHover : root.th.checkedFill) : "transparent"
                            border.width: row.modelData.on ? 0 : 1; border.color: root.th.textSecondary
                            Rectangle { width: 14; height: 14; radius: 7; anchors.verticalCenter: parent.verticalCenter; x: row.modelData.on ? parent.width - width - 3 : 3; color: row.modelData.on ? root.th.hc("white", "#000000") : root.th.textSecondary }
                            HoverHandler { id: swHover; cursorShape: Qt.PointingHandCursor }
                            TapHandler { onTapped: row.flip() }
                            Accessible.role: Accessible.CheckBox; Accessible.name: row.modelData.title; Accessible.checked: !!row.modelData.on
                            activeFocusOnTab: true
                            Keys.onReturnPressed: e => { if (KeyPress.acts(e)) row.flip() }
                            Keys.onEnterPressed: e => { if (KeyPress.acts(e)) row.flip() }
                            Keys.onSpacePressed: e => { if (KeyPress.acts(e)) row.flip() }
                            FocusOutline { anchors.margins: -3; radius: 13 }
                            Accessible.onPressAction: row.flip()
                            Accessible.onToggleAction: row.flip()
                        }
                    }
                }
            }
        }
    }
}
