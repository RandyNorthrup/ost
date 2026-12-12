pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic

// Teams 26304's search carousels on the All tab (People, Group chats,
// Channels; measured on testpc1 2026-12-12 over CDP, TASK-0671): an 82
// tall strip 34 under the section's heading, clipped to the column, the
// cards 8 apart and a "More ..." card at the end; Previous and Next (24
// px, a 16 px chevron, #BDBDBD at an end, named "people Previous ,
// inactive"; the chevron brand, #BDBDBD at an end; no hover fill, a
// "Previous" / "Next" tooltip) at the end of the heading, 2 up from it.
// Each moves three places (a page); the last page ends at the strip's
// end. The "More ..." link is 96 under the strip's top.
// - People: 248 wide places, the card 246 x 80 1 in; the photo 48 with
//   presence at 16, 16, the name (terms bold, 14) at 72, 17.5 and the
//   address (12, NeutralForeground3) at 72, 40.5.
// - Group chats: 2 in, 294 x 80; the picture 40 at 16, 16, the name at
//   68.5, 18, the people at 68.5, 43 and the last message's date
//   (NeutralForeground2) 16 from the end at 42.
// - Channels: 2 in, 294 x 64 8 down; the team's square picture 32 at 16,
//   16, the channel at 60, 10.5 and the team at 60, 32.
// - "More ...": a card as wide as the others, 80 tall, with a 44 px round
//   BrandBackground2 tile at 12, 18 (People: people, Group chats: people,
//   Channels: people team, 16 px NeutralForeground3) and the label (brand)
//   at 68, 30.
// Screen-reader names as Teams': "People chat card is selected. Press
// Enter to open the one on one chat and press Tab to navigate to the menu
// items.", "group chat card from <name> is selected. ...", "<channel> channel
// in <team> team card is selected. ...".

