// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A tag's Chat with group (TagsView.qml, TASK-0963): New chat opens with
// the tag's people once they are fetched, for that one pick only. A fetch
// that failed, or another team's tags shown meanwhile, ends it: the next
// fetch of the same tag's people is the tag page's. The answers are
// ChatBackend's channelActionResult, as channel_action_outcome makes them
// (each names its tag, failed or not, and has its own seq).
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 1000
    height: 700

    Ost.Theme { id: theme }
    Backend { id: backend; userMri: "8:orgid:me" }
    ChatBackend { id: chatBackend }
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend }

    readonly property string sales: "19:sales@thread.tacv2"
    readonly property string plans: "19:plans@thread.tacv2"
    property var chats: []
    property int seq: 0

    TestCase {
        name: "TagsViewChat"
        when: windowShown

        function view() {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/TagsView.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const v = createTemporaryObject(c, root, { width: 900, height: 600, teamId: "team-1", teamThread: root.sales, owner: true })
            verify(v)
            v.chatWithGroup.connect(people => { root.chats = root.chats.concat([people.map(p => p.name).join(",")]) })
            answer(root.sales, "tags-load", { tags: [tag("t1", "Leads"), tag("t2", "Desk")], deleted: [], only_owners: false })
            compare(v.mine.length, 2)
            return v
        }
        function tag(id, name) { return { id: id, name: name, mine: true, count: 2, member_ids: [], description: "", source: "" } }
        // An action's answer; no data: it failed (`tag`: the one asked for).
        function answer(channel, op, data, tag) {
            const r = { op: op, channel: channel, ok: !!data, seq: root.seq++ }
            if (data) r.data = data; else r.error = "HTTP 500"
            if (op === "tag-members") r.tag = data ? data.tag : tag
            chatBackend.channelActionResult = JSON.stringify(r)
        }
        function failMembers(channel, tag) { answer(channel, "tag-members", null, tag) }
        function people(id, names) { return { tag: id, people: [{ mri: "8:orgid:me", name: "Me" }].concat(names.map(n => ({ mri: "8:orgid:" + n.toLowerCase(), name: n }))) } }
        // ··· ▸ Chat with group on `t`.
        function chatWith(v, t) {
            const menu = v.rowMenuForTest()
            menu.tag = t
            menu.picked(menu.items.findIndex(i => i.key === "chat"))
        }
        function shown(v) { return v.people.map(p => p.name) }

        function init() { root.chats = []; chatBackend.channelActionResult = "" }

        function test_chat_with_group_opens_with_the_tags_people() {
            const v = view()
            chatWith(v, v.mine[0])
            answer(root.sales, "tag-members", people("t1", ["Ana", "Bo"]))
            compare(root.chats, ["Ana,Bo"])
            // The tag's page afterwards opens no other.
            v.show(v.mine[0])
            answer(root.sales, "tag-members", people("t1", ["Ana", "Bo"]))
            compare(root.chats, ["Ana,Bo"])
            compare(shown(v), ["Me", "Ana", "Bo"])
        }
        // The task's case.
        function test_after_a_failed_fetch_the_tags_page_opens_no_chat() {
            const v = view()
            chatWith(v, v.mine[0])
            failMembers(root.sales, "t1")
            v.show(v.mine[0])
            answer(root.sales, "tag-members", people("t1", ["Ana", "Bo"]))
            compare(root.chats, [], "no chat you didn't ask for")
            compare(shown(v), ["Me", "Ana", "Bo"])
            verify(v.peopleLoaded)
        }
        function test_another_fetchs_failure_leaves_it_waiting() {
            const v = view()
            chatWith(v, v.mine[0])
            v.show(v.mine[1])
            failMembers(root.sales, "t2")
            failMembers(root.plans, "t1")
            answer(root.sales, "tags-load", null)
            answer(root.sales, "tag-members", people("t1", ["Ana"]))
            compare(root.chats, ["Ana"])
        }
        // Left for another team before the answer, which then isn't heard.
        function test_back_from_another_team_the_tags_page_opens_no_chat() {
            const v = view()
            chatWith(v, v.mine[0])
            v.teamThread = root.plans
            answer(root.sales, "tag-members", people("t1", ["Ana", "Bo"]))
            v.teamThread = root.sales
            v.show(tag("t1", "Leads"))
            answer(root.sales, "tag-members", people("t1", ["Ana", "Bo"]))
            compare(root.chats, [])
            compare(shown(v), ["Me", "Ana", "Bo"])
        }
        // The tag's page opened before the chat's people came: the chat you
        // asked for still opens, as in Teams, and the page gets its own.
        function test_the_tags_page_opened_meanwhile_gets_its_own_answer() {
            const v = view()
            chatWith(v, v.mine[0])
            v.show(v.mine[0])
            answer(root.sales, "tag-members", people("t1", ["Ana", "Bo"]))
            compare(root.chats, ["Ana,Bo"])
            answer(root.sales, "tag-members", people("t1", ["Ana", "Bo"]))
            compare(root.chats, ["Ana,Bo"])
            compare(shown(v), ["Me", "Ana", "Bo"])
        }
    }
}
