// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import com.ost.desktop
import QtQuick.Effects

// Teams' in-call alerts (calling-alerts; seen on winpc 2026-11-11 in a
// breakout rooms meeting): a 320 wide white card at the top of the stage
// with radius 8, the alert's text (14/20, wrapping) and Dismiss at the
// right; some lead with a 20 px glyph ("Breakout rooms have been
// created." with the rooms glyph). "We'll move you to your assigned room
// in 10 seconds." wraps to two lines.
Item {
    id: root
    property string icon: ""
    property string text
    /// A title above the text (Teams' alerts with one, such as
    /// PowerPoint Live's "Another user took control").
    property string title: ""
    /// An action button under the text ("Take back").
    property string actionText: ""
    /// A glyph before the action's text, and the action as Fluent's
    /// primary button (brand fill, white text; the floating UFD's).
    property string actionIcon: ""
    property bool actionPrimary: false
    /// The app's theme, read once for the action button's colours.
    readonly property Theme th: theme
    /// The text is Teams' HTML (rich text: styled spans, <a href>).
    property bool richText: false
    signal dismissed()
    signal action()
    /// Teams' recording alerts' layout (ufd_RecordingAndTranscript…,
    /// measured on winpc 2026-11-19): 318.7 wide, the glyph 12 in and
    /// centred, the text 40 in and 11 down (252.7 wide), the 20 px dismiss
    /// glyph 30.1 from the end and 13 down.
    property bool recordingLayout: false
    /// The floating UFD's layout, the whole of its own window (Teams
    /// 26334's "Don't need the floating window?", testpc1 2026-12-26 09:02
    /// UTC, 100 %): 280 wide on #FAFAFA with radius 8 (Windows' own window
    /// corners) and no shadow of its own; the 20 px glyph at 12,6, the
    /// title (12/16, regular: the 26334 bundle's fullUfdTitleText sets no
    /// weight) at 40,6, the 20 px dismiss glyph 12 from the end at y 6;
    /// the text (12/16,
    /// #616161) at 12,32 and 256 wide; the action 256 wide, 32 high, 12
    /// under the text; 12 below it.
    property bool floatingLayout: false
    /// Fluent's focus-visible: the action and Dismiss take the focus only
    /// from the keyboard (Tab) or from focusAction(), so their ring shows
    /// whenever they have it, except after focusAction() (the alert
    /// opening with its action focused, as Teams' floating UFD: no ring)
    /// until Tab or Shift+Tab moves on or the focus goes elsewhere. (Not
    /// on activeFocus: switching windows and back keeps it quiet.)
    property bool quietFocus: false
    width: floatingLayout ? 280 : recordingLayout ? 318.7 : 320
    height: floatingLayout ? body.y + body.height + (actionText ? 12 + 32 : 0) + 12
        : Math.max(41.33, body.y + body.height + (actionText ? 8 + 32 : 0) + (recordingLayout ? 11 : 10.67))
    RectangularShadow { visible: !root.floatingLayout; anchors.fill: surface; radius: 8; offset.y: 0.6; blur: 1.8; color: root.th.shadowAmbient }
    RectangularShadow { visible: !root.floatingLayout; anchors.fill: surface; radius: 8; offset.y: 3.2; blur: 7.2; color: root.th.shadowKey }
    Rectangle {
        id: surface
        objectName: "alertSurface"
        anchors.fill: parent
        radius: 8
        // (Dark and High contrast weren't read for the floating UFD: as before.)
        color: root.floatingLayout ? root.th.pick("#FAFAFA", root.th.surface, root.th.surface) : root.th.surface
    }
    FluentIcon {
        objectName: "alertIcon"
        visible: root.icon.length > 0
        x: root.recordingLayout || root.floatingLayout ? 12 : 14.67
        y: root.floatingLayout ? 6 : root.recordingLayout ? (root.height - 20) / 2 : 10.67
        size: 20
        name: root.icon
        color: root.th.textStrong
    }
    Text {
        id: heading
        objectName: "alertTitle"
        visible: root.title.length > 0
        x: root.floatingLayout ? 40 : body.x; y: root.floatingLayout ? 6 : 10.67
        width: root.floatingLayout ? root.width - 40 - 32 : body.width
        wrapMode: Text.Wrap
        lineHeight: root.floatingLayout ? 16 : 20; lineHeightMode: Text.FixedHeight
        textFormat: Text.PlainText
        text: root.title
        font.family: root.th.font; font.pixelSize: root.floatingLayout ? 12 : 14; font.weight: root.floatingLayout ? Font.Normal : Font.DemiBold
        color: root.th.text
    }
    Text {
        id: body
        objectName: "alertText"
        x: root.floatingLayout ? 12 : root.recordingLayout ? 40 : root.icon.length > 0 ? 44 : 12.67
        y: root.floatingLayout ? 32 : root.title.length > 0 ? heading.y + heading.height : root.recordingLayout ? 11 : 10.67
        width: root.floatingLayout ? root.width - 24 : root.recordingLayout ? 252.7 : root.width - x - 44
        // Its lines' height exactly (a fixed line height still adds a pixel
        // of the font's below the last line; Teams' text is 3 x 16).
        height: root.floatingLayout ? lineCount * 16 : implicitHeight
        wrapMode: Text.Wrap
        lineHeight: root.floatingLayout ? 16 : 20; lineHeightMode: Text.FixedHeight
        // Alerts whose text Teams gives as HTML (a span at 600, a link).
        text: root.richText ? "<style>a { color: " + root.th.brandLink + "; text-decoration: none; }</style>" + root.text : root.text
        textFormat: root.richText ? Text.RichText : Text.PlainText
        onLinkActivated: link => Backends.core.openExternal(link)
        HoverHandler { enabled: root.richText; cursorShape: body.hoveredLink ? Qt.PointingHandCursor : Qt.ArrowCursor }
        font.family: root.th.font; font.pixelSize: root.floatingLayout ? 12 : 14
        color: root.icon.length > 0 ? root.th.textSecondary : root.th.text
    }
    Rectangle {
        id: actionButton
        objectName: "alertAction"
        visible: root.actionText.length > 0
        x: body.x; y: body.y + body.height + (root.floatingLayout ? 12 : 8)
        width: root.floatingLayout ? root.width - 24 : actionRow.implicitWidth + 24; height: 32; radius: 4
        color: root.actionPrimary ? (actionHover.pressed ? root.th.brandPressed : actionHover.hovered ? root.th.brandHover : root.th.brandFill)
             : actionHover.pressed ? root.th.pick("#E0E0E0", "#1F1F1F", "#000000") : actionHover.hovered ? root.th.pick("#F5F5F5", "#3D3D3D", "#000000") : root.th.surface
        border.width: root.actionPrimary ? 0 : 1; border.color: root.th.pick("#D1D1D1", "#666666", "#FFFFFF")
        // Keyboard: Tab reaches it, Enter or Space acts, Escape dismisses.
        activeFocusOnTab: visible
        Keys.onReturnPressed: root.action()
        Keys.onEnterPressed: root.action()
        Keys.onSpacePressed: root.action()
        Keys.onEscapePressed: root.dismissed()
        Keys.onPressed: e => { if (e.key === Qt.Key_Tab || e.key === Qt.Key_Backtab) root.quietFocus = false }
        onFocusChanged: if (!focus) root.quietFocus = false
        Accessible.onPressAction: root.action()
        Rectangle {
            objectName: "alertActionRing"
            visible: actionButton.activeFocus && !root.quietFocus
            anchors.fill: parent; anchors.margins: -3; radius: 6
            color: "transparent"; border.width: 2; border.color: root.th.text
        }
        Row {
            id: actionRow
            anchors.centerIn: parent
            spacing: 6
            FluentIcon {
                objectName: "alertActionIcon"
                visible: root.actionIcon.length > 0
                anchors.verticalCenter: parent.verticalCenter
                name: root.actionIcon; size: 20
                color: root.actionPrimary ? root.th.pick("#FFFFFF", "#FFFFFF", "#000000") : root.th.text
            }
            Text {
                id: actionLabel
                objectName: "alertActionLabel"
                anchors.verticalCenter: parent.verticalCenter
                textFormat: Text.PlainText
                text: root.actionText
                font.family: root.th.font; font.pixelSize: 14; font.weight: Font.DemiBold
                color: root.actionPrimary ? root.th.pick("#FFFFFF", "#FFFFFF", "#000000") : root.th.text
            }
        }
        HoverHandler { id: actionHover; cursorShape: Qt.PointingHandCursor; property bool pressed: actionTap.pressed }
        TapHandler { id: actionTap; onTapped: root.action() }
        Accessible.role: Accessible.Button
        Accessible.name: root.actionText
    }
    Rectangle {
        id: hcFill1
        objectName: "alertDismiss"
        x: root.floatingLayout ? root.width - 36 : root.recordingLayout ? root.width - 34.1 : root.width - 36
        y: root.floatingLayout ? 2 : root.recordingLayout ? 9 : 6.67
        width: 28; height: 28; radius: 4
        color: dismissHover.hovered ? root.th.menuHover : "transparent"
        FluentIcon { anchors.centerIn: parent; name: "dismiss-20"; size: 20; color: root.th.onFill(hcFill1, root.th.textSecondary) }
        HoverHandler { id: dismissHover; cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: root.dismissed() }
        activeFocusOnTab: true
        Keys.onReturnPressed: root.dismissed()
        Keys.onEnterPressed: root.dismissed()
        Keys.onSpacePressed: root.dismissed()
        Keys.onEscapePressed: root.dismissed()
        Keys.onPressed: e => { if (e.key === Qt.Key_Tab || e.key === Qt.Key_Backtab) root.quietFocus = false }
        onFocusChanged: if (!focus) root.quietFocus = false
        Accessible.onPressAction: root.dismissed()
        Rectangle {
            objectName: "alertDismissRing"
            visible: hcFill1.activeFocus && !root.quietFocus
            anchors.fill: parent; anchors.margins: -2; radius: 6
            color: "transparent"; border.width: 2; border.color: root.th.text
        }
        Accessible.role: Accessible.Button
        Accessible.name: qsTr("Dismiss")
    }
    Accessible.role: Accessible.AlertMessage
    Accessible.name: root.title ? root.title + " " + root.text : root.text
    /// Keyboard focus on the action (else Dismiss), as Teams focuses its
    /// alert's primary button.
    function focusAction() {
        if (actionButton.visible) actionButton.forceActiveFocus(); else hcFill1.forceActiveFocus()
        root.quietFocus = true
    }
}
