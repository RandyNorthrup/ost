// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick

// The line along the lower edge of a text field's box while the field has the
// focus, 2 px in the brand colour, red when what is typed is refused
// (FieldLine and FieldLines, TASK-1419).
Rectangle {
    required property Theme th
    required property Item field
    required property Item box
    property bool bad: false
    parent: box ? box : field
    visible: !!box && field.activeFocus
    x: 1; y: parent.height - 2
    width: parent.width - 2; height: 2
    color: bad ? th.danger : th.brand
}
