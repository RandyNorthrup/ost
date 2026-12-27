// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic
import com.ost.desktop

// The app details' screenshots carousel (Teams 26304 on testpc1
// 2026-12-12 over CDP, Jira; Fluent's circular Carousel; TASK-0673):
// - slides 692 wide and 380.1 tall side by side (scaling proportionally
//   when the dialog narrows on small windows), the next one showing past
//   the current at the column's end (773); the picture (radius 8, "Jira
//   screenshot, item 1 of 5") 8 in from the slide's sides;
// - Previous (8 left of the first slide) and Next (16 in from the
//   column's end): round 32 px buttons, NeutralBackground1 with shadow 4
//   and a 20 px chevron, 196.5 down; from the last slide Next goes back to
//   the first, and Previous from the first to the last;
// - the dots under the slides, 5 below, centred: 24 px tabs in a
//   RovingRow ("Carousel navigation button N") with an 8 px
//   NeutralForeground1 dot at 60 % opacity, the current one a 16 x 8 pill
//   at full;
// - each remote picture loads through Backends.core.picture() (the engine's
//   checked public-https, size/time-capped, raster fetch), showing a calm
//   placeholder while loading and when one fails without moving the layout.
Item {
    id: root
    objectName: "app-screenshots"
    required property Theme th
    property string appName
    /// The screenshots' remote https addresses, in listing order.
    property var shots: []
    property int at: 0
    /// Raised when a carousel control takes keyboard focus so the parent
    /// Flickable can reveal it.
    signal focusedItem(Item item)
    // (Another app starts at its first picture: there are none until its
    // details are here.)
    onCountChanged: if (at >= count) at = 0
    onAtChanged: if (dotRep.count > at && at >= 0) dots.current = dotRep.itemAt(at)
    readonly property int count: shots ? shots.length : 0
    readonly property real slideWidth: root.width >= 773 ? 692 : Math.max(240, Math.round(root.width * 692 / 773))
    readonly property real slideHeight: root.width >= 773 ? 380.1 : Math.round((slideWidth - 16) * 380.1 / 676)
    readonly property color ring: root.th.pick("#000000", "#FFFFFF", root.th.hcHighlight)
    function go(i) { if (count > 0) at = ((i % count) + count) % count }

    width: 773
    height: count > 0 ? slideHeight + (count > 1 ? 4.9 + 24 : 0) : 0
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
                    objectName: "screenshot-slide-" + index
                    width: root.slideWidth; height: root.slideHeight
                    readonly property bool fetchFailed: { Backends.core.emoticonsVersion; return !slide.modelData || Backends.core.pictureFailed(slide.modelData) }
                    readonly property bool ready: pic.status === Image.Ready
                    readonly property bool failed: !ready && (fetchFailed || pic.status === Image.Error)
                    readonly property bool loading: !ready && !failed

                    // Calm neutral frame (fixed size: loading, ready and
                    // failed never move the dialog's layout).
                    Rectangle {
                        x: 8; width: parent.width - 16; height: parent.height
                        visible: !slide.ready
                        radius: 8
                        color: root.th.bubble
                        border.width: 1
                        border.color: root.th.quoteBorder
                        BusyIndicator {
                            objectName: "shot-loading"
                            anchors.centerIn: parent
                            width: 28; height: 28
                            visible: slide.loading
                            running: visible && root.visible
                            palette.dark: root.th.textSecondary
                        }
                        // (No words: Teams has none for it.)
                        FluentIcon {
                            objectName: "shot-failed"
                            visible: slide.failed
                            anchors.centerIn: parent
                            size: 32; name: "image-20"
                            color: root.th.textSecondary
                        }
                    }

                    Image {
                        id: pic
                        objectName: "shot-image"
                        x: 8; width: parent.width - 16; height: parent.height
                        opacity: slide.ready ? 1 : 0
                        fillMode: Image.PreserveAspectCrop
                        asynchronous: true; smooth: true; mipmap: true
                        sourceSize.width: 1352
                        source: { Backends.core.emoticonsVersion; return Backends.core.picture(slide.modelData) }
                    }
                    RoundedCorners {
                        anchors.fill: pic
                        visible: slide.ready
                        radius: 8
                        background: root.th.surface
                    }
                    Rectangle {
                        anchors.fill: pic
                        visible: slide.ready && root.th.highContrast
                        radius: 8; color: "transparent"
                        border.width: 1; border.color: root.th.transparentStroke
                    }
                    Accessible.role: Accessible.Graphic
                    Accessible.name: qsTr("%1 screenshot, item %2 of %3").arg(root.appName).arg(slide.index + 1).arg(root.count)
                }
            }
        }
    }

    component NavButton: FluentSurface {
        id: nb
        property bool next: false
        readonly property string label: nb.next ? qsTr("Next") : qsTr("Previous")
        objectName: nb.next ? "screenshots-next" : "screenshots-prev"
        width: 32; height: 32; radius: 16; depth: 4
        y: root.width >= 773 ? 196.5 : Math.round(root.slideHeight * 196.5 / 380.1)
        visible: root.count > 1
        color: nbTap.pressed ? root.th.pressed : nbHover.hovered ? root.th.menuHover : root.th.menu
        borderColor: root.th.highContrast ? root.th.text : "transparent"
        FluentIcon { anchors.centerIn: parent; size: 20; name: nb.next ? "chevron-right-20" : "chevron-left-20"; color: root.th.onFill(nb, root.th.text) }
        Rectangle { visible: nb.activeFocus; anchors.fill: parent; anchors.margins: -2; radius: 18; color: "transparent"; border.width: 2; border.color: root.ring }
        HoverHandler { id: nbHover; cursorShape: Qt.PointingHandCursor }
        TapHandler { id: nbTap; gesturePolicy: TapHandler.ReleaseWithinBounds; onTapped: root.go(root.at + (nb.next ? 1 : -1)) }
        activeFocusOnTab: true
        onActiveFocusChanged: if (activeFocus) root.focusedItem(nb)
        Keys.onReturnPressed: e => { e.accepted = true; root.go(root.at + (nb.next ? 1 : -1)) }
        Keys.onEnterPressed: e => { e.accepted = true; root.go(root.at + (nb.next ? 1 : -1)) }
        Keys.onSpacePressed: e => { e.accepted = true; root.go(root.at + (nb.next ? 1 : -1)) }
        Accessible.role: Accessible.Button
        Accessible.name: nb.label
        ToolTip.visible: nbHover.hovered; ToolTip.delay: 500
        ToolTip.text: nb.label
        Accessible.onPressAction: root.go(root.at + (nb.next ? 1 : -1))
    }
    NavButton { x: -8 }
    NavButton { next: true; x: root.width - 16 }

    // The dots (Fluent CarouselNav tablist: one Tab stop with Left/Right/Home/End).
    RovingRow {
        id: dots
        objectName: "screenshots-dots"
        visible: root.count > 1
        activeFocusOnTab: true
        anchors.horizontalCenter: parent.horizontalCenter
        y: root.slideHeight + 4.9
        items: [dotRep]
        wrap: true
        selected: dotRep.count > root.at && root.at >= 0 ? dotRep.itemAt(root.at) : null
        Accessible.role: Accessible.PageTabList
        Repeater {
            id: dotRep
            model: root.count
            Item {
                id: dot
                required property int index
                objectName: "screenshots-dot-" + index
                width: 24; height: 24
                readonly property bool current: index === root.at
                Rectangle {
                    anchors.centerIn: parent
                    width: dot.current ? 16 : 8; height: 8; radius: 4
                    color: root.th.text
                    opacity: dot.current ? 1 : 0.6
                }
                Rectangle { visible: dot.activeFocus; anchors.fill: parent; radius: 4; color: "transparent"; border.width: 2; border.color: root.ring }
                onActiveFocusChanged: if (activeFocus) root.focusedItem(dot)
                HoverHandler { cursorShape: Qt.PointingHandCursor }
                TapHandler { gesturePolicy: TapHandler.ReleaseWithinBounds; onTapped: root.go(dot.index) }
                Accessible.role: Accessible.PageTab
                Accessible.name: qsTr("Carousel navigation button %1").arg(dot.index + 1)
                Accessible.selected: dot.current
                Accessible.onPressAction: root.go(dot.index)
            }
        }
    }
}
