// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import "../qml" as Ost

// A chat rename that wasn't saved (TASK-1013): ChatBackend puts the old
// name back in the header and says renameFailed(typed, why); the rename box
// opens again with the name typed, saying why, for the person to save
// again. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 1000
    height: 700

    QtObject {
        id: chatBackend
        property string currentChatId: "19:group@thread.v2"
        property var renamed: []
        function renameChat(t) { renamed = renamed.concat([t]) }
        signal renameFailed(string typed, string why)
    }
    Ost.Conversation { id: pane; anchors.fill: parent }

    TestCase {
        name: "RenameFailed"
        when: windowShown

        function test_a_rename_not_saved_opens_the_box_again_with_the_name_typed() {
            compare(pane.renameBoxForTest().open, false)
            chatBackend.renameFailed("Project night", "Couldn't rename the chat: The service is busy (too many requests)")
            const box = pane.renameBoxForTest()
            compare(box.open, true)
            compare(box.text, "Project night")
            compare(box.notice, "Couldn't rename the chat: The service is busy (too many requests)")
        }
    }
}
