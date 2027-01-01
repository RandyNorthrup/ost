// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick

// The keyboard's focus ring around its parent while that has the active
// focus (TASK-1095; its own file since TASK-0857.03, as FormButton's). A 2 px line
// in the theme's text colour, 2 px outside; `radius` follows the control
// (6 by default, 18 for a round one).
Rectangle {
    /// The theme, from the control's file (its typed `th`): no context
    /// lookup here, and a use without it is an error, not a colourless ring.
    required property Theme th
    anchors.fill: parent
    anchors.margins: -2
    radius: 6
    color: "transparent"
    border.width: 2
    border.color: th.text
    visible: !!parent && parent.activeFocus
}
