// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import QtQuick.Controls
import com.ost.desktop
import "../qml" as Ost

// Teams' emoji names arrive with the first reaction's picture, after the
// first texts were made (TASK-1385). Every text with a reaction's name reads
// it again then: before, a screen reader heard the bare id ("yes emoji") for
// as long as the text lived. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 900
    height: 700

    // (A plain object, changed in place: a text that asks for a name must
    // hear of it from OST, not from this stand-in.)
    readonly property var late: ({ here: false })
    readonly property var names: ({ yes: "Like", heart: "Heart", laugh: "Laugh", surprised: "Surprised", rocket: "Rocket" })

    Ost.Theme { id: theme }
    Backend {
        id: backend
        // (The Rust side's answer: the id until the names are there.)
        mockReturns: ({
            emoticonName: key => { const id = String(key).split("-tone")[0]; return top.late.here ? top.names[id] || id : id },
            regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy" })
        })
    }
    ChatBackend { id: chatBackend }
    SettingsBackend { id: settingsBackend; mockReturns: ({ translationSettingsJson: "{}" }) }
    AppHostBackend { id: appHostBackend }
    Component.onCompleted: {
        Backends.core = backend
        Backends.chat = chatBackend
        Backends.settings = settingsBackend
        Backends.appHost = appHostBackend
    }

    QtObject {
        id: barHost
        property var quickReactions: ["yes", "rocket"]
        property int reactionLimit: 20
        property string limitText: "limit"
        function react(id, key, add) { }
        function openReactionPicker(id) { }
        function openMessageMenu(m) { }
    }
    Rectangle { id: anchor; x: 300; y: 200; width: 200; height: 60 }
    Component { id: bannersComponent; Ost.NotificationBanners { } }

    TestCase {
        name: "EmojiNamesLate"
        when: windowShown

        readonly property var message: ({ id: "1797900000001", sender: "OST Test 1", sender_mri: "8:orgid:a", text: "Hello", time: "2026-12-24T10:00:00Z", mine: false,
                                          reactions: [{ key: "rocket", variants: ["rocket"], count: 3, mine: false, users: [] }] })

        function init() {
            top.late.here = false
            backend.quickReactionsJson = JSON.stringify(["yes", "rocket"])
        }
        // The names are there: the Rust side raises emoticonsVersion.
        function arrive() { top.late.here = true; backend.emoticonsVersion++ }
        function make(file, props) {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/" + file + ".qml"))
            compare(c.status, Component.Ready, c.errorString())
            const o = createTemporaryObject(c, top, props)
            verify(o)
            return o
        }
        function all(item, pred, out) {
            if (!item) return out
            if (pred(item)) out.push(item)
            for (const k of item.children || []) all(k, pred, out)
            return out
        }
        function buttons(item) { return all(item, i => i.visible && i.Accessible.role === Accessible.Button, []) }
        /// The names of `item`'s buttons that are for a reaction, late and then there.
        function check(read, before, after) {
            compare(read(), before, "until the names are there")
            arrive()
            compare(read(), after, "once they are")
        }

        function test_hover_bar() {
            const bar = make("HoverBar", { x: 10, y: 50, host: barHost, message: { id: "m1", reactions: [] }, acts: [] })
            const quick = all(bar, i => i.hasOwnProperty("mineAlready"), [])
            compare(quick.length, 2)
            let step = 0
            // (The tooltip of the one under the pointer, in the overlay.)
            const texts = () => all(bar.Overlay.overlay, i => i.visible && i.hasOwnProperty("text") && /ocket/.test(i.text), []).map(i => i.text)
            tryVerify(() => { mouseMove(quick[1], 14 + step++ % 4, 16); return texts().length === 1 }, 3000, "the tooltip")
            check(() => quick.map(q => q.Accessible.name).concat(texts()), ["yes", "rocket", "rocket"], ["Like", "Rocket", "Rocket"])
        }
        function test_message_menu() {
            const h = make("MessageHost", { width: 900, height: 700, messages: [message] })
            h.openMessageMenu(message, anchor, true, 10, 10, "chat", false)
            const menu = h.messageMenuNow()
            tryVerify(() => menu.opened, 3000, "the right-click menu")
            const strip = () => h.quickReactions.map(k => all(menu.contentItem.parent, o => o.modelData === k, [])[0])
            verify(strip().every(b => !!b), "the menu's reactions")
            check(() => strip().map(b => b.Accessible.name), ["yes", "rocket"], ["Like", "Rocket"])
            menu.close()
        }
        function test_reactions_under_a_message() {
            const h = make("MessageHost", { width: 900, height: 700, messages: [message] })
            const row = make("ReactionSummary", { host: h, messageId: message.id, reactions: message.reactions })
            const pill = () => buttons(row).map(b => b.Accessible.name).filter(n => /ocket/.test(n))
            check(pill, ["3 rocket reactions."], ["3 Rocket reactions."])
        }
        function test_who_reacted() {
            const h = make("MessageHost", { width: 900, height: 700, messages: [message] })
            h.openWhoReacted(anchor, message.id, message.reactions[0], false, [])
            tryVerify(() => h.whoReactedNow().opened, 3000, "Who reacted")
            check(() => [h.whoReactedNow().title], ["rocket"], ["Rocket"])
            h.whoReactedNow().close()
        }
        function test_recent_emoji_in_the_picker() {
            backend.recentReactionsJson = JSON.stringify(["yes", "rocket"])
            const p = make("FunPicker", {})
            p.open()
            tryVerify(() => p.opened, 3000, "the picker")
            check(() => buttons(p.contentItem).filter(b => ["yes", "rocket"].includes(b.modelData)).map(b => b.Accessible.name), ["yes", "rocket"], ["Like", "Rocket"])
            p.close()
        }
        function test_customize_reactions() {
            const dlg = make("CustomizeReactions", {})
            dlg.open()
            tryVerify(() => dlg.opened, 3000, "the dialog")
            const slots = () => buttons(dlg.contentItem).filter(b => ["yes", "rocket"].includes(b.key)).map(b => b.Accessible.name)
            check(slots, ["yes", "rocket"], ["Like", "Rocket"])
            dlg.close()
        }
        function test_notification() {
            const b = createTemporaryObject(bannersComponent, top)
            b.add({ id: "en-1", kind: "standard", title: "Lee Gu", text: "Hi", chatId: "19:reactions@unq.gbl.spaces", messageId: "1",
                    senderMri: "", senderName: "Lee Gu", quickReply: true, seconds: 120, silent: true })
            tryVerify(() => buttons(b.contentItem).some(i => i.Accessible.name === "Send reaction"), 2000, "Send reaction shows")
            const open = buttons(b.contentItem).find(i => i.Accessible.name === "Send reaction")
            let step = 0
            tryVerify(() => { mouseMove(open, 8 + step++ % 8, open.height / 2); return open.open }, 2000, "the menu opens")
            const menu = b.Overlay.overlay
            tryVerify(() => buttons(menu).length === 2, 2000, "the reactions are open")
            check(() => buttons(menu).map(i => i.Accessible.name), ["yes emoji", "rocket emoji"], ["Like emoji", "Rocket emoji"])
        }
    }
}
