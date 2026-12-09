import QtQuick
import com.ost.desktop

// Teams' "Don't need the floating window?" (the floating UFD the call
// monitor opens after its Minimize has been clicked 4 times, Teams 26304:
// floating-ufd-app 211532, alertType CallMonitorHideOnMinimizeSuggestion):
// a warning alert in its own top-most window, centred on the work area 70
// down from its top; the Stack glyph, the title, "You can stop it from
// appearing when you minimize the meeting window. Turn it back on anytime
// in More > Settings > Accessibility.", the primary [Hide window] (the
// StackOff glyph, focused) and Close. Hide window turns on "Hide Call
// Monitor when minimizing meeting window". It goes when dismissed, acted
// on, or when the call monitor goes (the meeting window shown again, the
// call over).
Window {
    id: sw
    signal hideWindow()
    flags: Qt.Window | Qt.FramelessWindowHint | Qt.WindowStaysOnTopHint | Qt.WindowDoesNotAcceptFocus
    color: "transparent"
    title: qsTr("Don't need the floating window?") + " | OST"
    width: Math.ceil(card.width + 16); height: Math.ceil(card.height + 16)
    // Teams' floating UFD: centred, 70 down from the work area's top.
    readonly property int topGap: 70
    x: screen ? screen.virtualX + Math.round((screen.desktopAvailableWidth - width) / 2) : 0
    y: screen ? screen.virtualY + topGap : 0
    property bool layered: false
    WindowTool { id: windowTool }
    Component.onCompleted: layered = windowTool.layerPrepare("ost-call-monitor-suggestion", 3)
    // Anchored to the top (1) only: the compositor centres it across.
    onVisibleChanged: if (visible && layered) windowTool.layerPlace(1, 0, topGap, 0, 0)

    CallAlert {
        id: card
        x: 8; y: 8
        icon: "stack-20"
        title: qsTr("Don't need the floating window?")
        text: qsTr("You can stop it from appearing when you minimize the meeting window. Turn it back on anytime in More > Settings > Accessibility.")
        actionText: qsTr("Hide window")
        actionIcon: "stack-off-20-filled"
        actionPrimary: true
        onDismissed: sw.close()
        onAction: { sw.hideWindow(); sw.close() }
    }
    function cardForTest() { return card }
}
