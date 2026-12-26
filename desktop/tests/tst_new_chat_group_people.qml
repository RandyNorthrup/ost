// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A group or a tag picked in New chat's To: line (NewChat.qml, TASK-0959):
// its people join the form that asked for them, and no other: not a form
// started over since, nor one that shows a refused message's people, nor
// from a group picked in Add members. The answers are ChatBackend's
// channelActionResult, as its channel_action_outcome makes them. (Mri, a
// singleton this folder import doesn't load as one, warns where NewChat
// asks it.) Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 900
    height: 700

    // What NewChat.qml reads from Main.qml's context.
    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: "{}" }) }
    ChatBackend { id: chatBackend; teamsJson: JSON.stringify([{ id: "team-1", thread_id: "19:team@thread.tacv2", name: "OST Test Team" }]) }
    SettingsBackend { id: settingsBackend }
    FilesBackend { id: filesBackend }
    AppHostBackend { id: appHostBackend }
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend; Backends.settings = settingsBackend; Backends.files = filesBackend; Backends.appHost = appHostBackend }

    readonly property var sales: ({ kind: "dl", id: "group-sales", name: "Sales" })
    readonly property var design: ({ kind: "dl", id: "group-design", name: "Design" })
    readonly property var onCall: ({ kind: "tag", id: "tag-oncall", team: "19:team@thread.tacv2", name: "On call" })
    readonly property var leads: ({ kind: "tag", id: "tag-leads", team: "19:team@thread.tacv2", name: "Leads" })

    TestCase {
        name: "NewChatGroupPeople"
        when: windowShown

        function form() {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/NewChat.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const f = createTemporaryObject(c, top, { width: 900, height: 700 })
            verify(f)
            f.reset()
            chatBackend.mockCalls = []
            return f
        }
        // The answer to channelAction(op, …, channel, id) with these people.
        function answer(op, channel, id, names) {
            const data = { people: names.map(n => ({ mri: "8:orgid:" + n.toLowerCase(), name: n, mail: "" })) }
            data[op === "tag-members" ? "tag" : "group"] = id
            chatBackend.channelActionResult = JSON.stringify({ op: op, channel: channel, ok: true, data: data })
        }
        function answerGroup(id, names) { answer("group-people", "", id, names) }
        function answerTag(id, names) { answer("tag-members", "19:team@thread.tacv2", id, names) }
        function to(f) { return f.picked.map(p => p.name) }

        function init() { chatBackend.channelActionResult = "" }

        function test_a_groups_people_join_the_form_that_asked() {
            const f = form()
            f.pick(top.sales)
            compare(chatBackend.mockCalls.filter(c => c[0] === "channelAction"), [["channelAction", "group-people", "", "", "group-sales"]])
            answerGroup("group-sales", ["Ana", "Bo"])
            compare(to(f), ["Ana", "Bo"])
        }
        function test_a_tags_people_join_the_form_that_asked() {
            const f = form()
            f.pick(top.onCall)
            compare(chatBackend.mockCalls.filter(c => c[0] === "channelAction"), [["channelAction", "tag-members", "team-1", "19:team@thread.tacv2", "tag-oncall"]])
            answerTag("tag-oncall", ["Cy"])
            compare(to(f), ["Cy"])
        }
        // Started over (New chat again, a new-chat link) before the answer.
        function test_a_late_group_does_not_join_a_form_started_over() {
            const f = form()
            f.pick(top.sales)
            f.reset()
            answerGroup("group-sales", ["Ana", "Bo"])
            compare(to(f), [])
        }
        function test_a_late_tag_does_not_join_a_form_started_over() {
            const f = form()
            f.pick(top.onCall)
            f.reset()
            answerTag("tag-oncall", ["Cy"])
            compare(to(f), [])
        }
        // The form filled with a refused message's people: Retry would send
        // it to the late group's too.
        function test_a_late_group_does_not_join_a_refused_messages_people() {
            const f = form()
            f.pick(top.sales)
            f.showRefused([{ id: "dee", name: "Dee", mail: "" }], "", JSON.stringify({ text: "Hello" }))
            answerGroup("group-sales", ["Ana", "Bo"])
            compare(to(f), ["Dee"])
        }
        // Add members to a team (AddMembersDialog.qml) asks the same way.
        function test_a_group_asked_for_elsewhere_does_not_join() {
            const f = form()
            answer("group-people", "19:team@thread.tacv2", "group-design", ["Ed"])
            compare(to(f), [])
            // Nor in the place of this form's own, still on its way.
            f.pick(top.sales)
            answer("group-people", "19:team@thread.tacv2", "group-design", ["Ed", "Flo"])
            compare(to(f), [])
            answerGroup("group-sales", ["Ana"])
            compare(to(f), ["Ana"])
        }
        // Several picked before the first answers: each one's people join,
        // in whatever order they come.
        function test_several_on_their_way_all_join() {
            const f = form()
            f.pick(top.sales); f.pick(top.onCall); f.pick(top.design); f.pick(top.leads)
            answerTag("tag-leads", ["Gus"])
            answerGroup("group-design", ["Ed"])
            answerTag("tag-oncall", ["Cy"])
            answerGroup("group-sales", ["Ana"])
            compare(to(f), ["Gus", "Ed", "Cy", "Ana"])
        }
    }
}
