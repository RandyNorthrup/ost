// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import "work_area.mjs" as WorkArea

// Teams' "Don't need the floating window?" (the floating UFD the call
// monitor opens after its Minimize has been clicked 4 times, Teams 26304:
// floating-ufd-app 211532, alertType CallMonitorHideOnMinimizeSuggestion):
// a warning alert in its own top-most window, centred on the work area 70
// down from its top; the Stack glyph, the title, "You can stop it from
// appearing when you minimize the meeting window. Turn it back on anytime
// in More > Settings > Accessibility.", the primary [Hide window]
// (focused; no glyph: Teams passes StackOff with the action, but its UFD
// renderer draws only an action's text) and Close. Hide window turns on
// "Hide Call Monitor when minimizing meeting window". It goes when
// dismissed, acted on, or when the call monitor goes (the meeting window
// shown again, the call over).
Window {
    id: sw
    // A call's window goes on as it is when the account changes: its popups
    // stay (ost_close_popups_for_account, Codex on #976).
    readonly property bool keepsAccount: true
    signal hideWindow()
    // (It takes focus, as Teams' does, so it works from the keyboard:
    // Hide window focused, Tab to Close, Escape dismisses.)
    flags: Qt.Window | Qt.FramelessWindowHint | Qt.WindowStaysOnTopHint
    color: "transparent"
    title: qsTr("Don't need the floating window?") + " | OST"
    // The window is the alert (Teams 26334's: 280 wide, 136 high with this
    // text, testpc1 2026-12-26), with no margin for a shadow.
    width: Math.ceil(card.width); height: Math.ceil(card.height)
    // Teams' floating UFD: centred, 70 down from the work area's top.
    readonly property int topGap: 70
    readonly property var scr: sw.screen
    readonly property var workArea: WorkArea.monitorWorkArea(sw.windowTool, sw.scr)
    x: sw.workArea.x + Math.round((sw.workArea.width - width) / 2)
    y: sw.workArea.y + topGap
    property bool layered: false
    // The window's layer-shell handle (OST's WindowTool, made here so the
    // window needs no import of the app's module).
    property var windowTool: null
    Component.onCompleted: {
        sw.windowTool = Qt.createQmlObject("import com.ost.desktop\nWindowTool {}", sw.contentItem, "CallMonitorSuggestionTool")
        sw.layered = sw.windowTool.layerPrepare("ost-call-monitor-suggestion", 3)
    }
    // Anchored to the top (1) only: the compositor centres it across.
    onVisibleChanged: if (visible) {
        if (sw.layered) sw.windowTool.layerPlace(1, 0, topGap, 0, 0)
        sw.requestActivate()
        card.focusAction()
    }

    CallAlert {
        id: card
        floatingLayout: true
        icon: "stack-20"
        title: qsTr("Don't need the floating window?")
        text: qsTr("You can stop it from appearing when you minimize the meeting window. Turn it back on anytime in More > Settings > Accessibility.")
        actionText: qsTr("Hide window")
        actionPrimary: true
        onDismissed: sw.close()
        onAction: { sw.hideWindow(); sw.close() }
    }
    function cardForTest() { return card }
}
