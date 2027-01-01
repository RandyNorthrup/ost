// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A dialog, picker or menu open over a chat closes when another chat opens
// there (a notification's click, a link, the chat gone), so its answer
// can't go to a chat it wasn't opened for (close_popups.mjs). Every popup
// of a real Conversation: found by looking through all it holds, those it
// makes on first use made first, each opened and another chat put in its
// place. One added later is found here too. Offscreen
// (tools/ci/qml-tests.sh).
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
    QtObject { id: chatStore; property var list: []; property var byId: ({}); function isGroup(id) { return true } }
    QtObject { id: window; property bool slackShortcuts: false }
    Component.onCompleted: {
        Backends.core = backend; Backends.chat = chatBackend; Backends.call = callBackend
        Backends.settings = settingsBackend; Backends.files = filesBackend; Backends.appHost = appHostBackend
    }

    readonly property string a: "19:ost-dialog-a@thread.v2"
    readonly property string b: "19:ost-dialog-b@thread.v2"

    TestCase {
        name: "DialogsCloseWithTheirChat"
        when: windowShown

        function opened(chat, channel) {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/Conversation.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const conv = createTemporaryObject(c, top, { width: 1000, height: 760, chatId: chat || top.a, chatName: "A", isGroup: !channel, isChannel: !!channel, messages: [] })
            verify(conv)
            chatBackend.mockCalls = []
            return conv
        }
        function type(o) { return String(o).split("(")[0].replace(/_QMLTYPE_.*/, "").replace("QQuick", "") }
        /// Every popup under `o`, with where it is: [popup, path]. Not
        /// those inside another: they answer to it, and it closes.
        function popups(o, path, seen, out) {
            if (!o || typeof o !== "object" || seen.has(o)) return out
            seen.add(o)
            for (const k in o) if (/Now$/.test(k) && typeof o[k] === "function") { try { o[k]() } catch (e) { /* needs what the test hasn't */ } }
            const here = path + "/" + type(o)
            if (o.closePolicy !== undefined && typeof o.open === "function") { out.push([o, here + (o.title ? " \"" + o.title + "\"" : "") + (o.items && o.items.length ? " [" + o.items.map(i => i && (i.key || i.act || i.label)).join(",") + "]" : "")]); return out }
            if (typeof o.get === "function" && o.component !== undefined) popups(o.get(), here, seen, out)
            for (const l of [o.resources, o.children, o.data]) for (let i = 0; l && i < l.length; i++) popups(l[i], here, seen, out)
            popups(o.contentItem, here, seen, out)
            popups(o.item, here, seen, out)
            for (const k in o) if (/Obj$/.test(k)) popups(o[k], here + "." + k, seen, out)
            return out
        }

        /// Opens each popup of `all` in `from`, then has the chat `to`:
        /// how many opened, and those still open. Only `keeps` may stay.
        function closing(all, from, to, keeps) {
            const stayed = [], kept = []
            let tried = 0
            for (const [p, path] of all) {
                from()
                // (A tooltip follows the pointer, not the chat.)
                if (path.endsWith("ToolTip")) continue
                try { p.open() } catch (e) { continue }
                wait(0)
                if (!p.visible) continue
                tried++
                to()
                let still = false
                try { still = p.opened } catch (e) { /* gone with what held it */ }
                if (still) { (p.keepsItsChat ? kept : stayed).push(path); p.close() }
            }
            compare(stayed.join("\n"), "")
            compare(kept.map(p => p.split("/").pop()).join("\n"), keeps)
            return tried
        }
        function test_every_popup_closes() {
            const conv = opened(), all = popups(conv, "", new Set(), [])
            const tried = closing(all, () => conv.chatId = top.a, () => conv.chatId = top.b, "")
            verify(tried > 60, "only " + tried + " of " + all.length + " popups could be opened: the test would prove little")
        }
        // A post's thread, in the view that shows another then.
        function test_a_threads_popups_close() {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/PostThread.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const view = createTemporaryObject(c, top, { width: 1000, height: 760, channelId: "19:ost-dialog-c@thread.tacv2", rootId: "1700000000001" })
            verify(view)
            // (A card's and a file's own menu, which only open or copy what
            // they're on, go with the post's card.)
            const tried = closing(popups(view, "", new Set(), []).filter(([, path]) => !/ScheduledMeetingCard|PostFiles/.test(path)), () => view.rootId = "1700000000001", () => view.rootId = "1700000000002", "")
            verify(tried > 30, "only " + tried + " popups could be opened")
        }
        // One inside a message goes with its message.
        function test_a_messages_popup_goes_with_it() {
            const conv = opened()
            const card = { content_type: "application/vnd.microsoft.card.adaptive", content: { type: "AdaptiveCard", version: "1.4",
                body: [{ type: "Input.ChoiceSet", id: "c", style: "compact", placeholder: "Pick one", choices: [{ title: "Yes", value: "y" }, { title: "No", value: "n" }] }] } }
            conv.messages = [{ id: "1700000000001", kind: "message", sender: "Bot", sender_mri: "28:bot", mine: false, time: 1700000000, day: "Today", text: "", html: "", cards: [card], reactions: [] }]
            let menu = null
            tryVerify(() => { menu = (popups(conv, "", new Set(), []).find(([p]) => p.items && p.items.length === 2 && p.items[0].label === "Yes") || [null])[0]; return !!menu })
            menu.open()
            tryVerify(() => menu.visible)
            let gone = false
            menu.Component.destruction.connect(() => gone = true)
            conv.chatId = top.b; conv.messages = []
            tryVerify(() => gone || !menu.visible)
        }
        // Its tabs with files, each made when it first shows.
        function test_a_files_tabs_popups_close_data() {
            return [{ tag: "Shared", tab: "Shared", chat: top.a, few: 4 },
                    { tag: "Files, Teams free", tab: "Files", chat: top.a, personal: true, few: 3 },
                    { tag: "a channel's Shared", tab: "Shared", chat: "19:ost-dialog-c@thread.tacv2", channel: true, few: 8 }]
        }
        function test_a_files_tabs_popups_close(d) {
            backend.personalAccount = !!d.personal
            const conv = opened(d.chat, !!d.channel)
            const view = () => d.channel ? conv.channelFilesForTest() : d.personal ? conv.personalFilesForTest() : conv.sharedTabForTest()
            // (Teams free's tab goes with its chat, unless a file is still on
            // its way.)
            const shown = () => { conv.chatId = d.chat; conv.tab = d.tab; if (d.personal) conv.personalFilesBusy = true }
            shown()
            tryVerify(() => !!view())
            const tried = closing(popups(view(), "", new Set(), []), shown, () => conv.chatId = d.channel ? "19:ost-dialog-d@thread.tacv2" : top.b, d.personal ? "Popup" : "")
            verify(tried >= d.few, "only " + tried + " popups could be opened")
            backend.personalAccount = false
        }

        // Those that change a chat: closed, and an answer that still came
        // would go to the chat they were opened for.
        function test_asks_keep_their_chat_data() {
            return ["name", "add", "remove", "leave", "leave chat", "history", "call"].map(w => ({ tag: w }))
        }
        function test_asks_keep_their_chat(d) {
            const conv = opened(), rang = []
            conv.call.connect(() => rang.push(conv.chatId))
            const find = t => popups(conv, "", new Set(), []).find(x => x[1].endsWith(t))[0]
            let ask = null, answer = null, want = []
            if (d.tag === "add") {
                conv.openAddPeople(); ask = conv.addPeopleForTest()
                answer = () => ask.accepted([{ mri: "8:orgid:cat" }], 0); want = [["addChatMembers", top.a, "[\"8:orgid:cat\"]", 0]]
            } else if (d.tag === "remove" || d.tag === "leave") {
                ask = conv.memberRemoveDialogForTest()
                if (d.tag === "remove") ask.start({ name: "Ann", mri: "8:orgid:ann" }); else ask.startLeave({ name: "Me", mri: "8:orgid:me" })
                answer = () => ask.confirm(); want = [["removeChatMember", top.a, d.tag === "remove" ? "8:orgid:ann" : "8:orgid:me"]]
            } else if (d.tag === "leave chat") {
                ask = conv.leaveAskForTest(); ask.open()
                answer = () => ask.confirmed(true); want = [["leaveChat", top.a], ["removeChatHistory", top.a]]
            } else if (d.tag === "history") {
                ask = conv.removeHistoryForTest(); ask.open()
                answer = () => ask.confirmed(); want = [["removeChatHistory", top.a]]
            } else if (d.tag === "call") {
                ask = find("\"Are you sure you want to call everyone in the group?\""); ask.open()
                answer = () => ask.confirmed()
            } else {
                ask = popups(conv, "", new Set(), []).map(x => x[0]).find(p => typeof p.send === "function" && p.parent.Accessible.name === "Name group chat"); ask.open()
                answer = () => ask.send(); want = [["renameChat", top.a, "A"]]
            }
            tryVerify(() => ask.opened)
            conv.chatId = top.b
            verify(!ask.opened, "closed")
            chatBackend.mockCalls = []
            answer()
            compare(chatBackend.mockCalls.filter(c => ["addChatMembers", "removeChatMember", "leaveChat", "removeChatHistory", "renameChat"].indexOf(c[0]) >= 0), want)
            compare(rang, [], "B isn't called for A's question")
        }
    }
}
