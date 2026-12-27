// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic

// Teams' channel card, opened by hovering a channel's title in its header
// (TASK-0613; measured in Teams on the web as OST Test 3, OST Test Team ▸
// General, 2026-12-09, and on testpc1's Teams desktop): 342 x 460 for a
// General channel, white, radius 4, Fluent shadow 16 (a 1 px transparent
// edge), 10 to the right of the title, centred on it and kept under the
// app's top bar.
// - The team's 48 px picture at 29, 30; the channel's name (14/700, line
//   20) at 97, 25; the team's name under it (12 px BrandForegroundLink, line
//   16, "Go to all channels for {team}"); the channel's type (12 px
//   NeutralForeground3: Standard, Private, Shared) under that;
// - Manage channel (Settings) and Manage notifications (Alert), 32 x 32
//   subtle buttons with 20 px NeutralForeground2 icons, at 21 and 61, 95;
//   the section ends at 140 with a 1 px NeutralStroke3 rule;
// - sections 292 wide from 25, each 16 under the rule above and 17 over its
//   own: "About" (12/700) and the description (14 px, line 20); "Latest
//   activity: {date}" (12/700, line 20); "In this channel" (12/700) and
//   "{n} team members can see this channel" (14 px brand link);
// - Copy link and Get email address (22 tall, 20 px icons, 14 px
//   NeutralForeground2 text at 39 in) at 383 and 413; 25 under the last.
// It opens about 640 ms after the pointer reaches the title and closes 500 ms
// after it leaves both, as the profile card does.
Popup {
    id: root
    parent: Overlay.overlay
    modal: false; focus: false
    padding: 0
    width: 342
    height: body.implicitHeight
    closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutside
    background: FluentSurface { depth: 16; radius: 4; color: root.th.surface }

    /// The channel (a teams_json channel: name, general, channel_type,
    /// description, last_active) and its team (name, id, people,
    /// description).
    property var channel: ({})
    property var team: ({})
    /// The window's theme (its creator passes it in).
    property Theme th
    signal openTeam()
    signal manageChannel()
    signal manageNotifications(Item anchor)
    signal copyLink()
    signal getEmail()
    signal showMembers()

    readonly property color stroke3: root.th.pick("#F0F0F0", "#3D3D3D", "#FFFFFF")
    readonly property color ink2: root.th.pick("#424242", "#D6D6D6", "#FFFFFF")
    readonly property color ink3: root.th.pick("#616161", "#ADADAD", "#FFFFFF")
    readonly property color link: root.th.pick("#4F52B2", "#7F85F5", "#FFFF00")
    readonly property string description: (channel.description || "") || (channel.general ? (team.description || "") : "")
    readonly property string typeText: channel.channel_type === 1 ? qsTr("Private") : channel.channel_type === 2 ? qsTr("Shared") : qsTr("Standard")
    readonly property int people: Number(team.people || 0)
    /// "Latest activity: …" (Teams: a few seconds ago, yesterday, else the
    /// date).
    readonly property string activity: {
        const t = channel.last_active ? new Date(channel.last_active) : null
        if (!t || isNaN(t.getTime())) return ""
        const now = new Date()
        if (now - t < 60 * 1000) return qsTr("Latest activity: a few seconds ago")
        const y = new Date(now); y.setDate(y.getDate() - 1)
        if (t.toDateString() === y.toDateString()) return qsTr("Latest activity: yesterday")
        return qsTr("Latest activity: %1").arg(root.th.date(t))
    }

    property Item pendingItem: null
    function hoverEnter(item) { closeTimer.stop(); if (opened) return; pendingItem = item; openTimer.restart() }
    function hoverLeave() { openTimer.stop(); if (opened && !cardHover.hovered) closeTimer.restart() }
    function showFor(item) {
        const p = item.mapToItem(Overlay.overlay, item.width, item.height / 2)
        x = Math.max(8, Math.min(Overlay.overlay.width - width - 8, p.x + 10))
        // (Kept under the app's 48 px top bar and inside the window.)
        y = Math.max(48, Math.min(Overlay.overlay.height - height - 8, p.y - height / 2))
        open()
    }
    Timer { id: openTimer; interval: 640; onTriggered: if (root.pendingItem) root.showFor(root.pendingItem) }
    Timer { id: closeTimer; interval: 500; onTriggered: if (!cardHover.hovered) root.close() }

    component Rule: Rectangle { height: 1; color: root.stroke3 }
    component Label12: Text {
        textFormat: Text.PlainText
        font.family: root.th.font; font.pixelSize: 12; font.weight: Font.Bold
        lineHeight: 16; lineHeightMode: Text.FixedHeight
        color: root.th.text
    }
    component IconButton: Item {
        id: ib
        property string icon
        property string tip
        signal clicked()
        width: 32; height: 32
        Rectangle { id: iconFill; anchors.fill: parent; radius: 4; color: ibHover.hovered ? root.th.hover : "transparent" }
        FluentIcon { anchors.centerIn: parent; name: ib.icon; size: 20; color: root.th.onFill(iconFill, root.ink2) }
        HoverHandler { id: ibHover; cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: ib.clicked() }
        ToolTip.visible: ibHover.hovered; ToolTip.delay: 500; ToolTip.text: ib.tip
        Accessible.role: Accessible.Button; Accessible.name: ib.tip
        Accessible.onPressAction: ib.clicked()
    }
    component ActionRow: Item {
        id: ar
        property string icon
        property string text
        signal clicked()
        width: 39 + arText.implicitWidth + 2; height: 22
        FluentIcon { x: 1; y: 1; name: ar.icon; size: 20; color: root.ink2 }
        Text { id: arText; x: 39; anchors.verticalCenter: parent.verticalCenter; textFormat: Text.PlainText; text: ar.text; font.family: root.th.font; font.pixelSize: 14; font.underline: arHover.hovered; color: root.ink2 }
        HoverHandler { id: arHover; cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: ar.clicked() }
        Accessible.role: Accessible.Button; Accessible.name: ar.text
        Accessible.onPressAction: ar.clicked()
    }

    contentItem: Item {
        HoverHandler { id: cardHover; onHoveredChanged: if (hovered) closeTimer.stop(); else closeTimer.restart() }
        Item {
            id: body
            width: 342
            implicitHeight: actions.y + actions.height + 25
            Avatar {
                x: 29; y: 30; size: 48; square: true; squareRadius: 4
                name: root.team.name || ""
                photoId: root.team.id ? "team:" + root.team.id : ""
            }
            Column {
                x: 97; y: 25; width: 220
                Text {
                    width: parent.width; elide: Text.ElideRight
                    textFormat: Text.PlainText; text: root.channel.name || ""
                    font.family: root.th.font; font.pixelSize: 14; font.weight: Font.Bold
                    lineHeight: 20; lineHeightMode: Text.FixedHeight; color: root.th.text
                    Accessible.role: Accessible.Heading; Accessible.name: text
                }
                Text {
                    width: Math.min(implicitWidth, parent.width); elide: Text.ElideRight
                    // (A button: 18 tall around its 16 px line.)
                    height: 18; verticalAlignment: Text.AlignVCenter
                    textFormat: Text.PlainText; text: root.team.name || ""
                    font.family: root.th.font; font.pixelSize: 12; font.underline: teamHover.hovered
                    lineHeight: 16; lineHeightMode: Text.FixedHeight; color: root.link
                    HoverHandler { id: teamHover; cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: { root.close(); root.openTeam() } }
                    Accessible.role: Accessible.Link
                    Accessible.name: qsTr("Go to all channels for %1").arg(root.team.name || "")
                    Accessible.onPressAction: { root.close(); root.openTeam() }
                }
                Text {
                    textFormat: Text.PlainText; text: root.typeText
                    font.family: root.th.font; font.pixelSize: 12
                    lineHeight: 16; lineHeightMode: Text.FixedHeight; color: root.ink3
                }
            }
            IconButton { x: 21; y: 95; icon: "settings-20"; tip: qsTr("Manage channel"); onClicked: { root.close(); root.manageChannel() } }
            // (The card closes and the flyout opens at the channel's title:
            // a flyout over a card that closes on leaving it went with it;
            // agy on #359.)
            IconButton { id: bell; x: 61; y: 95; icon: "alert-20"; tip: qsTr("Manage notifications"); onClicked: { root.close(); root.manageNotifications(bell) } }
            Rule { x: 1; y: 139; width: 340 }
            Column {
                id: sections
                x: 25; y: 140; width: 292
                // About.
                Item {
                    visible: root.description !== ""
                    width: parent.width; height: visible ? 16 + 16 + 8 + aboutText.height + 17 : 0
                    Label12 { y: 16; text: qsTr("About") }
                    Text {
                        id: aboutText
                        y: 40; width: parent.width
                        textFormat: Text.PlainText; text: root.description
                        wrapMode: Text.Wrap; maximumLineCount: 3; elide: Text.ElideRight
                        font.family: root.th.font; font.pixelSize: 14
                        lineHeight: 20; lineHeightMode: Text.FixedHeight; color: root.th.text
                    }
                    Rule { anchors.bottom: parent.bottom; width: parent.width }
                }
                // Latest activity.
                Item {
                    visible: root.activity !== ""
                    width: parent.width; height: visible ? 16 + 20 + 17 : 0
                    Text {
                        y: 16; textFormat: Text.PlainText; text: root.activity
                        font.family: root.th.font; font.pixelSize: 12; font.weight: Font.Bold
                        lineHeight: 20; lineHeightMode: Text.FixedHeight; color: root.th.text
                    }
                    Rule { anchors.bottom: parent.bottom; width: parent.width }
                }
                // In this channel.
                Item {
                    // (A standard channel's: a private or shared channel's
                    // people aren't the team's; agy on #359.)
                    visible: root.people > 0 && !(root.channel.channel_type > 0)
                    width: parent.width; height: visible ? 16 + 16 + 8 + 20 + 17 : 0
                    Label12 { y: 16; text: qsTr("In this channel") }
                    Text {
                        y: 40
                        textFormat: Text.PlainText
                        text: root.people === 1 ? qsTr("%1 team member can see this channel").arg(root.people) : qsTr("%1 team members can see this channel").arg(root.people)
                        font.family: root.th.font; font.pixelSize: 14; font.underline: membersHover.hovered
                        lineHeight: 20; lineHeightMode: Text.FixedHeight; color: root.link
                        HoverHandler { id: membersHover; cursorShape: Qt.PointingHandCursor }
                        TapHandler { onTapped: { root.close(); root.showMembers() } }
                        Accessible.role: Accessible.Button; Accessible.name: text
                        Accessible.onPressAction: { root.close(); root.showMembers() }
                    }
                    Rule { anchors.bottom: parent.bottom; width: parent.width }
                }
            }
            Column {
                id: actions
                x: 25; y: sections.y + sections.height + 16
                spacing: 8
                ActionRow { icon: "link-20"; text: qsTr("Copy link"); onClicked: { root.close(); root.copyLink() } }
                ActionRow { icon: "mail-20"; text: qsTr("Get email address"); onClicked: { root.close(); root.getEmail() } }
            }
        }
    }
}
