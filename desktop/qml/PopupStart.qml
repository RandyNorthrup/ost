// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import "popup_start.mjs" as Start

// In a modal popup's background that isn't a FluentSurface (which does this
// itself): the popup starts at its first place each time it opens, not where
// the keyboard was when it closed.
Item {
    id: root
    property var popupStart: null
    onVisibleChanged: Start.follow(root.parent, root)
    /// (Its press is its own as well: popup_press.mjs.)
    PopupShield { parent: root.parent }
}
