// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import "key_press.mjs" as KeyPress

// Teams' quoted-reply card (measured in the client), in a reply's bubble
// and, with a dismiss button, in the compose box:
// - NeutralBackground2, a 1 px NeutralStroke3 border, radius 4, shadow 2;
// - a 2 px grey bar 4 in;
// - from 18 in: the sender and the quoted message's date and time (12 px,
//   NeutralForeground3, 8 apart), then its text (14 px);
// - 8 px after the widest line.
// Clicking the card in a bubble goes to the quoted message.
// By keyboard (TASK-0857) the card in a bubble is a Tab stop, and so is the
// compose box's dismiss button: Enter or Space presses. Elsewhere the card
// does nothing and is no stop.
FluentSurface {
    id: root
    /// The window's theme (Main.qml's), read once.
    readonly property Theme th: theme
    property var quote
    property bool dismissable: false
    // The report dialog's card shows the name only.
    property bool showTime: true
    property real maxWidth: 640
    /// In a message's bubble: Teams desktop 26334's quoted-reply card
    /// (TASK-0710): NeutralBackground1 with no border or shadow, a 16 px
    /// quote glyph 16 in, the sender 20 after it and the time 8 after that
    /// (the time alone for today), the quoted text 16 in; in High contrast a
    /// #1AEBFF bar.
    property bool inMessage: false
    /// The quoted sender's name as the chat knows it (from the quote's MRI;
    /// Teams shows that, not the name the quote carries).
    property string resolvedName: ""
    readonly property string senderName: resolvedName !== "" ? resolvedName
        : quote && quote.sender_name !== "Display Name" ? quote.sender_name : ""
    signal dismissed()
    signal activated()
    // Fluent's keyboard outline (strokeFocus2, 2 px) on what has the focus.
    component FocusOutline: Rectangle {
        anchors.fill: parent; radius: 4
        visible: parent.activeFocus
        color: "transparent"
        /// What it is drawn on (Theme.focusRing).
        property var over: parent
        border.width: 2; border.color: root.th.focusRing(over)
    }
    depth: inMessage ? 0 : 2; radius: 4
    color: inMessage ? root.th.pick("#FFFFFF", "#242424", "#000000") : root.th.quoteFill
    borderColor: inMessage ? "transparent" : root.th.quoteBorder
    readonly property string stamp: {
        const ms = parseInt(quote ? quote.message_id : "")
        return isNaN(ms) ? "" : inMessage ? root.th.messageStamp(ms) : root.th.dateTime(new Date(ms))
    }
    readonly property real textX: inMessage ? 16 : 18
    readonly property real headerW: nameText.x - textX + nameText.implicitWidth + (showTime ? 8 + timeText.implicitWidth : 0) + (dismissable ? 8 + 20 : 0)
    width: Math.min(maxWidth, textX + Math.max(headerW, previewMetrics.advanceWidth) + 8)
    // (In a bubble 53 tall, the name 8 down and the quoted text 25: TASK-0701.)
    height: dismissable ? 56 : inMessage ? 53 : 52
    Rectangle { x: 4; y: 4; width: 2; height: parent.height - 8; radius: 1; color: root.inMessage ? root.th.pick("#C7C7C7", "#757575", "#1AEBFF") : root.th.quoteBar }
    FluentIcon {
        visible: root.inMessage
        x: 16; y: nameText.y; size: 16; name: "fmt-quote"; color: root.th.textSecondary
    }
    Text {
        id: nameText
        x: root.inMessage ? 36 : 18; y: root.dismissable ? 9 : root.inMessage ? 8 : 7
        textFormat: Text.PlainText
        text: root.senderName
        font.family: root.th.font; font.pixelSize: root.th.small; color: root.th.textSecondary
    }
    Text {
        id: timeText
        x: nameText.x + nameText.implicitWidth + 8; y: nameText.y
        textFormat: Text.PlainText
        text: root.showTime ? root.stamp : ""
        font.family: root.th.font; font.pixelSize: root.th.small; color: root.th.textSecondary
    }
    FontMetrics { id: previewFont; font.family: root.th.font; font.pixelSize: root.th.base }
    TextMetrics { id: previewMetrics; font: previewFont.font; text: root.quote ? root.quote.preview : "" }
    Text {
        x: root.textX; y: root.dismissable ? 28 : root.inMessage ? 25 : 24
        width: root.width - root.textX - 8
        textFormat: Text.PlainText
        text: root.quote ? root.quote.preview : ""
        elide: Text.ElideRight; maximumLineCount: 1
        font.family: root.th.font; font.pixelSize: root.th.base; color: root.th.text
    }
    Rectangle {
        id: hcFill1
        visible: root.dismissable
        x: root.width - 8 - 20; y: 7; width: 20; height: 20; radius: 4
        color: dismissHover.hovered ? root.th.menuHover : "transparent"
        FluentIcon { anchors.centerIn: parent; name: "dismiss-12"; size: 12; color: root.th.onFill(hcFill1, root.th.textStrong) }
        HoverHandler { id: dismissHover; cursorShape: Qt.PointingHandCursor }
        TapHandler { gesturePolicy: TapHandler.ReleaseWithinBounds; onTapped: root.dismissed() }
        activeFocusOnTab: true
        Keys.onReturnPressed: e => { if (KeyPress.acts(e)) root.dismissed() }
        Keys.onEnterPressed: e => { if (KeyPress.acts(e)) root.dismissed() }
        Keys.onSpacePressed: e => { if (KeyPress.acts(e)) root.dismissed() }
        FocusOutline {}
        Accessible.onPressAction: root.dismissed()
        Accessible.role: Accessible.Button
        Accessible.name: qsTr("Remove Reference")
    }
    HoverHandler { enabled: !root.dismissable; cursorShape: Qt.PointingHandCursor }
    TapHandler { enabled: !root.dismissable; onTapped: root.activated() }
    activeFocusOnTab: root.inMessage  // focus-stop: fixed per use (true in a message, false in the compose box and a dialog)
    Keys.onReturnPressed: e => { if (KeyPress.acts(e, root.inMessage)) root.activated() }
    Keys.onEnterPressed: e => { if (KeyPress.acts(e, root.inMessage)) root.activated() }
    Keys.onSpacePressed: e => { if (KeyPress.acts(e, root.inMessage)) root.activated() }
    FocusOutline {}
    Accessible.onPressAction: if (root.inMessage) root.activated()
    Accessible.role: inMessage ? Accessible.Button : Accessible.Grouping
    Accessible.name: qsTr("Begin quote, %1, %2, %3, End quote").arg(senderName).arg(stamp).arg(quote ? quote.preview : "")
}
