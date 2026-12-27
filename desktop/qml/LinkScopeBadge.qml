// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick

// The round badge that says who a sharing link works for (OneDrive's share
// dialog): 0 anyone, 1 the organisation, 2 people you choose, 3 people with
// access already, 4 the people of a chat.
Rectangle {
    id: root
    required property Theme th
    property int scope: 0
    property int size: 24
    width: size; height: size; radius: size / 2
    readonly property var look: [["#F1F6F1", "#0B6A0B", "globe-20"], ["#F0F5F8", "#004E8C", "briefcase-20"], ["#F2F2F2", "#393939", "person-add-20"], ["#F4EFEB", "#8E562E", "person-20"], ["#F6F6FA", "#6365A8", "chat-20"]][scope]
    color: look[0]; border.width: 0.67; border.color: look[1]
    FluentIcon { anchors.centerIn: parent; name: root.look[2]; size: Math.round(root.size * 0.58); color: root.th.onFill(root, root.look[1]) }
}
