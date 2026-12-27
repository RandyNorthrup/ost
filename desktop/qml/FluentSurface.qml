// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Effects
import "popup_press.mjs" as PopupPress
import "popup_start.mjs" as PopupStart

// A Fluent surface with its two-layer shadow, as the Teams client's CSS
// draws it: `depth` 16 for menus (0 0 2px + 0 8px 16px), 64 for dialogs
// (0 0 8px + 0 32px 64px), 2 for cards (0 0 2px + 0 1px 2px); 0 for none.
Item {
    id: root
    /// The window's theme, typed (one context lookup for the whole file). Not
    /// `th`: views built on this one (or making one) keep their own `th`.
    readonly property Theme fluentTheme: theme
    property int depth: 16
    property real radius: 4
    property color color: root.fluentTheme.menu
    // Fluent's TransparentStroke: white in High contrast.
    property color borderColor: root.fluentTheme.transparentStroke
    /// As a popup's background: the keyboard starts where it does the first
    /// time, whenever the popup opens again (popup_start.mjs).
    property var popupStart: null
    /// And no press in it reaches what lies beneath (popup_press.mjs). Made as
    /// the popup first shows: a card in a list pays nothing for it. (Not for a
    /// popup that is made open: that one never comes to show.)
    property Item popupShield: null
    onVisibleChanged: {
        PopupStart.follow(root, root)
        if (!popupShield && PopupPress.shows(root)) popupShield = PopupPress.shield(root, Qt.resolvedUrl("PopupShield.qml"))
    }
    readonly property real ambientBlur: depth === 64 ? 8 : 2
    RectangularShadow {
        visible: root.depth > 0
        anchors.fill: parent
        radius: root.radius
        blur: root.ambientBlur
        color: root.fluentTheme.shadowAmbient
    }
    RectangularShadow {
        visible: root.depth > 0
        anchors.fill: parent
        offset.y: root.depth / 2
        radius: root.radius
        blur: root.depth
        color: root.fluentTheme.shadowKey
    }
    Rectangle {
        anchors.fill: parent
        radius: root.radius
        color: root.color
        border.color: root.borderColor
        border.width: root.borderColor.a > 0 ? 1 : 0
    }
}
