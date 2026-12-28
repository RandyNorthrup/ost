// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick

// "Failed to delete." on the name line of a channel's post or reply whose
// delete was refused (MessageHost.deleteFailed says which), after the time
// and before "Edited" (TASK-1166). As Teams 26334's code has it: the first
// of the header row's status bar, small, RedForeground3, no icon (70380,
// the failure state Delete, messaging:message_failure_delete). A chat's
// message has its own "Delete failed" (Conversation.qml).
Text {
    required property Theme th
    textFormat: Text.PlainText
    text: qsTr("Failed to delete.", "messaging:k3x3j17o6")
    font.family: th.font; font.pixelSize: th.small
    color: th.redForeground3
}
