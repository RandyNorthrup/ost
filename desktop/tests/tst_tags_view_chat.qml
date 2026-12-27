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
// (each names its tag and its request, failed or not, and has its own seq).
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
        // An action's answer as channel_action_outcome makes it; no data: it failed.
        function answer(channel, op, data, more) {
            const r = Object.assign({ op: op, channel: channel, ok: !!data, seq: root.seq++ }, more || {})
            if (data) r.data = data; else r.error = "HTTP 500"
            chatBackend.channelActionResult = JSON.stringify(r)
        }
        // What was asked last (channelAction's arg), and its answers: they name
        // the tag, and the request when the arg did ({tag, req}).
        function asked() { const c = chatBackend.mockRec.calls.filter(c => c[0] === "channelAction" && c[1] === "tag-members"); return c[c.length - 1][4] }
        function named(arg) { return arg[0] === "{" ? JSON.parse(arg) : { tag: arg } }
        function read(arg, names, channel) {
            const n = named(arg)
            answer(channel || root.sales, "tag-members", { tag: n.tag, people: [{ mri: "8:orgid:me", name: "Me" }].concat(names.map(x => ({ mri: "8:orgid:" + x.toLowerCase(), name: x }))) }, n)
        }
        function fail(arg, channel) { answer(channel || root.sales, "tag-members", null, named(arg)) }
        // ··· ▸ Chat with group on `t`.
        function chatWith(v, t) {
            const menu = v.rowMenuForTest()
            menu.tag = t
            menu.picked(menu.items.findIndex(i => i.key === "chat"))
            return asked()
        }
        // The page of `t`.
        function page(v, t) { v.show(t); return asked() }
        function shown(v) { return v.people.map(p => p.name) }

        function init() { root.chats = []; chatBackend.channelActionResult = "" }

        function test_chat_with_group_opens_with_the_tags_people() {
            const v = view()
            read(chatWith(v, v.mine[0]), ["Ana", "Bo"])
            compare(root.chats, ["Ana,Bo"])
            // The tag's page afterwards opens no other.
            read(page(v, v.mine[0]), ["Ana", "Bo"])
            compare(root.chats, ["Ana,Bo"])
            compare(shown(v), ["Me", "Ana", "Bo"])
        }
        // The task's case.
        function test_after_a_failed_fetch_the_tags_page_opens_no_chat() {
            const v = view()
            fail(chatWith(v, v.mine[0]))
            read(page(v, v.mine[0]), ["Ana", "Bo"])
            compare(root.chats, [], "no chat you didn't ask for")
            compare(shown(v), ["Me", "Ana", "Bo"])
            verify(v.peopleLoaded)
        }
        function test_another_fetchs_failure_leaves_it_waiting() {
            const v = view()
            const chat = chatWith(v, v.mine[0])
            fail(page(v, v.mine[1]))
            fail(chat, root.plans)
            answer(root.sales, "tags-load", null)
            read(chat, ["Ana"])
            compare(root.chats, ["Ana"])
        }
        // The same tag's page asked meanwhile, and its fetch failed (Codex on #1098).
        function test_the_same_tags_page_failing_leaves_it_waiting() {
            const v = view()
            const chat = chatWith(v, v.mine[0])
            fail(page(v, v.mine[0]))
            read(chat, ["Ana", "Bo"])
            compare(root.chats, ["Ana,Bo"])
        }
        // Chat with group picked again: the second fetch counts, however the first ends.
        function test_picked_again_the_second_fetch_opens_the_chat() {
            const v = view()
            const first = chatWith(v, v.mine[0]), second = chatWith(v, v.mine[0])
            fail(first)
            compare(root.chats, [])
            read(second, ["Ana", "Bo"])
            compare(root.chats, ["Ana,Bo"])
        }
        // Left for another team before the answer: that ends it, though the
        // answer comes when you are back.
        function test_back_from_another_team_the_tags_page_opens_no_chat() {
            const v = view()
            const chat = chatWith(v, v.mine[0])
            v.teamThread = root.plans
            v.teamThread = root.sales
            read(chat, ["Ana", "Bo"])
            compare(root.chats, [])
            read(page(v, tag("t1", "Leads")), ["Ana", "Bo"])
            compare(root.chats, [])
            compare(shown(v), ["Me", "Ana", "Bo"])
        }
        // The tag's page opened before the chat's people came: the chat you
        // asked for still opens, as in Teams, and the page gets its own,
        // whichever comes first.
        function test_the_tags_page_opened_meanwhile_gets_its_own_answer_data() { return [{ tag: "chat first", pageFirst: false }, { tag: "page first", pageFirst: true }] }
        function test_the_tags_page_opened_meanwhile_gets_its_own_answer(row) {
            const v = view()
            const chat = chatWith(v, v.mine[0]), its = page(v, v.mine[0])
            read(row.pageFirst ? its : chat, ["Ana", "Bo"])
            compare(root.chats, row.pageFirst ? [] : ["Ana,Bo"])
            compare(shown(v), row.pageFirst ? ["Me", "Ana", "Bo"] : [])
            read(row.pageFirst ? chat : its, ["Ana", "Bo"])
            compare(root.chats, ["Ana,Bo"])
            compare(shown(v), ["Me", "Ana", "Bo"])
        }
    }
}
