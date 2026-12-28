// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Share this file sends to one conversation, as Teams' share dialog does
// (chat-app's quick share submits one destination): a chat or channel is a
// pick of its own, offered only while nothing is picked, and once picked
// nothing more can be; people add up and go together. Before, a chat with
// more picks went only to the chat. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 800
    height: 800

    Ost.Theme { id: theme }
    Backend { id: backend }
    FilesBackend { id: filesBackend }
    RichText { id: richText }
    Component.onCompleted: { Backends.core = backend; Backends.files = filesBackend }

    Ost.ShareFileDialog { id: dialog }

    readonly property var ann: ({ kind: "person", oid: "0e1a0000-0000-4000-8000-0000000e0a01", name: "Ann Lee", sub: "", upn: "" })
    readonly property var ben: ({ kind: "person", oid: "0e1a0000-0000-4000-8000-0000000e0b02", name: "Ben Ito", sub: "", upn: "" })
    readonly property var design: ({ kind: "chat", id: "19:design@thread.v2", name: "Design review", sub: "", thread_type: "chat" })
    readonly property var general: ({ kind: "chat", id: "19:general@thread.tacv2", name: "General", sub: "Contoso", thread_type: "channel", group: "g1" })

    TestCase {
        name: "ShareFileDialog"
        when: windowShown

        function init() {
            dialog.openFor({ site: "s", list: "l", item: "i" }, "Plan.docx", "docx", "https://contoso.sharepoint.com/Plan.docx")
            tryCompare(dialog, "opened", true)
        }
        function cleanup() { dialog.close(); tryCompare(dialog, "opened", false) }
        // Teams' picker answers `q` with `items`.
        function answer(q, items) {
            dialog.typeForTest(q)
            filesBackend.shareDone("sf:recipients", JSON.stringify({ query: q, items: items }), "")
        }
        function picked() { return dialog.stateForTest().picked }
        function offered() { return dialog.stateForTest().suggestions.map(s => s.split(" | ")[0]) }

        function test_a_chat_is_offered_only_while_nothing_is_picked() {
            answer("a", [root.ann, root.design, root.general])
            compare(offered(), ["Ann Lee", "Design review", "General"])
            verify(dialog.pickForTest("Ann Lee"))
            answer("e", [root.ben, root.design, root.general])
            compare(offered(), ["Ben Ito"], "only people once someone is picked")
            verify(!dialog.pickForTest("Design review"))
            verify(dialog.pickForTest("Ben Ito"))
            compare(picked(), ["Ann Lee", "Ben Ito"], "people add up")
        }

        function test_nothing_more_once_a_chat_is_picked() {
            answer("d", [root.design, root.ann])
            verify(dialog.pickForTest("Design review"))
            answer("a", [root.ann, root.general])
            compare(offered(), [])
            dialog.pick(root.ann)
            dialog.pick(root.general)
            compare(picked(), ["Design review"])
            // Taking the chat off opens the picker again.
            dialog.unpick(0)
            answer("g", [root.general, root.ann])
            compare(offered(), ["General", "Ann Lee"])
        }

        function test_share_posts_the_one_conversation() {
            answer("g", [root.general])
            verify(dialog.pickForTest("General"))
            filesBackend.mockCalls = []
            dialog.share()
            // Existing access (the dialog's start) posts at once.
            const calls = filesBackend.mockCalls.filter(c => c[0] === "shareAction")
            const post = calls.find(c => c[1] === "sf:post")
            verify(post, JSON.stringify(calls))
            compare(JSON.parse(post[3]).targets.map(t => t.id), ["19:general@thread.tacv2"])
        }

        // What SharePoint or the chat service answers when it refuses; none
        // of it is shown (TASK-1248).
        readonly property string refusal: "403 Forbidden: 'Plan for Ann.docx' may not be shared from 'Contoso Secret'"
        // Teams' words when a share fails, seen and heard.
        function saidShareFailed() {
            const s = dialog.stateForTest()
            compare(s.error, "Quick Share Failed")
            compare(s.spoken, "Failed to share the file")
            compare(s.sharing, false)
            compare(dialog.opened, true)
        }

        // The one send failing: the dialog stays open and says so, and
        // nothing went, so Share again sends it once.
        function test_a_failed_share_stays_open_and_says_so() {
            answer("a", [root.ann])
            verify(dialog.pickForTest("Ann Lee"))
            dialog.share()
            filesBackend.shareDone("sf:post", "", refusal)
            saidShareFailed()
            compare(picked(), ["Ann Lee"])
            filesBackend.mockCalls = []
            dialog.share()
            compare(filesBackend.mockCalls.filter(c => c[0] === "shareAction" && c[1] === "sf:post").length, 1)
        }

        // The link for the share failing: said the same way, and nothing is
        // posted without it.
        function test_a_share_whose_link_fails_says_so() {
            answer("a", [root.ann])
            verify(dialog.pickForTest("Ann Lee"))
            dialog.scope = 1
            filesBackend.mockCalls = []
            dialog.share()
            compare(asked("link").length, 1)
            filesBackend.shareDone("sf:link", "", refusal)
            saidShareFailed()
            compare(asked("post").length, 0)
        }

        // Copy link failing: Teams' words on its link settings, and nothing
        // is copied.
        function test_a_link_that_cannot_be_copied_says_so() {
            dialog.scope = 1
            backend.mockCalls = []
            dialog.copyLink()
            filesBackend.shareDone("sf:copy", "", refusal)
            compare(dialog.stateForTest().error, "Couldn't copy link. Try again later.")
            compare(backend.mockCalls.filter(c => c[0] === "copyText").length, 0)
            // The next try starts without the old line.
            dialog.copyLink()
            compare(dialog.stateForTest().error, "")
        }

        // A picked chat's or channel's members (TASK-1082): what was asked,
        // and the answers to the last one.
        function asked(kind) { return filesBackend.mockCalls.filter(c => c[0] === "shareAction" && String(c[1]).endsWith(":" + kind)) }
        function answerLast(kind, result, error) {
            const calls = asked(kind)
            verify(calls.length > 0, "nothing asked for " + kind)
            filesBackend.shareDone(calls[calls.length - 1][1], result ? JSON.stringify(result) : "", error || "")
        }
        function bar() { return dialog.stateForTest().bar }
        function give() { return dialog.stateForTest().give }
        function pickOne(who) {
            filesBackend.mockCalls = []
            answer("x", [who])
            verify(dialog.pickForTest(who.name))
        }
        readonly property var two: ({ no_access: [{ oid: "o1", guest: false }, { oid: "o2", guest: true }], limit: 0 })
        readonly property string some: "Some people can't access this item."

        function test_a_chat_whose_members_all_have_access_shows_no_prompt() {
            pickOne(root.design)
            compare(asked("members").length, 1)
            compare(JSON.parse(asked("members")[0][3]).target.id, "19:design@thread.v2")
            compare(bar(), "Checking permissions ...")
            compare(give(), false)
            answerLast("members", { no_access: [], limit: 0 })
            compare(bar(), "")
            compare(give(), false)
        }

        function test_members_without_access_are_said_and_given_access() {
            pickOne(root.general)
            answerLast("members", two)
            compare(bar(), some)
            compare(give(), true)
            filesBackend.shareDone("sf:info", JSON.stringify({ tenant: "Contoso", direct_url: "https://x", default_edit: false }), "")
            const button = dialog.giveForTest()
            compare(button.Accessible.name, "Give access")
            button.forceActiveFocus()
            keyClick(Qt.Key_Return)
            compare(asked("grant").length, 1)
            // Those people, no one else.
            compare(JSON.parse(asked("grant")[0][3]), { people: two.no_access })
            // Once, and nothing is shared before the answer.
            dialog.giveAccess()
            dialog.share()
            compare(asked("grant").length, 1)
            compare(asked("post").length, 0)
            answerLast("grant", {})
            compare(bar(), "")
            compare(give(), false)
            dialog.share()
            compare(asked("post").length, 1)
        }

        function test_a_failed_grant_says_so_and_can_be_tried_again() {
            pickOne(root.design)
            answerLast("members", two)
            dialog.giveAccess()
            answerLast("grant", null, "SharePoint 403")
            compare(bar(), "Permissions not granted")
            compare(give(), true)
            dialog.giveAccess()
            compare(asked("grant").length, 2)
            answerLast("grant", {})
            compare(bar(), "")
        }

        function test_a_big_chat_says_how_many_get_access() {
            pickOne(root.design)
            answerLast("members", { no_access: [{ oid: "o1", guest: false }], limit: 100 })
            compare(bar(), some)
            dialog.giveAccess()
            answerLast("grant", {})
            compare(bar(), "Only 100 people in this chat will get access. Others will have to request access.")
            compare(give(), false)
            // Not while the link chosen lets everyone in.
            dialog.linkForTest(0, true)
            compare(bar(), "")
            dialog.linkForTest(1, true)
            compare(bar(), "")
            dialog.linkForTest(3, true)
            verify(bar().startsWith("Only 100 people"))
        }

        function test_a_check_that_fails_says_nothing() {
            pickOne(root.design)
            answerLast("members", null, "SharePoint 503")
            compare(bar(), "")
            compare(give(), false)
        }

        function test_an_answer_for_an_earlier_pick_is_left() {
            pickOne(root.design)
            const late = asked("members")[0][1]
            dialog.unpick(0)
            compare(bar(), "")
            pickOne(root.general)
            filesBackend.shareDone(late, JSON.stringify(two), "")
            compare(bar(), "Checking permissions ...")
            answerLast("members", { no_access: [], limit: 0 })
            compare(bar(), "")
        }

        function test_a_link_that_lets_them_in_needs_no_check() {
            dialog.linkForTest(0, true)
            pickOne(root.design)
            compare(asked("members").length, 0, "anyone's link")
            compare(bar(), "")
            // The organization's link: its guests are still shut out.
            dialog.linkForTest(1, true)
            compare(asked("members").length, 1)
            answerLast("members", two)
            compare(bar(), some)
            dialog.giveAccess()
            compare(JSON.parse(asked("grant")[0][3]), { people: [{ oid: "o2", guest: true }] })
            answerLast("grant", {})
            compare(bar(), "")
            // People in this chat, then existing access: not asked again.
            dialog.linkForTest(4, true)
            compare(bar(), "")
            dialog.linkForTest(3, true)
            compare(bar(), some, "the guest got access, the other member didn't")
            compare(asked("members").length, 1)
        }

        function test_people_alone_keep_their_own_check() {
            pickOne(Object.assign({}, root.ann, { upn: "ann@x.test" }))
            compare(asked("members").length, 0)
            filesBackend.shareDone("sf:access", JSON.stringify([{ upn: "ann@x.test", ok: false }]), "")
            compare(bar(), "The recipient can’t access this item")
            compare(give(), true)
        }
    }
}