Item {
    id: root
    required property Theme th
    /// The results' row it shows ({kind: "people", "groupChat" or
    /// "teamsChannel" (Teams' names, read out), items, more, tab}).
    property var entry: ({})
    readonly property string kind: entry.kind || ""
    /// [{title, sub (styled), date, name, mri, presence, photo, meeting, accessible}]
    property var cards: []
    readonly property string more: entry.more || ""
    signal opened(int index)
    signal moreTapped()

    readonly property bool people: kind === "people"
    readonly property real cardWidth: people ? 246 : 294
    readonly property real slotWidth: people ? 248 : 294
    readonly property real step: slotWidth + 8
    readonly property int count: cards.length + 1
    readonly property real viewWidth: width - 32
    readonly property int perPage: Math.max(1, Math.floor((viewWidth + 8) / step))
    // How far the strip can move: its whole length past the view.
    readonly property real maxOffset: Math.max(0, count * step - 8 - viewWidth)
    readonly property int last: Math.ceil(maxOffset / (perPage * step) - 0.001)
    property int at: 0
    readonly property real offset: Math.min(at * perPage * step, maxOffset)
    onLastChanged: at = Math.min(at, last)
    function move(dir) { at = Math.max(0, Math.min(last, at + dir)) }

    width: parent ? parent.width : 0
    // The heading's row over it is 48 tall: the strip starts 14 up in it,
    // 34 under the heading.
    height: 92 - 14

    // Previous and Next, on the heading's line.
    Row {
        anchors.right: parent.right; anchors.rightMargin: 16; y: -14 - 36
        Repeater {
            model: [-1, 1]
            Rectangle {
                id: nav
                required property int modelData
                readonly property bool usable: modelData < 0 ? root.at > 0 : root.at < root.last
                width: 24; height: 24; radius: 4
                color: "transparent"
                activeFocusOnTab: usable
                Keys.onReturnPressed: root.move(nav.modelData)
                Keys.onSpacePressed: root.move(nav.modelData)
                FluentIcon { anchors.centerIn: parent; size: 16; name: nav.modelData < 0 ? "chevron-left-16" : "chevron-right-16"; color: nav.usable ? root.th.brand : root.th.disabled }
                Rectangle { visible: nav.activeFocus; anchors.fill: parent; radius: 4; color: "transparent"; border.width: 2; border.color: root.th.text }
                HoverHandler { id: navHover; cursorShape: nav.usable ? Qt.PointingHandCursor : Qt.ArrowCursor }
                TapHandler { enabled: nav.usable; onTapped: root.move(nav.modelData) }
                Accessible.role: Accessible.Button
                Accessible.name: root.kind + " " + (nav.modelData < 0 ? qsTr("Previous") : qsTr("Next")) + " " + (nav.usable ? "" : qsTr(", inactive"))
                Accessible.onPressAction: if (nav.usable) root.move(nav.modelData)
                ToolTip.visible: navHover.hovered; ToolTip.delay: 500
                ToolTip.text: nav.modelData < 0 ? qsTr("Previous") : qsTr("Next")
            }
        }
    }

    Item {
        x: 16; y: -14; width: parent.width - 32; height: 82
        clip: true
        Row {
            x: (root.people ? 0 : 2) - root.offset
            Behavior on x { NumberAnimation { duration: 200; easing.type: Easing.OutCubic } }
            spacing: 8
            Repeater {
                model: root.cards
                Item {
                    id: slot
                    required property var modelData
                    required property int index
                    width: root.slotWidth; height: 82
                    FluentSurface {
                        id: card
                        x: root.people ? 1 : 0
                        y: root.kind === "teamsChannel" ? 8 : root.people ? 1 : 0
                        width: root.cardWidth; height: root.kind === "teamsChannel" ? 64 : 80
                        depth: 2; radius: 8; color: root.th.surface
                        Avatar {
                            x: 16; y: 16
                            size: root.kind === "people" ? 48 : root.kind === "groupChat" ? 40 : 32
                            name: slot.modelData.name || ""
                            photoId: root.kind === "people" ? (slot.modelData.mri || "") : (slot.modelData.photo || "")
                            presence: slot.modelData.presence || ""
                            group: root.kind === "groupChat"
                            meeting: !!slot.modelData.meeting
                            square: root.kind === "teamsChannel"; squareRadius: 4
                            opensProfile: root.kind === "people"
                        }
                        readonly property real textX: root.kind === "people" ? 72 : root.kind === "groupChat" ? 68.5 : 60
                        Text {
                            x: card.textX; y: root.kind === "people" ? 17.5 : root.kind === "groupChat" ? 18 : 10.5
                            width: card.width - card.textX - (root.kind === "groupChat" ? 50 : 12)
                            elide: Text.ElideRight; textFormat: Text.StyledText
                            text: slot.modelData.title || ""
                            font.family: root.th.font; font.pixelSize: 14; color: root.th.text
                        }
                        Text {
                            x: card.textX; y: root.kind === "people" ? 40.5 : root.kind === "groupChat" ? 43 : 32
                            width: card.width - card.textX - (root.kind === "groupChat" ? 50 : 12)
                            elide: Text.ElideRight; textFormat: root.kind === "teamsChannel" ? Text.PlainText : Text.StyledText
                            text: slot.modelData.sub || ""
                            font.family: root.th.font; font.pixelSize: 12
                            color: root.kind === "people" ? root.th.textSecondary : root.th.text
                        }
                        Text {
                            visible: root.kind === "groupChat"
                            anchors.right: parent.right; anchors.rightMargin: 16; y: 42
                            textFormat: Text.PlainText; text: slot.modelData.date || ""
                            font.family: root.th.font; font.pixelSize: 12; color: root.th.textStrong
                        }
                        HoverHandler { cursorShape: Qt.PointingHandCursor }
                        TapHandler { onTapped: root.opened(slot.index) }
                        activeFocusOnTab: true
                        Keys.onReturnPressed: root.opened(slot.index)
                        Rectangle { visible: card.activeFocus; anchors.fill: parent; radius: 8; color: "transparent"; border.width: 2; border.color: root.th.text }
                        Accessible.role: Accessible.Button
                        Accessible.name: slot.modelData.accessible || ""
                        Accessible.onPressAction: root.opened(slot.index)
                    }
                }
            }
            // "More people" / "More group chats" / "More channels".
            Item {
                width: root.slotWidth; height: 82
                FluentSurface {
                    id: moreCard
                    x: root.people ? 1 : 0; y: root.people ? 1 : 0
                    width: root.cardWidth; height: 80
                    depth: 2; radius: 8; color: root.th.surface
                    Rectangle {
                        x: 12; y: 18; width: 44; height: 44; radius: 22
                        color: root.th.brandTint
                        FluentIcon { anchors.centerIn: parent; size: 16; name: root.kind === "teamsChannel" ? "people-team-20" : "people-20"; color: root.th.textSecondary }
                    }
                    Text { x: 68; y: 30; height: 20; textFormat: Text.PlainText; text: root.more; font.family: root.th.font; font.pixelSize: 14; color: root.th.brandLink }
                    HoverHandler { cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: root.moreTapped() }
                    activeFocusOnTab: true
                    Keys.onReturnPressed: root.moreTapped()
                    Rectangle { visible: moreCard.activeFocus; anchors.fill: parent; radius: 8; color: "transparent"; border.width: 2; border.color: root.th.text }
                    Accessible.role: Accessible.Button
                    Accessible.name: root.more
                    Accessible.onPressAction: root.moreTapped()
                }
            }
        }
    }
}
