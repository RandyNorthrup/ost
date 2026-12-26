// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The accounts hub's missed call (TASK-1207 #3): its Call button calls the
// person back and its Chat button opens a chat with them, once each; the
// entry's own tap (open it in its account) doesn't run as well. A click
// elsewhere on the entry still opens it. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1200
    height: 800

    Ost.Theme { id: theme }
    Backend { id: backend }
    Component.onCompleted: {
        Backends.core = backend
        backend.mockReturns = {
            hubStamp: "1",
            pinnedOrgsJson: "[]",
            otherAccountsHubJson: JSON.stringify([{ profile: "p2", upn: "test@contoso.example", name: "Contoso", running: true, missed: 1,
                items: [{ kind: "activity", activity: "missedCall", actorOid: "0e1a0000-0000-4000-8000-0000000e0a01", actorName: "Ann Lee",
                          title: "Ann Lee", subtitle: "Missed call", time: "10:02" }] }])
        }
    }

    Ost.MtmaHub { id: hub; x: 0; y: 100; width: 68; height: 600 }

    TestCase {
        name: "NestedTapsCalls"
        when: windowShown

        function find(item, pred) {
            if (!item) return null
            if (pred(item)) return item
            for (const k of item.children) { const f = find(k, pred); if (f) return f }
            return null
        }
        function opened() { return backend.mockRec.calls.filter(c => c[0] === "openInAccount").map(c => c[2]) }
        function button(label) {
            let t = null
            tryVerify(() => !!(t = find(top.Window.contentItem, i => i.visible && i.text === label && i.parent && i.parent.modelData === label)), 3000, label + " shown")
            return t.parent
        }
        function init() { hub.show(); tryVerify(() => hub.open, 2000, "the hub open"); backend.mockCalls = [] }
        function cleanup() { hub.closeMenusForTest() }

        function test_call_back_calls_only() {
            const b = button("Call")
            mouseClick(b, b.width / 2, b.height / 2)
            compare(opened(), ["callback:0e1a0000-0000-4000-8000-0000000e0a01"])
        }
        function test_chat_opens_the_chat_only() {
            const b = button("Chat")
            mouseClick(b, b.width / 2, b.height / 2)
            compare(opened(), ["chatwith:0e1a0000-0000-4000-8000-0000000e0a01"])
        }
        function test_the_entry_elsewhere_opens_it() {
            const b = button("Call")
            let en = b
            while (en && en.callBack === undefined) en = en.parent
            verify(en, "the entry")
            mouseClick(en, 20, 12)
            compare(opened(), ["chatwith:0e1a0000-0000-4000-8000-0000000e0a01"], "the entry opens its chat with Ann (pick)")
        }
    }
}
