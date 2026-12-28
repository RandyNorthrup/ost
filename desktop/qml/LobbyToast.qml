// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Effects
import "focus_within.mjs" as FocusWithin
import "key_press.mjs" as KeyPress

// Teams' lobby notification (ufd_lobby, measured on winpc): shown at the
// top of the stage while people wait and the People pane is closed. One
// person: their name (with the Unverified badge for a screened guest), then
// Deny and Admit, or Deny and View Lobby for a suspected bot. More: the
// first name, " +n" and View Lobby only. The bell mutes these for the rest
// of the meeting (an 8 s confirmation with Undo); the cross hides it until
// the lobby changes.
Item {
    id: root
    // The theme (Main.qml registers it), typed for the More info link.
    readonly property Theme th: theme
    /// Who waits: [{id, name, suspected}].
    property var lobby: []
    /// The People pane is open (Teams dismisses the toast then).
    property bool rosterOpen: false
    property bool muted: false
    signal admit(string id, string name)
    signal deny(string id, string name)
    signal viewLobby()
    /// Teams' lobby chat (organizers, one person waiting who isn't a
    /// suspected bot): the chat button before Deny opens it.
    property bool chatAvailable: false
    signal chatLobby()
    readonly property bool chatShown: chatAvailable && lobby.length === 1 && !first.suspected

    /// The lobby as it was when the toast was dismissed; it comes back when
    /// someone new arrives or leaves.
    property string dismissedFor: ""
    readonly property string signature: lobby.map(p => p.id).join(",")
    readonly property bool confirming: muteTimer.running
    readonly property bool showing: lobby.length > 0 && !rosterOpen && !muted && dismissedFor !== signature
    visible: showing || confirming
    width: 320
    height: confirming ? 63.3 : 121.2
    readonly property var first: lobby.length ? lobby[0] : ({ id: "", name: "", suspected: false })

    // (The timer first: `muted` alone would hide the toast for a moment, and
    // the keyboard would leave it.)
    function mute() { muteTimer.restart(); muted = true }
    function undoMute() { muted = false; muteTimer.stop() }
    function resetForCall() { muted = false; dismissedFor = ""; muteTimer.stop() }
    // Teams: temporal notifications close after 8 s (Ufd.temporalStackTimeout).
    Timer { id: muteTimer; interval: 8000 }

    // The keyboard (TASK-0857; Teams' order isn't measured: reading order):
    // each button is a Tab stop. The toast comes and goes by itself, and so
    // do its buttons, with the focus on them:
    // - it goes: what had the focus before the toast gets it back;
    // - Mute's confirmation comes: Undo has it; Undo: Mute again;
    // - someone else waits first, or more do: never on that person's Deny or
    //   Admit, which Enter meant for the one before, but on what opens the
    //   lobby (View Lobby, or More info).
    property Item outside: null
    function keysIn() { return FocusWithin.within(root.Window.activeFocusItem, root) }
    function toLobby() { (viewButton.shown ? viewButton : moreInfo).forceActiveFocus(Qt.OtherFocusReason) }
    Connections {
        target: root.Window.window
        function onActiveFocusItemChanged() { if (root.Window.activeFocusItem && !root.keysIn()) root.outside = root.Window.activeFocusItem }
    }
    onVisibleChanged: {
        if (visible || !keysIn()) return
        const to = outside && outside.visible ? outside : root.Window.contentItem
        to.forceActiveFocus(Qt.OtherFocusReason)
    }
    onConfirmingChanged: if (visible && keysIn()) (confirming ? undoStop : muteButton).forceActiveFocus(Qt.OtherFocusReason)
    readonly property string firstId: first.id
    onFirstIdChanged: if (denyButton.activeFocus || admitButton.activeFocus) toLobby()
    // Fluent's keyboard outline (strokeFocus2, 2 px), `out` round what has
    // the focus: only the keyboard gives it to a button or a link here. A
    // `filled` button's is #1AEBFF in High contrast, where its fill is white.
    component Ring: Rectangle {
        property real corner: 4
        property real out: 0
        /// What it is drawn on (Theme.focusRing): its item, or the page
        /// round it.
        property var over: out > 0 ? null : parent
        visible: parent.activeFocus
        anchors.fill: parent; anchors.margins: -out
        radius: corner + out; color: "transparent"
        border.width: 2; border.color: root.th.focusRing(over)
    }

    // The surface: #FAFAFA, 0.67 #F0F0F0 edge, radius 8, and Teams'
    // drop-shadow(0 0.6px 1.8px .11) drop-shadow(0 3.2px 7.2px .13).
    RectangularShadow { anchors.fill: surface; radius: 8; offset.y: 0.6; blur: 1.8; color: Qt.rgba(0, 0, 0, 0.11) }
    RectangularShadow { anchors.fill: surface; radius: 8; offset.y: 3.2; blur: 7.2; color: Qt.rgba(0, 0, 0, 0.13) }
    Rectangle {
        id: surface
        width: parent.width; height: parent.height
        radius: 8
        color: root.th.quoteFill
        border.color: root.th.quoteBorder; border.width: 0.67
    }

    // The waiting notification.
    Item {
        visible: !root.confirming
        anchors.fill: parent
        FluentIcon { x: 12; y: 12; name: "people-team-20-filled"; size: 16; color: root.th.text }
        Text {
            x: 36; y: 12; height: 20; verticalAlignment: Text.AlignVCenter
            text: qsTr("Waiting in the lobby")
            font.family: root.th.font; font.pixelSize: 12
            color: root.th.text
        }
        ToastButton { id: muteButton; x: 263.1; y: 14; icon: "alert-snooze-20"; label: qsTr("Mute these notifications"); onClicked: root.mute() }
        ToastButton { x: 290.6; y: 14; icon: "dismiss-20"; label: qsTr("Dismiss"); onClicked: root.dismissedFor = root.signature }

        // Who: the first name, their badge, and " +n" for the others.
        Row {
            x: 12; y: 40; height: 24.5
            spacing: 0
            Text {
                id: firstName
                anchors.verticalCenter: parent.verticalCenter
                width: Math.min(implicitWidth, 294.7 - (badge.visible ? badge.width + 4 : 0) - (more.visible ? more.implicitWidth : 0) - (moreInfo.visible ? moreInfo.implicitWidth + 4 : 0))
                elide: Text.ElideRight
                textFormat: Text.PlainText
                text: root.first.name
                font.family: root.th.font; font.pixelSize: 14
                color: root.th.textSecondary
            }
            Item { visible: badge.visible; width: 4; height: 1 }
            UnverifiedBadge { id: badge; visible: !!root.first.suspected; anchors.verticalCenter: parent.verticalCenter }
            Text {
                id: more
                visible: root.lobby.length > 1
                anchors.verticalCenter: parent.verticalCenter
                textFormat: Text.PlainText
                text: " +" + (root.lobby.length - 1)
                font.family: root.th.font; font.pixelSize: 14
                color: root.th.textSecondary
            }
            // One person waiting: Teams' inline "More info" link after
            // their name opens the People pane (523598, ECS
            // enableShowParticipantsListLinkInLobby, on;
            // calling_lobby_participant_list_more_info).
            Item { visible: moreInfo.visible; width: 4; height: 1 }
            Text {
                id: moreInfo
                visible: root.lobby.length === 1
                anchors.verticalCenter: parent.verticalCenter
                text: qsTr("More info")
                font.family: root.th.font; font.pixelSize: 14; font.underline: true
                color: moreInfoHover.hovered ? root.th.brandHover : root.th.brandForeground1
                HoverHandler { id: moreInfoHover; cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: root.viewLobby() }
                Accessible.role: Accessible.Link
                Accessible.name: text
                onVisibleChanged: if (!visible && activeFocus && root.showing) root.toLobby()
                activeFocusOnTab: true
                Keys.onReturnPressed: e => { if (KeyPress.acts(e)) root.viewLobby() }
                Keys.onEnterPressed: e => { if (KeyPress.acts(e)) root.viewLobby() }
                Keys.onSpacePressed: e => { if (KeyPress.acts(e)) root.viewLobby() }
                Accessible.onPressAction: root.viewLobby()
                Ring { corner: 0; out: 2 }
            }
        }

        // The actions (Teams' lobby-popup buttons, 8 apart, sharing the width).
        Row {
            id: actions
            x: 12; y: 76.5
            spacing: 8
            /// More than one waits: View Lobby alone. One: Deny, and Admit or
            /// (a suspected bot) View Lobby.
            readonly property bool many: root.lobby.length > 1
            readonly property real buttonWidth: many ? 294.7 - (root.chatShown ? 40 : 0) : (294.7 - (root.chatShown ? 40 : 0) - 8) / 2
            // "Send message to lobby participants" (measured on winpc
            // 2026-11-11): 32 x 31.3, white, a NeutralStroke1 edge, radius
            // 4, the chat glyph (20, filled on hover).
            Rectangle {
                id: hcFill1
                visible: root.chatShown
                width: 32; height: 31.3; radius: 4
                color: ch.hovered ? root.th.menuHover : root.th.surface
                border.color: root.th.stroke; border.width: 0.67
                FluentIcon { anchors.centerIn: parent; name: ch.hovered ? "chat-20-filled" : "chat-20"; size: 20; color: root.th.onFill(hcFill1, ch.hovered ? root.th.brand : root.th.text) }
                HoverHandler { id: ch; cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: root.chatLobby() }
                onVisibleChanged: if (!visible && activeFocus && root.showing) root.toLobby()
                activeFocusOnTab: true
                Keys.onReturnPressed: e => { if (KeyPress.acts(e)) root.chatLobby() }
                Keys.onEnterPressed: e => { if (KeyPress.acts(e)) root.chatLobby() }
                Keys.onSpacePressed: e => { if (KeyPress.acts(e)) root.chatLobby() }
                Accessible.onPressAction: root.chatLobby()
                Ring {}
                Accessible.role: Accessible.Button
                Accessible.name: qsTr("Send message to lobby participants")
            }
            ActionButton { id: denyButton; shown: !actions.many; width: actions.buttonWidth; label: qsTr("Deny"); onClicked: root.deny(root.first.id, root.first.name) }
            ActionButton { id: viewButton; shown: actions.many || !!root.first.suspected; width: actions.buttonWidth; primary: true; label: qsTr("View Lobby"); onClicked: root.viewLobby() }
            ActionButton { id: admitButton; shown: !actions.many && !root.first.suspected; width: actions.buttonWidth; primary: true; label: qsTr("Admit"); onClicked: root.admit(root.first.id, root.first.name) }
        }
    }

    // "Lobby notifications are muted for the rest of the meeting. Undo"
    Item {
        visible: root.confirming
        anchors.fill: parent
        FluentIcon { x: 12; y: 21; name: "alert-snooze-20"; size: 20; color: root.th.textSecondary }
        Text {
            id: mutedText
            x: 40; y: 11.7; width: 252.7 - 2
            wrapMode: Text.Wrap
            textFormat: Text.StyledText
            text: qsTr("Lobby notifications are muted for the rest of the meeting.") + " <a href=\"undo\" style=\"color:" + root.th.brandLink + "\">" + qsTr("Undo") + "</a>"
            linkColor: root.th.brandLink
            font.family: root.th.font; font.pixelSize: 14; lineHeight: 20; lineHeightMode: Text.FixedHeight
            color: root.th.textSecondary
            onLinkActivated: root.undoMute()
            HoverHandler { cursorShape: parent.hoveredLink ? Qt.PointingHandCursor : Qt.ArrowCursor }
            // Undo as a Tab stop, over the link's words where the text ends
            // (as SignOutDialog's Learn more).
            property real lastEnd: 0
            property real lastY: 0
            onLineLaidOut: line => { mutedText.lastEnd = line.x + line.implicitWidth; mutedText.lastY = line.number * mutedText.lineHeight }
            TextMetrics { id: undoWidth; font: mutedText.font; text: qsTr("Undo") }
            Item {
                id: undoStop
                x: Math.max(0, mutedText.lastEnd - undoWidth.advanceWidth); y: mutedText.lastY
                width: Math.max(1, mutedText.lastEnd - x); height: mutedText.lineHeight
                Accessible.role: Accessible.Link
                Accessible.name: undoWidth.text
                activeFocusOnTab: true
                Keys.onReturnPressed: e => { if (KeyPress.acts(e)) root.undoMute() }
                Keys.onEnterPressed: e => { if (KeyPress.acts(e)) root.undoMute() }
                Keys.onSpacePressed: e => { if (KeyPress.acts(e)) root.undoMute() }
                Accessible.onPressAction: root.undoMute()
                Ring { corner: 0; out: 2 }
            }
        }
        ToastButton { x: 290.6; y: 15; icon: "dismiss-20"; label: qsTr("Dismiss"); onClicked: muteTimer.stop() }
    }

    // An action: Deny outlined, View Lobby and Admit in brand.
    component ActionButton: Rectangle {
        id: ab
        property bool shown: true
        property bool primary: false
        property string label
        signal clicked()
        visible: shown
        height: 31.3; radius: 4
        color: primary ? (bh.hovered ? root.th.brandHover : root.th.brandFill) : (bh.hovered ? root.th.menuHover : root.th.surface)
        border.color: primary ? "transparent" : root.th.stroke; border.width: 0.67
        Text {
            anchors.centerIn: parent
            textFormat: Text.PlainText
            text: ab.label
            font.family: root.th.font; font.pixelSize: 14; font.weight: Font.DemiBold
            color: root.th.onFill(ab, ab.primary ? "white" : root.th.text)
        }
        HoverHandler { id: bh; cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: ab.clicked() }
        onVisibleChanged: if (!visible && activeFocus && root.showing) root.toLobby()
        Accessible.role: Accessible.Button
        Accessible.name: ab.label
        activeFocusOnTab: true
        Keys.onReturnPressed: e => { if (KeyPress.acts(e)) ab.clicked() }
        Keys.onEnterPressed: e => { if (KeyPress.acts(e)) ab.clicked() }
        Keys.onSpacePressed: e => { if (KeyPress.acts(e)) ab.clicked() }
        Accessible.onPressAction: ab.clicked()
        Ring {}
    }

    // Teams' alert buttons: a 16 px target with a 20 px glyph in #616161.
    component ToastButton: Item {
        id: tb
        property string icon
        property string label
        signal clicked()
        width: 16; height: 16
        FluentIcon { anchors.centerIn: parent; name: tb.icon; size: 20; color: root.th.textSecondary }
        HoverHandler { cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: tb.clicked() }
        activeFocusOnTab: true
        Keys.onReturnPressed: e => { if (KeyPress.acts(e)) tb.clicked() }
        Keys.onEnterPressed: e => { if (KeyPress.acts(e)) tb.clicked() }
        Keys.onSpacePressed: e => { if (KeyPress.acts(e)) tb.clicked() }
        Accessible.onPressAction: tb.clicked()
        Ring { corner: 0; out: 4 }
        Accessible.role: Accessible.Button
        Accessible.name: tb.label
    }
}
