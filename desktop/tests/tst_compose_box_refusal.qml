// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A compose box asks the backend's check (ChatBackend::send_refusal) before
// it lets go of anything (0.6.2): Teams' checks before Send (preSendCheck,
// trySubmit) and a reply's send (sendAsReply: thread panes, a post's reply
// boxes, the activity feed's thread) keep the box whole on a refusal, with
// why in its banner. The fake backend (`chatBackend`, the name the box
// uses) refuses with `refuse` and records every call. Offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 800; height: 600
    // The box reads its backends through the Backends registry (TASK-0846):
    // its members are these stand-ins.
    Component.onCompleted: { Backends.chat = chatBackend }

    Ost.Theme { id: theme }
    QtObject {
        id: chatBackend
        property string refuse: ""
        property var calls: []
        property var asked: []
        function rec(name, args) { calls = calls.concat([[name].concat(Array.from(args))]) }
        function sendRefusal(kind, body, media, quote, schedule, clip) { asked = asked.concat([[kind, body, media, quote, schedule, clip]]); return refuse }
        function editorClose() {}
        function editorSetText() {}
        function setNextUrlPreview() { rec("setNextUrlPreview", arguments) }
        function setNextAppCard() { rec("setNextAppCard", arguments) }
        function setNextLoop() { rec("setNextLoop", arguments) }
        function setNextImportance() { rec("setNextImportance", arguments) }
        function setNextSchedule() { rec("setNextSchedule", arguments) }
        function sendThreadReply() { rec("sendThreadReply", arguments) }
        function sendThreadFilesHtml() { rec("sendThreadFilesHtml", arguments) }
        function sendThreadClip() { rec("sendThreadClip", arguments) }
    }
    Ost.ComposeBox {
        id: box
        width: 600
        property int submits: 0
        onSubmit: submits += 1
    }
    readonly property string tooLarge: "Message is too large to send."
    readonly property string past: "This message was scheduled for a time in the past."
    readonly property var quote: ({ message_id: "1797900000001", sender_mri: "8:orgid:a", sender_name: "Ay", preview: "quoted" })
    readonly property string channel: "19:0123456789abcdef0123456789abcdef@thread.tacv2"

    TestCase {
        name: "ComposeBoxRefusal"
        when: windowShown
        function init() {
            chatBackend.refuse = ""; chatBackend.calls = []; chatBackend.asked = []
            box.clear(); box.videoClip = null; box.quote = null; box.importance = ""; box.scheduleAt = 0; box.sendPlan = null; box.submits = 0; box.bannerText = ""
            box.setDraftState({ text: "my reply" })
        }
        function kept(at) {
            compare(box.plainText(), "my reply")
            compare(box.quote, root.quote)
            compare(box.importance, "urgent")
            compare(box.scheduleAt, at)
        }

        function test_a_refused_reply_keeps_the_box_whole() {
            const at = Date.now() - 1000
            box.quote = root.quote; box.importance = "urgent"; box.scheduleAt = at
            chatBackend.refuse = root.past
            compare(box.sendAsReply(root.channel, "1797900000000", [], false), false)
            compare(chatBackend.calls, [])
            kept(at)
            compare(box.bannerText, root.past)
            // Asked as a reply, with its HTML and its time.
            compare(chatBackend.asked.length, 1)
            compare(chatBackend.asked[0][0], "reply")
            compare(chatBackend.asked[0][1], box.formattedText())
            compare(chatBackend.asked[0][4], String(Math.round(at)))
        }
        function test_an_allowed_reply_goes_and_the_box_empties() {
            compare(box.sendAsReply(root.channel, "1797900000000", [], false), true)
            const r = chatBackend.calls.find(c => c[0] === "sendThreadReply")
            verify(!!r)
            compare(r[1], root.channel)
            compare(box.plainText(), "")
        }
        // A reply with files can't take a schedule (its files would go at
        // once): Send says so before anything goes, with a clip too, and
        // the box keeps it all (0.6.4 sent it at once, without a word).
        function test_a_scheduled_reply_with_files_is_refused_and_kept() {
            const at = Date.now() + 3600000
            const clip = { id: "0-wus-d10-0123", url: "https://us-api.asm.skype.com/v1/objects/0-wus-d10-0123/views/video", duration: 3000, width: 1280, height: 720 }
            for (const c of [null, clip]) {
                init()
                box.videoClip = c
                box.quote = root.quote; box.importance = "urgent"; box.scheduleAt = at
                compare(box.sendAsReply(root.channel, "1797900000000", ["/tmp/a.txt"], false), false)
                compare(chatBackend.calls, [])
                compare(chatBackend.asked, [])
                kept(at)
                compare(box.videoClip, c)
                compare(box.bannerText, "Files can't go with a scheduled message yet. Remove the files or the schedule, then send.")
            }
            box.videoClip = null
            // Without files it goes at its time.
            init()
            box.scheduleAt = at
            compare(box.sendAsReply(root.channel, "1797900000000", [], false), true)
            compare(chatBackend.asked[0][4], String(Math.round(at)))
            compare(chatBackend.calls.find(c => c[0] === "setNextSchedule"), ["setNextSchedule", String(Math.round(at))])
            // Without the schedule the files go.
            init()
            compare(box.sendAsReply(root.channel, "1797900000000", ["/tmp/a.txt"], false), true)
            verify(chatBackend.calls.some(c => c[0] === "sendThreadFilesHtml"))
        }
        // A box that can't schedule (a chat in its own window) still shows
        // a schedule it was given (from the chat's draft) and lets you
        // clear it: Send would refuse it.
        function test_a_schedule_where_scheduling_isnt_offered_can_be_cleared() {
            compare(box.scheduleAllowed, false)
            // (Room on the left for the popup, which opens left of the row.)
            box.width = 400; box.x = 400
            box.scheduleAt = Date.now() + 3600000
            const row = box.scheduleRowForTest()
            verify(row.visible, "the schedule row shows")
            mouseClick(row)
            tryVerify(() => !!box.cancelScheduleForTest() && box.cancelScheduleForTest().visible, 2000, "the popup offers Cancel scheduled time")
            const cancel = box.cancelScheduleForTest()
            mouseClick(cancel)
            compare(box.scheduleAt, 0)
            box.x = 0; box.width = 600
        }
        // Teams' checks before Send: the backend's answer, in their place.
        function test_send_is_held_with_the_backends_reason() {
            const at = Date.now() + 3600000
            box.quote = root.quote; box.importance = "urgent"; box.scheduleAt = at
            chatBackend.refuse = root.tooLarge
            compare(box.preSendCheck(), root.tooLarge)
            box.trySubmit()
            compare(box.submits, 0)
            compare(box.bannerText, root.tooLarge)
            kept(at)
            chatBackend.refuse = ""
            compare(box.preSendCheck(), "")
            box.trySubmit()
            compare(box.submits, 1)
        }
        // A box whose owner sends otherwise (a channel's new post, a chat's
        // box) is checked as that send.
        function test_the_owners_plan_is_what_is_checked() {
            box.sendPlan = () => ({ kind: "post", body: "<p>post</p>", media: [], quote: null, scheduleAt: 0 })
            box.preSendCheck()
            compare(chatBackend.asked, [["post", "<p>post</p>", "[]", "", "", ""]])
        }
        // A reply with a stored clip: its card counts.
        function test_a_replys_clip_goes_to_the_check() {
            const c = { id: "0-wus-d10-0123", url: "https://us-api.asm.skype.com/v1/objects/0-wus-d10-0123/views/video", duration: 3000, width: 1280, height: 720 }
            box.videoClip = c
            chatBackend.refuse = root.tooLarge
            compare(box.sendAsReply(root.channel, "1797900000000", [], false), false)
            compare(chatBackend.asked[0][5], JSON.stringify(c))
            compare(box.videoClip, c)
            compare(chatBackend.calls, [])
            box.videoClip = null
        }
    }
}
