// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A New chat form's first message into a chat you already have, whose box
// holds that chat's kept draft (Conversation.adoptAndSend,
// FirstMessageOwnDraft.qml). The message goes with exactly what the form
// held, at once: none of the draft's quote, delivery option or schedule.
// The draft (text, quote, delivery option, schedule) is back in the box
// after, and kept as the chat's draft (a restart keeps it). Refused at Send,
// the message goes back to the form (firstMessageRefused) and the draft
// stays. A message with a clip waits for its upload with the draft never
// saved over, and the draft is back once it went; another first message
// for that chat meanwhile waits its turn. Its send tells the backend the
// chat's draft isn't its own (setNextKeepsDraft), so nothing clears it once
// the message went. The draft's files come back with their state. A kept
// first message (sendKept) into a box that holds only a schedule goes at
// once; over your draft it waits while you write (one with a clip waits
// for an empty box). A refused one with no form to go back to stays in
// the box.
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 900
    height: 700

    // What Conversation.qml reads from Main.qml's context.
    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: "{}" }) }
    ChatBackend { id: chatBackend }
    CallBackend { id: callBackend }
    SettingsBackend { id: settingsBackend }
    FilesBackend { id: filesBackend }
    AppHostBackend { id: appHostBackend }
    QtObject { id: chatStore; property var list: []; property var byId: ({}) }
    Component.onCompleted: {
        Backends.core = backend
        Backends.chat = chatBackend
        Backends.call = callBackend
        Backends.settings = settingsBackend
        Backends.files = filesBackend
        Backends.appHost = appHostBackend
    }

    readonly property string chat: "19:me_t2@unq.gbl.spaces"
    readonly property var quote: ({ message_id: "1797900000001", sender_mri: "8:orgid:t2", sender_name: "OST Test 2", preview: "an older message" })
    // A time well ahead (the draft's schedule).
    readonly property real later: Date.now() + 3 * 24 * 3600 * 1000

    SignalSpy { id: sentSpy; signalName: "send" }
    SignalSpy { id: refusedSpy; signalName: "firstMessageRefused" }

    TestCase {
        name: "FirstMessageOwnDraft"
        when: windowShown

        // The chat open with its kept draft `d` ({text, quote, importance,
        // scheduleAt}; its text plain: the stand-in RichEditor imports no
        // HTML).
        function conversation(d) {
            chatBackend.mockCalls = []
            chatBackend.mockReturns = {
                draftJson: c => c === top.chat && d ? JSON.stringify({ text: d.text || "", html: "", media: [], quote: d.quote || null, importance: d.importance || "", scheduleAt: d.scheduleAt || 0 }) : "",
                sendRefusal: "",
                sendWithClip: true
            }
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/Conversation.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const v = createTemporaryObject(c, top, { width: 900, height: 700, chatName: "OST Test 2" })
            verify(v)
            v.chatId = top.chat
            sentSpy.target = v; sentSpy.clear()
            refusedSpy.target = v; refusedSpy.clear()
            return v
        }
        function init() { failOnWarning(/(FirstMessageOwnDraft|NewChatFirstMessages)\.qml.*(ReferenceError|TypeError|is not defined|Cannot read)/) }
        function form(text, clip) { return { text: text, html: "", media: [], importance: "", files: [], cloud: [], clip: clip || null } }
        function calls(name) { return chatBackend.mockCalls.filter(c => c[0] === name) }
        // The box: its text, quote, delivery option and schedule.
        function box(v) { const b = v.composeForTest(); return { text: b.plainText().trim(), quote: v.quoting, importance: b.importance, scheduleAt: b.scheduleAt } }
        function keptDraft(v, d) {
            tryVerify(() => box(v).text === (d.text || ""), 2000, "the draft's text is back in the box: '" + box(v).text + "'")
            const b = box(v)
            compare(JSON.stringify(b.quote), JSON.stringify(d.quote || null), "its quote")
            compare(b.importance, d.importance || "", "its delivery option")
            compare(b.scheduleAt, d.scheduleAt || 0, "its schedule")
        }

        function test_the_first_message_goes_with_only_what_the_form_held() {
            const d = { text: "My own draft", quote: top.quote, importance: "important", scheduleAt: top.later }
            const v = conversation(d)
            keptDraft(v, d)
            chatBackend.mockCalls = []
            v.adoptAndSend(form("Hello from New chat"))
            // At once, as the form wrote it: no quote, no flag, no schedule.
            compare(sentSpy.count, 1)
            compare(sentSpy.signalArguments[0][0], "Hello from New chat")
            compare(calls("setReplyQuote").pop()[1], "")
            compare(calls("setNextImportance").pop()[1], "")
            compare(calls("setNextSchedule").pop()[1], "")
            // The chat's draft is back in the box, and kept (a restart).
            keptDraft(v, d)
            const saved = calls("saveDraft").pop()
            verify(saved, "the draft is saved again")
            compare(saved[1], top.chat)
            compare(saved[2], "My own draft")
            const opts = JSON.parse(calls("setDraftOptions").pop()[2])
            compare(opts.scheduleAt, top.later)
            compare(opts.importance, "important")
            compare(opts.quote.message_id, top.quote.message_id)
            // The form's text was never saved as the chat's draft.
            verify(!calls("saveDraft").some(c => c[2].indexOf("Hello from New chat") >= 0))
            // Its send leaves the chat's draft: the flag is set just before
            // the send and dropped after it (sent as a plain message here:
            // Main's onSend, chatBackend.sendMessage).
            keepsDraftAround(() => sentSpy.count === 1)
        }
        // setNextKeepsDraft(true), then the send, then (false).
        function keepsDraftAround(sent) {
            const keeps = calls("setNextKeepsDraft")
            compare(keeps.length, 2, JSON.stringify(keeps))
            compare(keeps[0][1], true)
            compare(keeps[1][1], false)
            verify(sent(), "it went between them")
        }

        function test_a_refused_first_message_goes_back_to_the_form_and_the_draft_stays() {
            const d = { text: "Keep me", importance: "urgent" }
            const v = conversation(d)
            chatBackend.mockReturns = Object.assign({}, chatBackend.mockReturns, { sendRefusal: "This message is too long." })
            chatBackend.mockCalls = []
            v.adoptAndSend(form("A very long first message"))
            compare(sentSpy.count, 0, "nothing went")
            compare(refusedSpy.count, 1, "the message goes back to the form")
            compare(refusedSpy.signalArguments[0][0].text, "A very long first message")
            compare(refusedSpy.signalArguments[0][1], "This message is too long.")
            keptDraft(v, d)
            verify(!calls("saveDraft").some(c => c[2].indexOf("A very long") >= 0), "the draft isn't saved over")
        }

        function test_a_first_message_with_a_clip_waits_and_the_draft_comes_back() {
            const d = { text: "Draft while the clip uploads", quote: top.quote, scheduleAt: top.later }
            const v = conversation(d)
            chatBackend.mockCalls = []
            const clip = { path: "/rec/first.mp4", thumb: "/rec/first.jpg", duration: 4, width: 640, height: 360 }
            v.adoptAndSend(form("With a clip", clip))
            verify(calls("videoClipUpload").length === 1, JSON.stringify(chatBackend.mockCalls))
            compare(v.sendAfterClipForTest(), true)
            // While it uploads, the autosave doesn't save the message over
            // the chat's draft.
            wait(1300)
            verify(!calls("saveDraft").some(c => c[2].indexOf("With a clip") >= 0), "the draft isn't saved over while it waits")
            chatBackend.videoClipUploaded("/rec/first.mp4", JSON.stringify({ id: "clip-1", url: "https://ams/clip-1" }))
            const sent = calls("sendWithClip")
            compare(sent.length, 1)
            compare(JSON.parse(sent[0][1]).id, "clip-1")
            compare(calls("setReplyQuote").pop()[1], "")
            compare(calls("setNextSchedule").pop()[1], "")
            keptDraft(v, d)
            compare(v.composeForTest().videoClip, null, "the clip went with the message")
            // (Its send leaves the chat's draft: a clip's message clears it
            // otherwise.)
            const names = chatBackend.mockCalls.map(c => c[0])
            const at = names.indexOf("sendWithClip")
            compare(names.lastIndexOf("setNextKeepsDraft", at), names.indexOf("setNextKeepsDraft"), "set once, before the send")
            verify(names.indexOf("setNextKeepsDraft") >= 0 && names.indexOf("setNextKeepsDraft") < at)
            verify(names.indexOf("setNextKeepsDraft", at) > at, "dropped after it")
            compare(calls("setNextKeepsDraft").map(c => c[1]).join(), "true,false")
        }

        function test_a_second_first_message_waits_for_the_first_ones_clip() {
            const d = { text: "My draft", importance: "urgent" }
            const v = conversation(d)
            keptDraft(v, d)
            chatBackend.mockCalls = []
            const clip = { path: "/rec/one.mp4", thumb: "/rec/one.jpg", duration: 4, width: 640, height: 360 }
            verify(v.adoptAndSend(form("The first one", clip)))
            verify(v.firstMessageWaiting(), "the first waits for its clip")
            // New chat to the same person again: it waits its turn (Main
            // queues it), the box and the set-aside draft untouched.
            compare(v.adoptAndSend(form("The second one")), false)
            compare(sentSpy.count, 0)
            compare(box(v).text, "The first one")
            chatBackend.videoClipUploaded("/rec/one.mp4", JSON.stringify({ id: "clip-1", url: "https://ams/clip-1" }))
            const sent = calls("sendWithClip")
            compare(sent.length, 1, "the first goes with its clip, not through the box's own send")
            compare(calls("setNextKeepsDraft").map(c => c[1]).join(), "true,false", "sent as the first message, leaving the draft")
            compare(calls("sendRich").length + calls("sendRichMedia").length + sentSpy.count, 0)
            // The chat's own draft is back, not the first message.
            keptDraft(v, d)
            verify(!v.firstMessageWaiting())
            // Now the second can go (Main's queue, sendKept), over the
            // draft: you aren't writing.
            verify(v.sendKept(form("The second one")))
            compare(sentSpy.count, 1)
            compare(sentSpy.signalArguments[0][0], "The second one")
            keptDraft(v, d)
        }

        function test_a_kept_message_waits_while_you_write_and_then_goes() {
            const d = { text: "Half a sentence", importance: "urgent" }
            const v = conversation(d)
            keptDraft(v, d)
            const ed = v.composeForTest().editor
            ed.forceActiveFocus()
            tryVerify(() => ed.activeFocus, 2000, "the box has the keyboard")
            ed.insert(ed.length, " more")
            const before = box(v).text
            ed.cursorPosition = 4
            chatBackend.mockCalls = []
            compare(v.sendKept(form("Kept one")), false, "not while you write")
            compare(sentSpy.count, 0)
            // One with a clip never goes over your draft.
            wait(2100)
            compare(v.sendKept(form("With a clip", { path: "/rec/k.mp4", thumb: "/rec/k.jpg", duration: 2, width: 640, height: 360 })), false)
            compare(calls("videoClipUpload").length, 0)
            // 2 s without a key: it goes, and the draft and cursor are back.
            verify(v.sendKept(form("Kept one")))
            compare(sentSpy.count, 1)
            compare(sentSpy.signalArguments[0][0], "Kept one")
            keptDraft(v, { text: before, importance: "urgent" })
            compare(ed.cursorPosition, 4, "the cursor where it was")
            // Its send left the chat's draft (the flag around it).
            compare(calls("setNextKeepsDraft").map(c => c[1]).join(), "true,false")
            // And right after (no typing since: the swap isn't typing).
            verify(!v.writing())
        }

        function test_the_drafts_files_come_back_with_their_state() {
            const d = { text: "Draft with a file" }
            const v = conversation(d)
            keptDraft(v, d)
            const f = "/home/t/report.pdf", g = "/home/t/plan.docx"
            v.uploaded = ({ [f]: { id: "up-1", name: "report.pdf" } })
            v.reshared = ({ [g]: { url: "https://sp/plan.docx" } })
            v.fileConflicts = ({ [g]: { url: "https://sp/plan.docx" } })
            v.keptCopies = ({})
            v.pendingFiles = [f, g]
            chatBackend.mockCalls = []
            v.adoptAndSend(form("Hello"))
            compare(sentSpy.count, 1)
            compare(JSON.stringify(v.pendingFiles), JSON.stringify([f, g]))
            compare(v.uploaded[f].id, "up-1", "an uploaded file isn't uploaded again")
            compare(v.reshared[g].url, "https://sp/plan.docx", "the older file chosen stays chosen")
            verify(!!v.fileConflicts[g])
        }

        function test_a_refused_first_message_nobody_takes_back_stays_in_the_box() {
            const d = { text: "Own words" }
            const v = conversation(d)
            keptDraft(v, d)
            v.keepRefused({ text: "Lost message", html: "<p>Lost message</p>", media: [], importance: "", files: ["/home/t/a.txt"], cloud: [], clip: null })
            const t = box(v).text
            verify(t.indexOf("Lost message") >= 0 && t.indexOf("Own words") > t.indexOf("Lost message"), t)
            compare(JSON.stringify(v.pendingFiles), JSON.stringify(["/home/t/a.txt"]))
        }

        function test_a_kept_first_message_isnt_delayed_by_a_schedule_alone() {
            // The box holds nothing but a schedule (boxEmpty doesn't look at it).
            const d = { scheduleAt: top.later }
            const v = conversation(d)
            v.composeForTest().scheduleAt = top.later
            chatBackend.mockCalls = []
            verify(v.sendKept(form("The second message")), "it goes")
            compare(sentSpy.count, 1)
            compare(calls("setNextSchedule").pop()[1], "", "at once, not at the box's time")
            compare(v.composeForTest().scheduleAt, top.later, "the schedule is back in the box")
        }
    }
}
