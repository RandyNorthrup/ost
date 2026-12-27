// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import "popup_press.mjs" as Press

// In a popup's background: no press in the popup reaches what lies beneath it
// (TASK-1288). FluentSurface and PopupStart have it in them; another
// background gets one of its own.
Item {
    id: root
    /// The popup's own item (this is in the popup's background).
    readonly property Item popup: Press.popupOf(root.parent)
    anchors.fill: parent
    // (One that closes in its own click never hears of the press's end.)
    onVisibleChanged: if (!visible) Press.release()
    // The popup's own buttons, fields and lists come before this. What is left
    // of a press is taken here, for good: nothing beneath can tap with it.
    TapHandler { acceptedButtons: Qt.AllButtons; gesturePolicy: TapHandler.ReleaseWithinBounds }
    // Told of every press in the popup, also of one a button or a list took,
    // and allowed to take none: the page's drags leave it alone. (No
    // PointHandler above the content: on Qt 6.10 a finger that scrolls a list
    // beneath one taps a row as well.)
    DragHandler {
        target: null
        acceptedButtons: Qt.AllButtons
        grabPermissions: PointerHandler.ApprovesTakeOverByAnything
        // (OverrideGrabPassive comes while the press is still handed out.)
        onGrabChanged: transition => {
            if (transition === PointerDevice.GrabPassive) Press.press(root.popup)
            else if (transition === PointerDevice.UngrabPassive || transition === PointerDevice.CancelGrabPassive) Press.release()
        }
    }
}
