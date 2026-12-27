// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A time set in a box stays with the box's kept files when another chat
// opens (TASK-0978): files and a time with no text have no draft to keep
// the time, and 0.6.2 to 0.6.7 brought the files back without it, so Send
// sent them at once. Now the time (and the quote and delivery option) is
// kept with the files and the card (Conversation's leaveBox, arriveBox;
// BoxCard.leaveOptions); a draft that held them at leaving and is still
// there is right about them as a whole. Send then schedules the files at
// that time (TASK-1075), and refuses a time that passed while away. A real
// Conversation on the mock backends. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1000
    height: 760

    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy" }) }) }
    ChatBackend { id: chatBackend }
    CallBackend { id: callBackend }
    SettingsBackend { id: settingsBackend }
    FilesBackend { id: filesBackend }
    AppHostBackend { id: appHostBackend }
    QtObject { id: chatStore; property var list: []; property var byId: ({}) }
    QtObject { id: window; property bool slackShortcuts: false }
    Component.onCompleted: {
        Backends.core = backend; Backends.chat = chatBackend; Backends.call = callBackend
        Backends.settings = settingsBackend; Backends.files = filesBackend; Backends.appHost = appHostBackend
    }

    readonly property string a: "19:ost-time-a@thread.v2"
    readonly property string b: "19:ost-time-b@thread.v2"
    readonly property var poll: ({ url: "", app_id: "polls", app_name: "Polls", app_icon: "", content_type: "application/vnd.microsoft.card.adaptive",
                                   content: { type: "AdaptiveCard", body: [{ type: "TextBlock", text: "Lunch?" }] }, anonymous: false, fromApp: true })
    readonly property var quote: ({ message_id: "1797900000001", sender_mri: "8:orgid:a", sender_name: "Ay", preview: "quoted" })

    // Every call that would send something.
    function sends(from) {
        return chatBackend.mockCalls.slice(from).filter(c => /^send/.test(c[0]) && c[0] !== "sendRefusal" && c[0] !== "sendTyping").map(c => c[0])
    }

    TestCase {
        name: "BoxKeepsItsTimeOverASwitch"
        when: windowShown

        function opened() {
            chatBackend.mockCalls = []
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/Conversation.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const conv = createTemporaryObject(c, top, { width: 1000, height: 760, chatId: "", messages: [] })
            verify(conv)
            conv.chatId = top.a
            return conv
        }
        // Send schedules the files: their time is set just before their send.
        function goesAt(conv, at) {
            const before = chatBackend.mockCalls.length
            conv.sendCompose()
            const sent = top.sends(before)
            compare(sent.length, 1, JSON.stringify(sent))
            verify(/^sendFiles/.test(sent[0]), sent[0])
            const n = chatBackend.mockCalls.slice(before)
            const i = n.findIndex(c => c[0] === sent[0])
            compare(n.slice(0, i).filter(c => c[0] === "setNextSchedule").pop(), ["setNextSchedule", String(at)], "at its time")
        }
        function away(conv) { conv.chatId = top.b; conv.chatId = top.a }
        // The backend's answers every test starts with: a kept quote shown
        // as it was kept (no meeting masking).
        function base() { return { shownQuote: (chat, q) => q } }
        function init() { chatBackend.mockReturns = base() }
        function cleanup() { chatBackend.mockReturns = base() }
        // Chat A's draft as another view of it (a call's chat pane) left it.
        function draftOfA(d) {
            chatBackend.mockReturns = Object.assign(base(), { draftJson: k => k === top.a ? JSON.stringify(d) : "" })
        }
        function calls(name) { return chatBackend.mockCalls.filter(c => c[0] === name) }

        function test_files_and_a_time_come_back_together_and_go_at_it() {
            const conv = opened()
            const box = conv.composeForTest()
            const at = Date.now() + 3 * 3600 * 1000
            conv.pendingFiles = ["/tmp/ost-time-plan.pdf"]
            box.scheduleAt = at
            conv.chatId = top.b
            compare(conv.pendingFiles, [], "never in the next chat's box")
            compare(box.scheduleAt, 0, "nor its time")
            conv.chatId = top.a
            compare(conv.pendingFiles, ["/tmp/ost-time-plan.pdf"])
            compare(box.scheduleAt, at, "the time is back with them")
            goesAt(conv, at)
        }

        // Set for 2:00, back at 2:10: what a past time does without a
        // switch (Send refuses it), never "now".
        function test_a_time_that_passed_while_away_doesnt_send_at_once() {
            const conv = opened()
            const box = conv.composeForTest()
            const at = Date.now() + 1000
            conv.pendingFiles = ["/tmp/ost-time-plan.pdf"]
            box.scheduleAt = at
            conv.chatId = top.b
            wait(1100)
            conv.chatId = top.a
            compare(box.scheduleAt, at)
            verify(box.scheduleAt < Date.now(), "it has passed")
            chatBackend.mockReturns = Object.assign(base(), { sendRefusal: (kind, body, media, quote, when) => Number(when) > 0 && Number(when) <= Date.now() ? "in the past" : "" })
            const before = chatBackend.mockCalls.length
            conv.sendCompose()
            compare(top.sends(before), [], "nothing goes at once")
            verify(box.bannerText.indexOf("in the past") === 0, box.bannerText)
            compare(conv.pendingFiles, ["/tmp/ost-time-plan.pdf"])
        }

        // An app's card picked with a time, and a quote and Urgent with the
        // files: each back as it was.
        function test_a_card_quote_and_urgent_come_back_with_the_box() {
            const conv = opened()
            const box = conv.composeForTest()
            const at = Date.now() + 3600 * 1000
            box.appCard = top.poll
            box.scheduleAt = at
            away(conv)
            compare(box.appCard.app_id, "polls")
            compare(box.scheduleAt, at)
            conv.chatId = top.b
            conv.pendingFiles = ["/tmp/ost-time-b.txt"]
            conv.quoting = top.quote
            box.importance = "urgent"
            conv.chatId = top.a
            compare([conv.quoting, box.importance, box.scheduleAt], [null, "", at], "chat A's own, not B's")
            conv.chatId = top.b
            compare(conv.quoting, top.quote)
            compare(box.importance, "urgent")
            compare(box.scheduleAt, 0)
        }

        // A draft that held the box's options at leaving is right about them
        // as a whole, its empty parts too (Codex on #1010): a time, quote
        // and Urgent another view of the chat cleared from it stay cleared,
        // though the box's kept files had them when it left.
        function test_a_drafts_cleared_time_and_quote_stay_cleared() {
            const conv = opened()
            const box = conv.composeForTest()
            const at = Date.now() + 3600 * 1000
            conv.pendingFiles = ["/tmp/ost-time-plan.pdf"]
            box.scheduleAt = at
            conv.quoting = top.quote
            box.importance = "urgent"
            draftOfA({ text: "the plan", quote: top.quote, importance: "urgent", scheduleAt: at })
            conv.chatId = top.b
            draftOfA({ text: "the plan", quote: null, importance: "", scheduleAt: 0 })
            conv.chatId = top.a
            compare(conv.pendingFiles, ["/tmp/ost-time-plan.pdf"], "the files are back")
            compare([box.scheduleAt, conv.quoting, box.importance], [0, null, ""], "the draft's own, cleared")
        }

        // Files and a time with no text: no draft took the time at leaving.
        // Another device's draft that came meanwhile (its text alone, as a
        // roamed draft is) takes nothing away: the time and quote are back
        // with the files, the text is the draft's, and Send
        // schedules them.
        function test_a_later_draft_without_options_keeps_the_boxs_time() {
            const conv = opened()
            const box = conv.composeForTest()
            const at = Date.now() + 3600 * 1000
            conv.pendingFiles = ["/tmp/ost-time-plan.pdf"]
            box.scheduleAt = at
            conv.quoting = top.quote
            conv.chatId = top.b
            draftOfA({ text: "from the phone" })
            conv.chatId = top.a
            compare(conv.pendingFiles, ["/tmp/ost-time-plan.pdf"])
            compare(box.scheduleAt, at, "the time is back with the files")
            compare(conv.quoting, top.quote)
            compare(box.draftState().text, "from the phone")
            goesAt(conv, at)
        }

        // Text, files and a time: the draft held the time at leaving and is
        // still there, so the box comes back whole from it.
        function test_text_files_and_a_time_come_back_whole() {
            const conv = opened()
            const box = conv.composeForTest()
            const at = Date.now() + 2 * 3600 * 1000
            conv.pendingFiles = ["/tmp/ost-time-plan.pdf"]
            box.scheduleAt = at
            draftOfA({ text: "the plan", quote: top.quote, importance: "", scheduleAt: at })
            conv.chatId = top.b
            conv.chatId = top.a
            compare(conv.pendingFiles, ["/tmp/ost-time-plan.pdf"])
            compare(box.scheduleAt, at)
            compare(conv.quoting, top.quote)
            compare(box.draftState().text, "the plan")
        }

        // Text, files and a time, and the draft gone on return (another view
        // sent or discarded it): the time is back with the files, and Send
        // schedules them; nothing goes early.
        function test_a_gone_draft_leaves_the_time_with_the_files() {
            const conv = opened()
            const box = conv.composeForTest()
            const at = Date.now() + 2 * 3600 * 1000
            conv.pendingFiles = ["/tmp/ost-time-plan.pdf"]
            box.scheduleAt = at
            draftOfA({ text: "the plan", quote: null, importance: "", scheduleAt: at })
            conv.chatId = top.b
            chatBackend.mockReturns = base()
            conv.chatId = top.a
            compare(conv.pendingFiles, ["/tmp/ost-time-plan.pdf"])
            compare(box.scheduleAt, at, "the time is back with the files")
            goesAt(conv, at)
        }

        // Files and a time with no text, back with them, THEN another
        // device's draft (its text alone) arrives while the chat is open:
        // the box's own time and quote stay, and Send schedules (Codex on
        // #1010: they were taken for a draft's and cleared with it).
        function test_a_draft_arriving_after_the_return_keeps_the_boxs_time() {
            const conv = opened()
            const box = conv.composeForTest()
            const at = Date.now() + 3600 * 1000
            conv.pendingFiles = ["/tmp/ost-time-plan.pdf"]
            box.scheduleAt = at
            conv.quoting = top.quote
            away(conv)
            compare(box.scheduleAt, at)
            draftOfA({ text: "from the phone" })
            chatBackend.draftArrived(top.a)
            compare(box.draftState().text, "from the phone", "the draft came in")
            compare(box.scheduleAt, at, "the box's time stays")
            compare(conv.quoting, top.quote, "and its quote")
            goesAt(conv, at)
        }

        // A text-only draft there on return (the box's options go into it at
        // once, so the next one from there keeps them), then another one
        // arriving: the time and quote stay.
        function test_a_second_draft_arriving_keeps_the_boxs_time() {
            const conv = opened()
            const box = conv.composeForTest()
            const at = Date.now() + 3600 * 1000
            conv.pendingFiles = ["/tmp/ost-time-plan.pdf"]
            box.scheduleAt = at
            conv.quoting = top.quote
            conv.chatId = top.b
            draftOfA({ text: "from the phone" })
            chatBackend.mockCalls = []
            conv.chatId = top.a
            const kept = calls("keepDraftOptions").filter(c => c[1] === top.a)
            verify(kept.length > 0, "the box's options go into the draft")
            compare(JSON.parse(kept[kept.length - 1][2]).scheduleAt, at)
            draftOfA({ text: "from the phone, again" })
            chatBackend.draftArrived(top.a)
            compare(box.draftState().text, "from the phone, again")
            compare(box.scheduleAt, at, "the box's time stays")
            compare(conv.quoting, top.quote)
            goesAt(conv, at)
        }

        // The kept quote comes back as the chat's meeting allows now (the
        // masking may have begun while away): arriveBox asks the backend.
        function test_the_kept_quote_comes_back_as_the_chat_allows_now() {
            const conv = opened()
            conv.pendingFiles = ["/tmp/ost-time-plan.pdf"]
            conv.quoting = top.quote
            conv.chatId = top.b
            const masked = { message_id: top.quote.message_id, sender_mri: "", sender_name: "Attendee", preview: "" }
            chatBackend.mockReturns = Object.assign(base(), { shownQuote: (chat, q) => chat === top.a ? JSON.stringify(masked) : q })
            chatBackend.mockCalls = []
            conv.chatId = top.a
            const asked = calls("shownQuote")
            compare(asked.length, 1)
            compare(asked[0][1], top.a)
            compare(JSON.parse(asked[0][2]).sender_name, "Ay", "it asks with the quote as kept")
            compare(conv.quoting.sender_name, "Attendee")
            compare(conv.quoting.message_id, top.quote.message_id, "Send rebuilds it by its id")
        }

        // A time alone (no files, card, cloud file or text) isn't carried to
        // the next chat either, and is its own chat's when you return
        // (TASK-0968; it was dropped there without a word).
        function test_a_time_alone_isnt_carried_anywhere() {
            const conv = opened()
            const box = conv.composeForTest()
            const at = Date.now() + 3600 * 1000
            box.scheduleAt = at
            conv.chatId = top.b
            compare(box.scheduleAt, 0)
            conv.chatId = top.a
            compare(box.scheduleAt, at)
        }

        // A box that opens anew (OST started again): nothing of the last
        // one's files or time, so nothing can go early.
        function test_a_new_box_has_neither() {
            const first = opened()
            first.pendingFiles = ["/tmp/ost-time-plan.pdf"]
            first.composeForTest().scheduleAt = Date.now() + 3600 * 1000
            const conv = opened()
            compare(conv.pendingFiles, [])
            compare(conv.composeForTest().scheduleAt, 0)
        }
    }
}
