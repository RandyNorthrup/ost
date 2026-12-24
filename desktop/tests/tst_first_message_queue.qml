// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import "../qml" as Ost

// A New chat form's messages for a chat, sent in order from its box
// (FirstMessageQueue.qml, Main.qml's queue). One refused at Send comes back
// (its refusal arrives inside the send's own call, as Conversation's
// firstMessageRefused does) with exactly those after it, once each: to the
// form, or into the chat's box when no form wrote them. The queue is empty
// after, and nothing more goes. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top

    // The chat's box: sends what isn't refused; a refused one is said at
    // once, inside the call.
    QtObject {
        id: box
        property string chatId: "19:queue@unq.gbl.spaces"
        property var refuse: []
        property var sent: []
        property var kept: []
        property bool waiting: false
        function go(p) {
            if (box.waiting) return false
            if (box.refuse.indexOf(p.text) >= 0) { queue.refused(p, "This message is too long."); return true }
            box.sent = box.sent.concat([p.text])
            return true
        }
        function adoptAndSend(p) { return box.go(p) }
        function sendKept(p) { return box.go(p) }
        function keepRefused(m) { box.kept = box.kept.concat([m.text]) }
    }
    Ost.FirstMessageQueue { id: queue; conversation: box; interval: 50 }
    SignalSpy { id: backSpy; target: queue; signalName: "givenBack" }
    SignalSpy { id: whySpy; target: queue; signalName: "refusedWhy" }

    TestCase {
        name: "FirstMessageQueue"
        function init() {
            queue.stop(); queue.queues = Object.create(null); queue.from = Object.create(null)
            box.refuse = []; box.sent = []; box.kept = []; box.waiting = false
            backSpy.clear(); whySpy.clear()
        }
        function m(text) { return { text: text, html: "", media: [], importance: "", files: [], cloud: [], clip: null } }
        function back() { compare(backSpy.count, 1, "given back once"); return JSON.parse(backSpy.signalArguments[0][2]).map(x => x.text) }
        function settled() {
            wait(400)
            compare(Object.keys(queue.queues).length, 0, "the queue is empty")
        }

        function test_the_second_refused_comes_back_with_the_third_once_each() {
            box.refuse = ["two"]
            queue.add([m("one"), m("two"), m("three")], ["8:orgid:t2"], "")
            tryVerify(() => backSpy.count > 0, 2000)
            settled()
            compare(JSON.stringify(back()), JSON.stringify(["two", "three"]))
            compare(JSON.stringify(box.sent), JSON.stringify(["one"]), "nothing more went")
            compare(whySpy.count, 1)
        }
        function test_with_no_form_they_stay_in_the_box_once_each() {
            box.refuse = ["two"]
            queue.add([m("one"), m("two"), m("three")], [], "")
            tryVerify(() => box.kept.length > 0, 2000)
            settled()
            compare(backSpy.count, 0)
            // (Each put in front of what the box holds: the last first.)
            compare(JSON.stringify(box.kept), JSON.stringify(["three", "two"]))
            compare(JSON.stringify(box.sent), JSON.stringify(["one"]), "nothing more went")
        }
        function test_the_first_refused_at_once_comes_back_with_all_after_it() {
            box.refuse = ["one"]
            queue.add([m("one"), m("two"), m("three")], ["8:orgid:t2"], "")
            settled()
            compare(JSON.stringify(back()), JSON.stringify(["one", "two", "three"]))
            compare(box.sent.length, 0, "nothing went")
        }
        function test_a_message_waits_while_the_box_says_no_then_goes_in_order() {
            box.waiting = true
            queue.add([m("one"), m("two")], ["8:orgid:t2"], "")
            wait(300)
            compare(box.sent.length, 0)
            box.waiting = false
            tryVerify(() => box.sent.length === 2, 2000)
            compare(JSON.stringify(box.sent), JSON.stringify(["one", "two"]))
            settled()
        }
    }
}
