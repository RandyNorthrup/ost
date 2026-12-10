import QtQuick
import QtQuick.Window

// Teams' sharer border (measured on testpc1 2026-12-10, Teams desktop
// 26334 sharing a test pattern window): while you share, Teams frames what
// you share with its own window (ScreenBorderWindow, owned by ms-teams,
// always on top, display affinity 0x11 so it stays out of the capture),
// exactly over the shared window's visible frame, drawing 2 px of yellow
// inside it: the outer pixel #F1D832, the inner #FFE640. It goes when the
// share stops.
// OST: a shared screen's monitor (where the portal says it is). On Wayland
// an overlay-layer surface on that monitor, against its edges (exclusive
// zone -1); a window of its own elsewhere (no transient parent: it stays
// when the call window minimizes). Transparent to the pointer, and kept
// out of what's shared where KWin can (a layer surface has no title, so by
// its place).
Window {
    id: sb
    /// The app's backend (handed in: this file reads no globals).
    property var host
    /// The shared monitor (a Qt screen).
    property var target: null
    title: "OST sharing border"
    flags: Qt.Tool | Qt.FramelessWindowHint | Qt.WindowStaysOnTopHint | Qt.WindowTransparentForInput | Qt.WindowDoesNotAcceptFocus
    transientParent: null
    color: "transparent"
    // (WindowTool is made at run time: qmllint can't see OST's own types.)
    property var tool: null
    property bool layered: false
    Component.onCompleted: {
        const s = target
        if (!s) return
        screen = s
        x = s.virtualX; y = s.virtualY; width = s.width; height = s.height
        tool = Qt.createQmlObject("import com.ost.desktop\nWindowTool {}", sb.contentItem, "shareBorderTool")
        layered = tool.layerPrepare("ost-share-border", 3)
        if (layered) {
            tool.layerOverlay()
            tool.layerPlace(1 | 2 | 4 | 8, 0, 0, 0, 0)
        }
        visible = true
    }
    onVisibleChanged: if (visible) {
        host.excludeWindowFromCapture(title)
        host.excludeSurfaceFromCapture(Math.round(x), Math.round(y), Math.round(width), Math.round(height))
    }
    Rectangle { anchors.fill: parent; color: "transparent"; border.width: 1; border.color: "#F1D832" }
    Rectangle { anchors.fill: parent; anchors.margins: 1; color: "transparent"; border.width: 1; border.color: "#FFE640" }
}
