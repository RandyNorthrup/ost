// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtQuick.Controls
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A tag's people that can't be read (TagsView.qml, TASK-1240): Chat with
// group says so in a dialog, the tag's page in its own place with Try
// again, as Teams 26334's code has it. The errors are the text csa_tag_request makes of the
// service's answer (src/api/teams.rs), as ChatBackend passes it on.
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
    readonly property string cantRead: "We can't get the member list right now"
    property int chats: 0
    property int seq: 0

    TestCase {
        name: "TagsViewFailed"
        when: windowShown

        function view() {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/TagsView.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const v = createTemporaryObject(c, root, { width: 900, height: 600, teamId: "team-1", teamThread: root.sales, owner: true })
            verify(v)
            v.chatWithGroup.connect(() => { root.chats++ })
            tags(["Leads", "Desk"])
            compare(v.mine.length, 2)
            return v
        }
        // What the view asked of the backend since forget(): "op tag".
        function calls() { return chatBackend.mockRec.calls.filter(c => c[0] === "channelAction").map(c => ({ op: c[1], arg: c[1] === "tag-members" ? JSON.parse(c[4]) : {} })) }
        function asked() { return calls().map(c => (c.op + " " + (c.arg.tag || "")).trim()) }
        // The number of the last fetch of a tag's people; its answer repeats it.
        function reqOf(tag) { return calls().filter(c => c.arg.tag === tag).pop().arg.req }
        function forget() { chatBackend.mockCalls = [] }
        function told(r) { r.seq = root.seq++; chatBackend.channelActionResult = JSON.stringify(r) }
        function tags(names) { told({ op: "tags-load", channel: root.sales, ok: true, data: { tags: names.map(n => ({ id: n, name: n, mine: true, count: 2, member_ids: [], description: "", source: "" })), deleted: [], only_owners: false } }) }
        function read(tag, names) { told({ op: "tag-members", channel: root.sales, ok: true, tag: tag, req: reqOf(tag), data: { tag: tag, people: names.map(n => ({ mri: "8:orgid:" + n.toLowerCase(), name: n })) } }) }
        function failed(tag, error, req) { told({ op: "tag-members", channel: root.sales, ok: false, tag: tag, req: req || reqOf(tag), error: error }) }
        function chatWith(v, t) {
            const menu = v.rowMenuForTest()
            menu.tag = t
            menu.picked(menu.items.findIndex(i => i.key === "chat"))
        }
        // The visible item under `from` that says `text` to a screen reader or on screen.
        function find(from, text) {
            if (!from || !from.visible) return null
            if (from.text === text || from.Accessible.name === text) return from
            for (const k of from.children) { const f = find(k, text); if (f) return f }
            return null
        }
        function dialog() {
            const o = root.Overlay.overlay
            for (const k of o.children) if (k.visible && find(k, "OK")) return k
            return null
        }
        function press(from, text) {
            const b = find(from, text)
            verify(b, "no " + text)
            mouseClick(b)
        }

        function init() { root.chats = 0; chatBackend.channelActionResult = "" }

        function test_chat_with_group_says_why_data() {
            return [
                { tag: "the service's trouble", error: "Tags: 500 Internal Server Error ", says: "We can't get the member list right now." },
                { tag: "no connection", error: "Couldn't connect", says: "We can't get the member list right now." },
                { tag: "no access", error: "Tags: 403 Forbidden ", says: "We can't get the member list right now." },
                { tag: "deleted meanwhile", error: "Tags: 404 Not Found {\"message\":\"Tag not found for tag: 'Leads'", says: "This tag was deleted since the last time you searched for it." }
            ]
        }
        function test_chat_with_group_says_why(row) {
            const v = view()
            chatWith(v, v.mine[0])
            verify(!dialog())
            failed("Leads", row.error)
            tryVerify(() => !!dialog(), 1000, "a dialog with OK")
            verify(find(dialog(), row.says), row.says)
            compare(root.chats, 0)
            press(dialog(), "OK")
            tryVerify(() => !dialog())
            verify(find(v, "Leads"), "the list is still there")
        }
        // The page of a tag, asked while the chat's fetch runs, fails: that is
        // told on the page only, also when it is the same tag's.
        function test_a_pages_failure_opens_no_dialog_data() { return [{ tag: "Leads", i: 0 }, { tag: "Desk", i: 1 }] }
        function test_a_pages_failure_opens_no_dialog(row) {
            const v = view()
            chatWith(v, v.mine[0])
            const chat = reqOf("Leads")
            v.show(v.mine[row.i])
            failed(row.tag, "Tags: 500 ")
            verify(find(v, root.cantRead))
            wait(50)
            verify(!dialog())
            failed("Leads", "Tags: 500 ", chat)
            tryVerify(() => !!dialog(), 1000, "the chat's own failure")
        }

        function test_the_tags_page_says_why_data() {
            return [
                { tag: "the service's trouble", error: "Tags: 500 Internal Server Error ", says: root.cantRead, again: true },
                { tag: "no connection", error: "Couldn't connect", says: root.cantRead, again: true },
                { tag: "another 404", error: "Tags: 404 Not Found {\"message\":\"The tag 'Leads' was not found or has no members", says: root.cantRead, again: true },
                { tag: "no access", error: "Tags: 403 Forbidden ", says: "You don't have access to these tags. Contact a team owner for help.", again: true },
                { tag: "not found", error: "Tags: 404 Not Found {\"message\":\"Tag not found for tag: 'Leads'", says: "It looks like this tag doesn't exist anymore", again: false },
                { tag: "not found, its other words", error: "Tags: 404 Not Found {\"message\":\"The tag 'Leads' was not found\"}", says: "It looks like this tag doesn't exist anymore", again: false },
                { tag: "deleted", error: "Tags: 404 Not Found {\"message\":\"The tag has been deleted but not purged", says: "It looks like this tag doesn't exist anymore", again: false }
            ]
        }
        function test_the_tags_page_says_why(row) {
            const v = view()
            v.show(v.mine[0])
            verify(find(v, "Members (2)"))
            failed("Leads", row.error)
            verify(find(v, row.says), row.says)
            verify(!find(v, "Members (2)"), "the error is in the page's place")
            verify(!find(v, "Delete tag"))
            verify(!dialog())
            compare(!!find(v, "Try again"), row.again)
        }
        function test_try_again_asks_again_and_shows_the_people() {
            const v = view()
            v.show(v.mine[0])
            failed("Leads", "Tags: 500 ")
            forget()
            press(v, "Try again")
            compare(asked(), ["tag-members Leads"])
            verify(!find(v, root.cantRead))
            read("Leads", ["Ana", "Bo"])
            verify(find(v, "Ana"))
            verify(find(v, "Members (2)"))
        }
        // Back in the list; one that is gone has the list read again.
        function test_all_tags_leaves_the_error_data() {
            return [
                { tag: "the service's trouble", error: "Tags: 500 ", asked: [] },
                { tag: "gone", error: "Tags: 404 Not Found {\"message\":\"Tag not found for tag: 'Leads'", asked: ["tags-load"] }
            ]
        }
        function test_all_tags_leaves_the_error(row) {
            const v = view()
            v.show(v.mine[0])
            failed("Leads", row.error)
            forget()
            press(v, "All tags")
            compare(asked(), row.asked)
            verify(find(v, "Search for tags"))
            // The next tag's page starts without it.
            v.show(v.mine[1])
            verify(find(v, "Members (2)"))
        }
        // A late failure of the tag looked at before isn't this page's.
        function test_another_tags_failure_leaves_the_page() {
            const v = view()
            v.show(v.mine[0])
            v.show(v.mine[1])
            failed("Leads", "Tags: 500 ")
            verify(!find(v, root.cantRead))
            read("Desk", ["Ana"])
            verify(find(v, "Ana"))
        }
    }
}
