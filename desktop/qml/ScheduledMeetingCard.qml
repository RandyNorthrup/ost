// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic
import "key_press.mjs" as KeyPress

// A channel meeting's calendar card in its post (Teams' pre-state schedule
// meeting banner, `pre-state-schedule-meeting-banner-renderer`; TASK-0265,
// measured on winpc 2026-11-24 in OST Test Team > OST test channel and
// read from Teams' 395276 / 546745):
// - The banner: padding 16 20, at least 70 tall, radius 4, filled
//   NeutralBackground1Selected with a 1 px NeutralBackground1Pressed line,
//   and a 2 px brand bar 5 in on its left (90 % of its height). In a post
//   it sits 2 left of the text and 4 wider, 12 above it.
// - The meeting: a 32 px white box (radius 4) with the brand calendar
//   (filled, 20), then 10 after it the title (14/20 semibold, two lines at
//   most; "Canceled: {title}" struck through once cancelled; the repeat
//   glyph after a series' title) over the start (12/16: "Thursday,
//   November 19, 2026 6:00 AM").
// - Not cancelled: clicking it opens the meeting's details (hover
//   NeutralBackground2 with a NeutralStroke1Selected line), with More
//   options (32 x 31.3; brand while its menu is open: View / Edit meeting
//   details with the bullet-list glyph, centred 5 under it) and, 8 after
//   it, Join (at least 96 x 31.3, white, a #D1D1D1 line, 14/600) 20.7 from
//   the right. Teams opens the meeting's own page (the organizer's
//   editable form); OST opens it in Calendar.
// - Narrow (a 420 banner in Followed threads' 512 view, measured on winpc
//   2026-11-24, TASK-0272): the banner is a flex row with a 10 px gap, so
//   the text column ends 10 before More options (190.7 wide there); the
//   title wraps to two lines and the start wraps too (no clamp), and the
//   banner grows (105.3 tall) with the icon and buttons centred.
// - By keyboard (TASK-0857): the banner, More options and Join are a Tab stop
//   each, pressed by Enter or Space; once cancelled, none is.
Rectangle {
    id: root
    /// The window's theme, typed (one context lookup for the whole file).
    readonly property Theme th: theme
    /// The message's `scheduled_meeting`.
    property var meeting: null
    /// You organize it (More options says Edit meeting details).
    property bool organizer: false
    signal join()
    signal openDetails()
    // (The buttons go once cancelled, but keep the focus hidden: on to the
    // banner, which stays a stop while the keyboard is on it.)
    onCancelledChanged: if (cancelled && (moreButton.activeFocus || joinButton.activeFocus)) root.forceActiveFocus(Qt.OtherFocusReason)
    // Fluent's keyboard outline (strokeFocus2, 2 px) on what has the focus.
    component FocusOutline: Rectangle {
        anchors.fill: parent; radius: 4
        visible: parent.activeFocus
        color: "transparent"
        /// What it is drawn on (Theme.focusRing).
        property var over: parent
        border.width: 2; border.color: root.th.focusRing(over)
    }
    readonly property bool cancelled: !!meeting && meeting.cancelled === true
    readonly property string title: !meeting ? "" : meeting.title || qsTr("No title")
    readonly property string when: {
        if (!meeting || !meeting.start) return ""
        const d = new Date(meeting.start)
        return isNaN(d) ? "" : root.th.longDate(d) + " " + root.th.time(d)
    }
    readonly property bool hot: !cancelled && (hover.hovered || pressed.pressed)
    implicitHeight: Math.max(70, info.height + 32 + 1.34)
    radius: 4
    color: pressed.pressed && !cancelled ? root.th.pick("#BDBDBD", "#2E2E2E", "#000000")
        : hot ? root.th.pick("#FAFAFA", "#333333", "#000000")
        : root.th.pick("#EBEBEB", "#3D3D3D", "#000000")
    border.width: 0.67
    border.color: hot ? root.th.pick("#BDBDBD", "#5C5C5C", "#1AEBFF") : root.th.pick("#E0E0E0", "#141414", "#FFFFFF")
    // The brand bar.
    Rectangle {
        x: 5.67; width: 2; radius: 1
        height: (parent.height - 1.34) * 0.9
        anchors.verticalCenter: parent.verticalCenter
        color: root.th.brand
    }
    HoverHandler { id: hover; enabled: !root.cancelled; cursorShape: Qt.PointingHandCursor }
    TapHandler { id: pressed; enabled: !root.cancelled; onTapped: root.openDetails() }
    Rectangle {
        id: iconBox
        x: 20.7; anchors.verticalCenter: parent.verticalCenter
        width: 32; height: 32; radius: 4
        color: root.th.pick("#FFFFFF", "#FFFFFF", "#000000")
        border.width: root.th.highContrast ? 1 : 0
        border.color: root.th.brand
        FluentIcon { anchors.centerIn: parent; name: "calendar-filled"; size: 20; color: root.th.pick("#5B5FC7", "#5B5FC7", "#1AEBFF") }
    }
    Column {
        id: info
        x: iconBox.x + 32 + 10
        width: (buttons.visible ? buttons.x - 10 : root.width - 20.7) - x
        anchors.verticalCenter: parent.verticalCenter
        Row {
            width: parent.width
            spacing: 5
            Text {
                id: titleText
                width: Math.min(implicitWidth, parent.width - (repeatIcon.visible ? 25 : 0))
                textFormat: Text.PlainText
                text: root.cancelled ? qsTr("Canceled: %1").arg(root.title) : root.title
                wrapMode: Text.Wrap; maximumLineCount: 2; elide: Text.ElideRight
                font.family: root.th.font; font.pixelSize: 14; font.weight: Font.DemiBold
                font.strikeout: root.cancelled
                lineHeight: 20; lineHeightMode: Text.FixedHeight
                color: root.th.text
            }
            FluentIcon {
                id: repeatIcon
                visible: !!root.meeting && root.meeting.recurring === true
                y: 0; size: 20; name: "arrow-repeat-all-16"; color: root.th.text
            }
        }
        Text {
            visible: root.when !== ""
            width: parent.width; wrapMode: Text.Wrap
            textFormat: Text.PlainText
            text: root.when
            font.family: root.th.font; font.pixelSize: 12
            lineHeight: 16; lineHeightMode: Text.FixedHeight
            color: root.th.text
        }
    }
    // Join and More options (not once cancelled).
    Row {
        id: buttons
        visible: !root.cancelled
        anchors.right: parent.right; anchors.rightMargin: 20.7
        anchors.verticalCenter: parent.verticalCenter
        spacing: 8
        Rectangle {
            id: moreButton
            width: 32; height: 31.3; radius: 4
            color: moreHover.hovered ? root.th.hover : "transparent"
            FluentIcon { anchors.centerIn: parent; name: "more-horizontal-20"; size: 20; color: root.th.onFill(moreButton, moreMenu.opened ? root.th.brand : root.th.textStrong) }
            HoverHandler { id: moreHover; cursorShape: Qt.PointingHandCursor }
            TapHandler { gesturePolicy: TapHandler.ReleaseWithinBounds; onTapped: moreMenu.open() }
            function openByKeys() { moreMenu.open(); moreMenu.focusRing = true }
            activeFocusOnTab: true
            Keys.onReturnPressed: e => { if (KeyPress.acts(e)) moreButton.openByKeys() }
            Keys.onEnterPressed: e => { if (KeyPress.acts(e)) moreButton.openByKeys() }
            Keys.onSpacePressed: e => { if (KeyPress.acts(e)) moreButton.openByKeys() }
            FocusOutline {}
            Accessible.onPressAction: moreButton.openByKeys()
            ToolTip.visible: moreHover.hovered; ToolTip.delay: 500; ToolTip.text: qsTr("More options")
            Accessible.role: Accessible.Button; Accessible.name: qsTr("More options")
            MenuPopup {
                id: moreMenu
                y: parent.height + 5
                x: (parent.width - width) / 2
                items: [{ key: "details", label: root.organizer ? qsTr("Edit meeting details") : qsTr("View meeting details"), icon: "text-bullet-list-20" }]
                onPicked: i => root.openDetails()
            }
        }
        Rectangle {
            id: joinButton
            width: Math.max(96, joinText.implicitWidth + 24); height: 31.3; radius: 4
            color: joinHover.hovered ? root.th.hover : root.th.surface
            border.width: 0.67; border.color: joinHover.hovered ? root.th.pick("#C7C7C7", "#757575", "#1AEBFF") : root.th.pick("#D1D1D1", "#666666", "#FFFFFF")
            Text { id: joinText; anchors.centerIn: parent; text: qsTr("Join"); font.family: root.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: root.th.onFill(joinButton, root.th.textStrong) }
            HoverHandler { id: joinHover; cursorShape: Qt.PointingHandCursor }
            TapHandler { gesturePolicy: TapHandler.ReleaseWithinBounds; onTapped: root.join() }
            activeFocusOnTab: true
            Keys.onReturnPressed: e => { if (KeyPress.acts(e)) root.join() }
            Keys.onEnterPressed: e => { if (KeyPress.acts(e)) root.join() }
            Keys.onSpacePressed: e => { if (KeyPress.acts(e)) root.join() }
            FocusOutline {}
            Accessible.onPressAction: root.join()
            ToolTip.visible: joinHover.hovered; ToolTip.delay: 500; ToolTip.text: qsTr("Join meeting")
            Accessible.role: Accessible.Button; Accessible.name: qsTr("Join meeting")
        }
    }
    activeFocusOnTab: !root.cancelled || activeFocus
    Keys.onReturnPressed: e => { if (KeyPress.acts(e, !root.cancelled)) root.openDetails() }
    Keys.onEnterPressed: e => { if (KeyPress.acts(e, !root.cancelled)) root.openDetails() }
    Keys.onSpacePressed: e => { if (KeyPress.acts(e, !root.cancelled)) root.openDetails() }
    FocusOutline {}
    Accessible.onPressAction: if (!root.cancelled) root.openDetails()
    Accessible.role: root.cancelled ? Accessible.Grouping : Accessible.Button
    Accessible.name: (root.cancelled ? qsTr("Cancelled.") + " " : "") + root.title + ". " + root.when
}
