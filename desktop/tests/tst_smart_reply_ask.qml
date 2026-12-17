// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import "../qml" as Ost

// When the open chat asks for its suggested replies (TASK-0879): only after
// a new message from someone else, at most three times, and not once the
// push brought that message's set; never after an edit, a delete or a
// reaction, nor for the chat's own opening. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 10
    height: 10

    Ost.SmartReplyAsk {
        id: asker
        firstWait: 40
        nextWait: 40
    }
    SignalSpy { id: asked; target: asker; signalName: "ask" }

    TestCase {
        name: "SmartReplyAsk"
        when: windowShown

        function init() {
            asker.smartReplies = null
            asker.asking = true
            asker.reset()
            asked.clear()
        }

        function test_an_opened_chats_newest_message_isnt_asked_again() {
            asker.newestMessage = { id: "10", mine: false }
            wait(200)
            compare(asked.count, 0)
        }

        function test_a_new_message_from_someone_else_asks_up_to_three_times() {
            asker.newestMessage = { id: "20", mine: false }
            asker.newestMessage = { id: "21", mine: false }
            tryCompare(asked, "count", 3, 2000)
            wait(200)
            compare(asked.count, 3)
        }

        function test_an_edit_or_a_reaction_asks_nothing() {
            asker.newestMessage = { id: "30", mine: false }
            asker.newestMessage = { id: "31", mine: false }
            tryCompare(asked, "count", 3, 2000)
            asked.clear()
            // The same message, edited or reacted to: a new object, same id.
            asker.newestMessage = { id: "31", mine: false, text: "edited" }
            asker.newestMessage = { id: "31", mine: false, reactions: [{ key: "yes" }] }
            wait(300)
            compare(asked.count, 0)
        }

        function test_the_pushed_set_stops_the_asking() {
            asker.newestMessage = { id: "40", mine: false }
            asker.newestMessage = { id: "41", mine: false }
            asker.smartReplies = { target: "41" }
            wait(300)
            compare(asked.count, 0)
        }

        function test_your_own_message_and_a_channel_ask_nothing() {
            asker.newestMessage = { id: "50", mine: false }
            asker.newestMessage = { id: "51", mine: true }
            wait(200)
            compare(asked.count, 0)
            asker.asking = false
            asker.newestMessage = { id: "52", mine: false }
            wait(200)
            compare(asked.count, 0)
        }
    }
}
