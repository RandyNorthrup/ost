// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick

// A pressed reaction button's underline (measured: 14 x 2, centred, 27
// down, BrandForeground2).
Rectangle {
    id: root
    /// The window's theme, typed: read it as root.th.<token> (TASK-0666).
    readonly property Theme th: theme
    x: 9; y: 27; width: 14; height: 2; radius: 1
    color: root.th.brandForeground2
}
