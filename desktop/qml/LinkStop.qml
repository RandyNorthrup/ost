// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import "key_press.mjs" as KeyPress

// The one link in a text, by keyboard (TASK-1419): put in that Text, it is a
// Tab stop with the focus ring around the text, and Enter is
// `followed`. The mouse still clicks the link itself.
Item {
    id: stop
    required property Theme th
    signal followed()
    /// The link's words, for a screen reader.
    property string label
    anchors.fill: parent
    activeFocusOnTab: true
    Keys.onReturnPressed: e => { if (KeyPress.acts(e)) stop.followed() }
    Keys.onEnterPressed: e => { if (KeyPress.acts(e)) stop.followed() }
    FocusRing { th: stop.th; radius: 4 }
    Accessible.role: Accessible.Link
    Accessible.name: stop.label
    Accessible.focusable: true
    Accessible.onPressAction: stop.followed()
}
