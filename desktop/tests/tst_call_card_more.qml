// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// An incoming call's card has More options with one item, "Go to Call
// settings", which opens Settings at Calls, as Teams 26334's incoming 1:1
// call toast does (its More options read in slot cb1226v: that one item),
// and the card goes on ringing (Teams: Accept still there after it). A
// message's card, a missed call's among them, keeps "Go to Notification
// settings". Large and compact cards, with a forwarding header, and a
// second call's waiting card. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 400
    height: 300

    Ost.Theme { id: theme }
    Backend { id: backend }
    ChatBackend { id: chatBackend }
    SettingsBackend { id: settingsBackend }
    Component.onCompleted: {
        Backends.core = backend
        Backends.chat = chatBackend
        Backends.settings = settingsBackend
    }

    Component { id: bannersComponent; Ost.NotificationBanners { } }

    TestCase {
        name: "CallCardMore"
        when: windowShown

        function find(item, pred) {
            if (!item) return null
            if (pred(item)) return item
            for (let i = 0; i < item.children.length; ++i) {
                const f = find(item.children[i], pred)
                if (f) return f
            }
            return null
        }
        function shown(item) {
            for (let it = item; it; it = it.parent) if (!it.visible) return false
            return true
        }
        function named(root, name) {
            return find(root, it => it.Accessible && it.Accessible.name === name && shown(it) && it.width > 0)
        }
        function toast(id, kind) {
            return { id: id, kind: kind, title: "OST Test 5", text: kind === "call" ? "" : "Hello", chatId: "19:cardmore@unq.gbl.spaces",
                     messageId: "1", senderMri: "", senderName: "OST Test 5", quickReply: false, seconds: 120, silent: true }
        }
        // The card's More options pressed; its menu's items (names).
        function moreItems(b) {
            const more = named(b.contentItem, "More options")
            verify(more, "the card's More options")
            mouseClick(more)
            let items = []
            tryVerify(() => {
                items = []
                find(b.contentItem, it => { if (it.Accessible && it.Accessible.role === Accessible.MenuItem && shown(it)) items.push(it); return false })
                return items.length > 0
            }, 2000, "its menu opens")
            return items
        }
        function banners(kind, compact, extra) {
            settingsBackend.mockReturns = { setting: k => k === "notificationSize" && compact ? "COMPACT" : undefined }
            const b = createTemporaryObject(bannersComponent, top)
            verify(b)
            b.add(Object.assign(toast("cm-" + kind, kind), extra || {}))
            tryVerify(() => b.visible, 2000, "the card shows")
            return b
        }

        SignalSpy { id: spy; signalName: "openSettings" }
        SignalSpy { id: ignored; signalName: "ignoreCall" }
        SignalSpy { id: declined; signalName: "declineCall" }

        readonly property var forwarded: ({ header: { title: "Forwarded by", name: "Ada Lovelace", mri: "" } })
        function test_a_calls_more_options_goes_to_call_settings_data() {
            return [
                { tag: "large", compact: false },
                { tag: "compact", compact: true },
                { tag: "large, forwarded", compact: false, extra: forwarded },
                { tag: "compact, forwarded", compact: true, extra: forwarded },
                { tag: "a second call waiting", compact: false, extra: { waiting: true } },
                { tag: "a second call waiting, compact", compact: true, extra: { waiting: true } }
            ]
        }
        function test_a_calls_more_options_goes_to_call_settings(data) {
            const b = banners("call", data.compact, data.extra)
            spy.target = b; spy.clear()
            ignored.target = b; ignored.clear(); declined.target = b; declined.clear()
            const items = moreItems(b)
            compare(items.map(i => i.Accessible.name), ["Go to Call settings"], "Teams' one item")
            mouseClick(items[0])
            compare(spy.count, 1, "one press, Settings asked for once")
            compare(spy.signalArguments[0][0], "calls", "at Calls")
            // The call goes on ringing: its card stays, not ignored or declined.
            compare(b.onScreen, ["cm-call"], "the card stays")
            compare(ignored.count + declined.count, 0, "the ringing goes on")
            verify(named(b.contentItem, "Accept with audio"), "Accept is still there")
        }

        // A message's card, and a missed call's (a notification, not the
        // ringing card), keep Notification settings.
        function test_a_messages_more_options_keeps_notification_settings_data() {
            return [
                { tag: "message", extra: {} },
                { tag: "missed call", extra: { title: "Missed call", text: "OST Test 5 tried to call you" } }
            ]
        }
        function test_a_messages_more_options_keeps_notification_settings(data) {
            const b = banners("standard", false, data.extra)
            spy.target = b; spy.clear()
            const items = moreItems(b)
            compare(items.map(i => i.Accessible.name), ["Go to Notification settings"])
            mouseClick(items[0])
            compare(spy.count, 1)
            compare(spy.signalArguments[0][0], "notifications")
        }
    }
}
