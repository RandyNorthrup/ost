pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic

// The app details' screenshots carousel (Teams 26304 on testpc1
// 2026-12-12 over CDP, Jira; Fluent's circular Carousel; TASK-0673):
// - slides 692 wide and 380 tall side by side, the next one showing past
//   the current at the column's end (773); the picture (radius 8, "Jira
//   screenshot, item 1 of 5") 8 in from the slide's sides;
// - Previous (8 left of the first slide) and Next (16 in from the
//   column's end): round 32 px buttons, NeutralBackground1 with shadow 4
//   and a 20 px chevron, 196.5 down; from the last slide Next goes back to
//   the first, and Previous from the first to the last;
// - the dots under the slides, 5 below, centred: 24 px buttons
//   ("Carousel navigation button N", tabs) with an 8 px NeutralForeground1
//   dot at 60 % opacity, the current one a 16 x 8 pill at full.
Item {
    id: root
    required property Theme th
    property string appName
    /// The pictures (local file addresses once fetched, "" until then),
    /// one per screenshot.
    property var shots: []
    property int at: 0
    /// Which app's: a new one starts at the first picture (the pictures
    /// themselves change as they land).
    property string key
    onKeyChanged: at = 0
    readonly property int count: shots.length
    readonly property real slideWidth: 692
    readonly property real slideHeight: 380.1
    function go(i) { at = (i + count) % Math.max(1, count) }

    width: 773
    height: count > 0 ? slideHeight + 4.9 + 24 : 0
    visible: count > 0

    Item {
        id: strip
        width: parent.width; height: root.slideHeight
        clip: true
        Row {
            x: -root.at * root.slideWidth
            Behavior on x { NumberAnimation { duration: 300; easing.type: Easing.OutCubic } }
            Repeater {
                model: root.shots
                Item {
                    id: slide
                    required property string modelData
                    required property int index
                    width: root.slideWidth; height: root.slideHeight
                    Image {
                        id: pic
                        x: 8; width: parent.width - 16; height: parent.height
                        fillMode: Image.PreserveAspectCrop
                        asynchronous: true; smooth: true; mipmap: true
                        sourceSize.width: width * 2
                        source: slide.modelData
                    }
                    RoundedCorners { anchors.fill: pic; radius: 8; background: root.th.surface }
                    Accessible.role: Accessible.Graphic
                    Accessible.name: qsTr("%1 screenshot, item %2 of %3").arg(root.appName).arg(slide.index + 1).arg(root.count)
                }
            }
        }
    }

    component NavButton: FluentSurface {
        id: nb
        property bool next: false
        width: 32; height: 32; radius: 16; depth: 4
        y: 196.5
        visible: root.count > 1
        color: nbTap.pressed ? root.th.pressed : nbHover.hovered ? root.th.menuHover : root.th.surface
        borderColor: root.th.highContrast ? root.th.text : "transparent"
        FluentIcon { anchors.centerIn: parent; size: 20; name: nb.next ? "chevron-right-20" : "chevron-left-20"; color: root.th.onFill(nb, root.th.text) }
        Rectangle { visible: nb.activeFocus; anchors.fill: parent; anchors.margins: -2; radius: 18; color: "transparent"; border.width: 2; border.color: root.th.text }
        HoverHandler { id: nbHover; cursorShape: Qt.PointingHandCursor }
        TapHandler { id: nbTap; onTapped: root.go(root.at + (nb.next ? 1 : -1)) }
        activeFocusOnTab: visible
        Keys.onReturnPressed: root.go(root.at + (nb.next ? 1 : -1))
        Keys.onSpacePressed: root.go(root.at + (nb.next ? 1 : -1))
        Accessible.role: Accessible.Button
        Accessible.name: nb.next ? qsTr("Next") : qsTr("Previous")
        ToolTip.visible: nbHover.hovered; ToolTip.delay: 500
        ToolTip.text: Accessible.name
        Accessible.onPressAction: root.go(root.at + (nb.next ? 1 : -1))
    }
    NavButton { x: -8 }
    NavButton { next: true; x: root.width - 16 }

    // The dots.
    Row {
        id: dots
        visible: root.count > 1
        anchors.horizontalCenter: parent.horizontalCenter
        y: root.slideHeight + 4.9
        Repeater {
            model: root.count
            Item {
                id: dot
                required property int index
                width: 24; height: 24
                readonly property bool current: index === root.at
                Rectangle {
                    anchors.centerIn: parent
                    width: dot.current ? 16 : 8; height: 8; radius: 4
                    color: root.th.text
                    opacity: dot.current ? 1 : 0.6
                }
                Rectangle { visible: dot.activeFocus; anchors.fill: parent; radius: 4; color: "transparent"; border.width: 2; border.color: root.th.text }
                HoverHandler { cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: root.go(dot.index) }
                activeFocusOnTab: true
                Keys.onReturnPressed: root.go(dot.index)
                Keys.onLeftPressed: root.go(root.at - 1)
                Keys.onRightPressed: root.go(root.at + 1)
                Accessible.role: Accessible.PageTab
                Accessible.name: qsTr("Carousel navigation button %1").arg(dot.index + 1)
                Accessible.selected: dot.current
                Accessible.onPressAction: root.go(dot.index)
            }
        }
    }
}
