import QtQuick
import QtQuick.Window

// Teams' sharer border (measured on testpc1 2026-12-10, Teams desktop
// 26334 sharing a test pattern window): while you share, Teams frames what
// you share with its own window (ScreenBorderWindow, owned by ms-teams,
// always on top, display affinity 0x11 so it stays out of the capture),
// exactly over the shared window's visible frame, drawing 2 px of yellow
// inside it: the outer pixel #F1D832, the inner #FFE640. It goes when the
// share stops.
// OST: a screen share's monitor (where the portal says it is), kept out of
// what's shared where KWin can (excludeFromCapture), on the overlay layer
// on Wayland; a shared window's place isn't known on Linux, so a window
// share has none.
Window {
    id: sb
    /// The app's backend (handed in: this file reads no globals).
    property var host
    /// The shared monitor (a Qt screen).
    property var target: null
    readonly property string borderTitle: "OST sharing border"
    title: borderTitle
    flags: Qt.Tool | Qt.FramelessWindowHint | Qt.WindowStaysOnTopHint | Qt.WindowTransparentForInput | Qt.WindowDoesNotAcceptFocus
    color: "transparent"
    Component.onCompleted: {
        if (!target) return
        screen = target
        x = target.virtualX; y = target.virtualY; width = target.width; height = target.height
        host.prepareAnnotationOverlay(borderTitle)
        visible = true
    }
    onVisibleChanged: if (visible) host.excludeWindowFromCapture(borderTitle)
    Rectangle { anchors.fill: parent; color: "transparent"; border.width: 1; border.color: "#F1D832" }
    Rectangle { anchors.fill: parent; anchors.margins: 1; color: "transparent"; border.width: 1; border.color: "#FFE640" }
}
