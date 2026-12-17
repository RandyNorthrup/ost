// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick

// When the open chat asks the service for its suggested replies (TASK-0879).
// Cortana writes them to the conversation a moment after a message lands,
// and the chat service pushes the conversation update: Teams shows them
// from the push and reads nothing. OST asks (`ask()`) only shortly after a
// new message from someone else (its id), up to three times, and not once
// the push has brought that message's set; never for an edit, a delete or
// a reaction (the newest message changed, not which one it is).
Item {
    id: root
    // The chat's newest message ({id, mine}), and the set shown ({target}).
    property var newestMessage: null
    property var smartReplies: null
    // Not in a channel.
    property bool asking: true
    // The waits before the first ask and between the next ones.
    property int firstWait: 2500
    property int nextWait: 5000
    // The message last asked about.
    property string askedFor: ""
    // A chat just opened: the first newest message its timeline shows was
    // asked about with the opening (not a new one).
    property bool opening: false
    signal ask()
    // A chat opened (asked for on opening).
    function reset() {
        retry.stop()
        root.askedFor = ""
        root.opening = true
    }
    onNewestMessageChanged: {
        const m = root.newestMessage
        if (m && root.opening) {
            root.opening = false
            root.askedFor = m.id
            return
        }
        if (!root.asking || !m || m.mine || m.id === root.askedFor)
            return
        root.askedFor = m.id
        retry.count = 0
        retry.restart()
    }
    Timer {
        id: retry
        property int count: 0
        interval: count === 0 ? root.firstWait : root.nextWait
        onTriggered: {
            // (The push brought this message's set already.)
            if (root.smartReplies && root.newestMessage && root.smartReplies.target === root.newestMessage.id)
                return
            root.ask()
            if (++retry.count < 3)
                retry.restart()
        }
    }
}
