// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Buttons inside something that opens on a click (TASK-1207 #3), through
// the shared components: Search's card actions (CardAction) act without
// also opening the result, and a press on one that becomes a drag still
// scrolls the results; the new-message bubble's Close and Mute
// (BubbleButton) don't also open the chat. Offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1200
    height: 700

    Ost.Theme { id: theme }
    Backend { id: backend }
    ChatBackend { id: chatBackend }
    SettingsBackend { id: settingsBackend }
    FilesBackend { id: filesBackend }
    CallBackend { id: callBackend }
    AppHostBackend { id: appHostBackend }
    Component.onCompleted: {
        Backends.core = backend
        Backends.chat = chatBackend
        Backends.settings = settingsBackend
        Backends.files = filesBackend
        Backends.call = callBackend
        Backends.appHost = appHostBackend
    }
    Component { id: spyComponent; SignalSpy {} }
    Component { id: bubbleComponent; Ost.ChatBubble { x: 40; y: 40 } }

    TestCase {
        name: "NestedTapsOpens"
        when: windowShown

        function channels(n) {
            const out = []
            for (let i = 0; i < n; i++) out.push({ thread: "19:chan" + i + "@thread.tacv2", name: "Planning " + i, team: "Contoso", group: "g1" })
            return out
        }
        function view(n) {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/SearchView.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const v = createTemporaryObject(c, top, { width: 1200, height: 700, query: "plan", tab: "channels" })
            verify(v)
            chatBackend.searchPageJson = JSON.stringify({ key: v.key, page: { terms: ["plan"], messages: { hits: [] }, people: [], chats: [], channels: channels(n), events: [], files: { hits: [] } } })
            tryVerify(() => v.rowsForTest().length > 0, 2000, "rows")
            return v
        }
        function find(scope, pred) {
            if (!scope) return null
            if (pred(scope)) return scope
            for (const k of scope.children) { const f = find(k, pred); if (f) return f }
            return null
        }
        // The first channel card's Copy link (shown while the card is hovered).
        function copyLink(v) {
            let c = null
            tryVerify(() => !!(c = find(v, i => i.visible && i.objectName === "search-card" && i.height > 0)), 2000, "a channel card")
            mouseMove(c, c.width / 2, c.height / 2)
            let b = null
            tryVerify(() => !!(b = find(c, i => i.visible && i.label === "Copy link" && i.clicked !== undefined)), 2000, "the card's Copy link")
            return b
        }

        function test_copy_link_on_a_channel_result_copies_only() {
            const v = view(1)
            const opens = createTemporaryObject(spyComponent, top, { target: v, signalName: "openChannel" })
            const b = copyLink(v)
            backend.mockCalls = []
            mouseClick(b, b.width / 2, b.height / 2)
            compare(backend.mockRec.calls.filter(x => x[0] === "copyText").length, 1, "copied once")
            compare(opens.count, 0, "the channel doesn't open too")
        }
        function test_a_press_on_a_card_action_that_drags_scrolls_the_results() {
            const v = view(14)
            const opens = createTemporaryObject(spyComponent, top, { target: v, signalName: "openChannel" })
            const b = copyLink(v)
            let f = b
            while (f && f.contentY === undefined) f = f.parent
            verify(f, "the results' list")
            verify(f.contentHeight > f.height, "the results scroll")
            const y0 = f.contentY
            backend.mockCalls = []
            const p = b.mapToItem(top, b.width / 2, b.height / 2)
            mousePress(top, p.x, p.y)
            for (let dy = 10; dy <= 150; dy += 10) mouseMove(top, p.x, p.y - dy, 16)
            mouseRelease(top, p.x, p.y - 150)
            verify(f.contentY > y0 + 40, "the results scrolled: " + y0 + " -> " + f.contentY)
            compare(backend.mockRec.calls.filter(x => x[0] === "copyText").length, 0, "nothing copied")
            compare(opens.count, 0, "nothing opened")
        }

        function test_the_bubbles_close_and_mute_dont_open_the_chat() {
            for (const name of ["Close", "Mute these notifications"]) {
                const b = createTemporaryObject(bubbleComponent, top)
                verify(b)
                b.show({ mri: "8:orgid:a", name: "Ada", text: "Lunch?", guest: false })
                const opens = createTemporaryObject(spyComponent, top, { target: b, signalName: "openChat" })
                let btn = null
                tryVerify(() => !!(btn = find(b, i => i.visible && i.tip === name && i.clicked !== undefined)), 2000, name)
                mouseClick(btn, btn.width / 2, btn.height / 2)
                compare(opens.count, 0, name + " doesn't open the chat")
                tryCompare(b, "opacity", 0, 2000, name + " dismisses the bubble")
            }
        }
    }
}
