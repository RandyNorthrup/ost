// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtQuick.Controls.Basic
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The hub of your other accounts (MtmaHub.qml, TASK-0782): every list in
// it draws from its own delegate: a pinned org's tile, the accounts and
// their activity, a missed call's two buttons, the pills, the Filter
// menu's rows and its orgs, and a personal account's simpler flyout. A
// pick opens that account's window at what was picked.
Item {
    id: top
    width: 900
    height: 800

    readonly property var others: [
        { profile: "p1", upn: "ada@one.example", name: "Ada", org: "One", objectId: "", running: true, missed: 3, items: [
            { kind: "chat", id: "19:a@thread.v2", title: "Plans", subtitle: "Bo: hello", time: "2026-12-20T10:00:00Z", unread: true, channel: false },
            { kind: "activity", activity: "mention", title: "Bo mentioned you", subtitle: "General", thread: "19:c@thread.tacv2", time: "2026-12-20T09:00:00Z", unread: true, channel: true },
            { kind: "activity", activity: "missedCall", title: "Missed call from Cy", actorOid: "oid-cy", actorName: "Cy", time: "2026-12-20T08:00:00Z", unread: true }] },
        { profile: "p2", upn: "ada@two.example", name: "Ada Two", org: "Two", objectId: "", running: true, missed: 0, items: [] }
    ]
    readonly property var pins: [{ profile: "p3", upn: "ada@three.example", name: "Ada Three", org: "Three", objectId: "", running: true, missed: 2, items: [] }]

    Ost.Theme { id: theme }
    Backend {
        id: backend
        mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d" }),
                        hubStamp: "1", otherAccountsHubJson: JSON.stringify(top.others), pinnedOrgsJson: JSON.stringify(top.pins) })
    }
    ChatBackend { id: chatBackend }
    AppHostBackend { id: appHostBackend }
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend; Backends.appHost = appHostBackend }
    Component { id: hubMade; Ost.MtmaHub { x: 0; y: 300 } }

    TestCase {
        name: "MtmaHubBound"
        when: windowShown

        readonly property var bad: /ReferenceError|TypeError|is not defined|Required property|Cannot assign|Unable to assign \[undefined\]/

        function init() { failOnWarning(bad); backend.personalAccount = false; backend.mockCalls = [] }
        function hub() {
            const h = createTemporaryObject(hubMade, top)
            verify(h)
            compare(h.hubAccounts.length, 2)
            return h
        }
        /// The visible items under `item` that can be read out as `name`.
        function named(item, name) {
            if (!item.visible) return null
            if (item.Accessible.name === name) return item
            for (let i = 0; i < item.children.length; i++) { const f = named(item.children[i], name); if (f) return f }
            return null
        }
        function shownIn(popup, name) {
            const f = named(popup.contentItem, name)
            verify(f, name)
            return f
        }
        /// What the hub's flyout asked the backend, by function.
        function asked(fn) { return backend.mockCalls.filter(c => c[0] === fn).map(c => c.slice(1)) }
        function flyoutOf(h) {
            h.show()
            tryVerify(() => h.stateForTest().open, 2000, "the flyout")
            const p = h.hubParts()
            tryCompare(p.list, "count", 2)
            return p
        }

        function test_a_pinned_orgs_tile_opens_that_org() {
            const h = hub()
            compare(h.height, 96)
            const tile = named(h, "Three 2")
            verify(tile, "its tile with its count")
            compare([tile.x, tile.y, tile.width, tile.height], [8, 0, 52, 48])
            mouseClick(tile)
            tryVerify(() => h.stateForTest().open, 2000)
            verify(tile.isOpen)
            compare(h.open, false, "the hub's own tile isn't the open one")
        }

        function test_accounts_and_their_activity() {
            const h = hub()
            const p = flyoutOf(h)
            verify(named(p.list, "Ada, ada@one.example"))
            verify(named(p.list, "Ada Two, ada@two.example"))
            const chat = named(p.list, "Plans, Bo: hello, " + h.when("2026-12-20T10:00:00Z") + ", Unread chat messages")
            verify(chat, "the chat's row")
            mouseClick(chat)
            compare(asked("openInAccount"), [["p1", "19:a@thread.v2", "Plans"]])
            tryVerify(() => !h.stateForTest().open, 2000, "closed by the pick")
        }

        function test_a_missed_calls_call_and_chat() {
            const h = hub()
            const p = flyoutOf(h)
            mouseClick(named(p.list, "Call"))
            compare(asked("openInAccount"), [["p1", "callback:oid-cy", "Cy"]])
            backend.mockCalls = []
            mouseClick(named(flyoutOf(h).list, "Chat"))
            compare(asked("openInAccount"), [["p1", "chatwith:oid-cy", "Cy"]])
        }

        function test_the_pills_the_filter_and_its_orgs() {
            const h = hub()
            const p = flyoutOf(h)
            const pill = named(p.list.parent, "Channels")
            verify(pill, "the Channels pill")
            mouseClick(pill)
            compare(h.pill, "channels")
            verify(!named(p.list, "Call"), "only the channel's activity is left")
            mouseClick(pill)
            compare(h.pill, "")

            p.filterMenu.open()
            tryVerify(() => p.filterMenu.opened, 2000)
            const mentions = shownIn(p.filterMenu, "Mentions")
            compare(mentions.checked, false)
            mouseClick(mentions)
            compare(h.filter, "mention")
            verify(mentions.checked)
            h.filter = ""

            p.filterMenu.open()
            p.orgsMenu.open()
            tryVerify(() => p.orgsMenu.opened, 2000)
            const two = shownIn(p.orgsMenu, "Two")
            verify(two.checked)
            mouseClick(two)
            compare(h.hiddenOrgs, ["p2"])
            verify(!two.checked)
            tryCompare(p.list, "count", 1)
        }

        function test_a_personal_accounts_flyout() {
            backend.personalAccount = true
            const h = hub()
            h.show()
            tryVerify(() => h.stateForTest !== undefined && h.simpleStateForTest().open, 2000)
            const s = h.simpleStateForTest()
            compare(s.rows.map(r => r.org), ["One", "Two"])
            compare(s.rows[0].kinds, ["Unread chat messages", "Mentions", "Missed calls"])
            // Its height follows its rows: a 54 header, the rule, 64 an
            // account, 42 a kind, 6 under each account.
            compare(s.h, Math.round(54 + theme.tableBorder + 2 * (64 + 6) + 3 * 42))
            const kind = named(h.Window.window.Overlay.overlay, "Mentions")
            verify(kind, "the row of a kind")
            mouseClick(kind)
            compare(asked("switchAccount"), [["p1"]])
        }
    }
}
