// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtQuick.Controls.Basic

// Teams' zoom buttons in a shared screen's name tag (ZoomUIControls,
// "screen-share-zoom-controls"; measured in Teams 26304's web client,
// 2026-12-09): Zoom out, Zoom in and, once zoomed, Reset zoom; 22 x 22
// transparent buttons 2 apart (2 in from the name, 1 at the end), white
// 16 px Subtract / Add and a 20 px PageFit, #BDBDBD when disabled, the
// filled glyph in the brand colour on hover; the browser's title tooltip.
Row {
    id: zb
    /// The ShareZoom these buttons drive.
    property var zoom
    leftPadding: 2; rightPadding: 1; spacing: 2
    height: 24
    // White glyphs, #BDBDBD disabled, the brand colour on hover (the
    // window sets them from its theme: high contrast changes the last two).
    property color glyphColor: "#FFFFFF"
    property color disabledColor: "#BDBDBD"
    property color hoverColor: "#5B5FC7"

    // Teams moves the focus as the level changes: to Zoom in at 100 % or
    // after zooming in, to Zoom out at 200 % or after zooming out.
    Connections {
        target: zb.zoom
        function onStepped(by) {
            const z = zb.zoom
            if (z.level === z.levels.length - 1) outB.forceActiveFocus()
            else if (z.level === 0 || by > 0) inB.forceActiveFocus()
            else outB.forceActiveFocus()
        }
    }

    ZoomButton {
        id: outB
        glyph: "subtract-20"; glyphSize: 16
        glyphColor: zb.glyphColor; disabledColor: zb.disabledColor; hoverColor: zb.hoverColor
        tip: qsTr("Zoom out"); name: qsTr("Zoom out")
        enabled: !!zb.zoom && zb.zoom.level > 0
        onActivated: zb.zoom.zoomOut()
    }
    ZoomButton {
        id: inB
        glyph: "add-20"; glyphSize: 16
        glyphColor: zb.glyphColor; disabledColor: zb.disabledColor; hoverColor: zb.hoverColor
        tip: qsTr("Zoom in"); name: qsTr("Zoom in")
        enabled: !!zb.zoom && zb.zoom.level < zb.zoom.levels.length - 1
        onActivated: zb.zoom.zoomIn()
    }
    ZoomButton {
        visible: !!zb.zoom && zb.zoom.zoomed
        glyph: "page-fit-20"; glyphSize: 20
        glyphColor: zb.glyphColor; disabledColor: zb.disabledColor; hoverColor: zb.hoverColor
        tip: qsTr("Reset zoom"); name: qsTr("Reset zoom to 100%")
        onActivated: { zb.zoom.reset(); inB.forceActiveFocus() }
    }

    component ZoomButton: Item {
        id: btn
        property string glyph
        property int glyphSize: 16
        property string tip
        property string name
        property color glyphColor
        property color disabledColor
        property color hoverColor
        signal activated()
        width: 22; height: 22
        anchors.verticalCenter: parent.verticalCenter
        activeFocusOnTab: true
        FluentIcon {
            anchors.centerIn: parent
            size: btn.glyphSize
            name: btnHover.hovered && btn.enabled ? btn.glyph + "-filled" : btn.glyph
            color: !btn.enabled ? btn.disabledColor : btnHover.hovered ? btn.hoverColor : btn.glyphColor
        }
        // Fluent's keyboard outline (strokeFocus2, 2 px).
        Rectangle {
            visible: btn.activeFocus
            anchors.fill: parent; radius: 4; color: "transparent"
            border.width: 2; border.color: "#FFFFFF"
        }
        HoverHandler { id: btnHover; cursorShape: Qt.PointingHandCursor }
        // (The press is taken here, so it never starts a pan underneath.)
        TapHandler { gesturePolicy: TapHandler.WithinBounds; onTapped: if (btn.enabled) btn.activated() }
        Keys.onPressed: e => {
            if (e.key === Qt.Key_Return || e.key === Qt.Key_Enter || e.key === Qt.Key_Space) { e.accepted = true; if (btn.enabled) btn.activated() }
        }
        ToolTip.visible: btnHover.hovered
        ToolTip.delay: 500
        ToolTip.text: btn.tip
        Accessible.role: Accessible.Button
        Accessible.name: btn.name
        Accessible.onPressAction: if (btn.enabled) btn.activated()
    }
}
