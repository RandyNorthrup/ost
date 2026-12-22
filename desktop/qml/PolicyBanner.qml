// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtQuick.Controls
import com.ost.desktop

// Teams' managed-background banner in the effects pane's Backgrounds ("Some
// settings are managed by your organization.", TASK-0939): a Fluent
// multiline MessageBar, measured in Teams 26334.1703.5459.7547 on testpc2
// (2026-12-21, Light). It's 323 wide with a 1 px NeutralStroke1 border,
// radius 4, NeutralBackground3, and 10 px padding at the top and 12 px at
// the left. The info icon (20, NeutralForeground3) sits 13 in. The text
// (14/20) is 41 in, 6 px inside its body. Dismiss is a transparent 24 x 24
// button 286 in with a 20 px glyph (NeutralForeground2). Icon, text and
// button share a vertical centre, and the bar ends 8 px under the text plus
// its border. Teams keeps the dismissal as component state only
// (useState): it comes back each time the pane opens (`open` turning true).
Rectangle {
    id: bar
    property Theme th
    property string text
    /// The pane is open; it turning true brings a dismissed banner back.
    property bool open: true
    property bool dismissed: false
    onOpenChanged: if (open) dismissed = false
    /// It has something to say and isn't dismissed. A holder binds its own
    /// visibility to this, never to `visible`: that is false while the
    /// holder is hidden, which would keep both hidden for good (TASK-0939's
    /// s61 caught exactly that).
    readonly property bool shown: text.length > 0 && !dismissed
    visible: shown
    width: 323
    height: visible ? body.height + 32 : 0
    radius: 4
    // NeutralBackground3 as Teams 26334 draws this bar: #F5F5F5, #1F1F1F in
    // Dark (measured in s61), black in High contrast.
    color: th.pick("#F5F5F5", "#1F1F1F", "#000000")
    border.color: th.stroke; border.width: 1

    FluentIcon {
        x: 13; anchors.verticalCenter: body.verticalCenter
        name: "info-20"; size: 20; color: bar.th.textSecondary
    }
    Text {
        id: body
        x: 41; y: 17; width: 222.6
        wrapMode: Text.Wrap
        textFormat: Text.PlainText
        text: bar.text
        font.family: bar.th.font; font.pixelSize: 14
        lineHeight: 20; lineHeightMode: Text.FixedHeight
        color: bar.th.text
    }
    Rectangle {
        id: dismiss
        objectName: "policyBannerDismiss"
        x: 286; anchors.verticalCenter: body.verticalCenter
        width: 24; height: 24; radius: 4
        color: "transparent"
        border.width: activeFocus ? 2 : 0; border.color: bar.th.text
        FluentIcon { anchors.centerIn: parent; name: "dismiss-20"; size: 20; color: dismissHover.hovered ? bar.th.brand : bar.th.textStrong }
        HoverHandler { id: dismissHover; cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: bar.dismissed = true }
        activeFocusOnTab: true
        Keys.onPressed: e => { if (e.key === Qt.Key_Space || e.key === Qt.Key_Return || e.key === Qt.Key_Enter) { bar.dismissed = true; e.accepted = true } }
        Accessible.role: Accessible.Button
        Accessible.name: qsTr("Dismiss")
        Accessible.onPressAction: bar.dismissed = true
    }
    Accessible.role: Accessible.StaticText
    Accessible.name: bar.text
}
