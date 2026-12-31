// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtQuick.Controls.Basic

// "Failed to post in 2 channels." on the name line of your post for several
// channels that didn't reach each of them, or "Failed to edit to ..." when
// its edit didn't (MessageHost.missedChannels says which; TASK-1335). As
// Teams 26334's code has it, not seen in Teams: where a refused delete says
// so (DeleteFailedNotice), small, RedForeground3; hovering it lists those
// channels under "Failed to post in" (Teams: a popover, by team).
Text {
    id: line
    required property Theme th
    /// MessageHost.missedChannels(post): null when there's nothing to say.
    property var missed: null
    /// Those channels' names (MessageHost.missedChannelNames).
    property var names: []
    visible: !!missed
    textFormat: Text.PlainText
    text: !missed ? "" : missed.edit ? qsTr("Failed to edit to %n channels.", "channels:kas610c6p_mf", missed.channels.length)
        : qsTr("Failed to post in %n channels.", "channels:k2e67mdnr_mf", missed.channels.length)
    font.family: th.font; font.pixelSize: th.small
    color: th.redForeground3
    HoverHandler { id: hover }
    ToolTip.visible: hover.hovered && line.names.length > 0
    ToolTip.delay: 500
    ToolTip.text: [qsTr("Failed to post in", "channels:k1qk9u8d3")].concat(line.names).join("\n")
    Accessible.role: Accessible.StaticText
    Accessible.name: [text].concat(names).join(" ")
}
