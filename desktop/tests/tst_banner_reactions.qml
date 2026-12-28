// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import QtQuick.Controls
import com.ost.desktop
import "../qml" as Ost

// A notification's quick reactions say which one each is (TASK-1310): their
// names read the key from the row around them, which has none, so a screen
// reader heard "React with undefined" for all of them. Offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 400
    height: 300

    Ost.Theme { id: theme }
    Backend {
        id: backend
        // (The Rust side's names; a skin tone is part of the key only.)
        mockReturns: ({ emoticonName: key => ({ yes: "Like", heart: "Heart", laugh: "Laugh", surprised: "Surprised", rocket: "Rocket" })[String(key).split("-tone")[0]] || "" })
    }
    ChatBackend { id: chatBackend }
    SettingsBackend { id: settingsBackend }
    Component.onCompleted: {
        Backends.core = backend
        Backends.chat = chatBackend
        Backends.settings = settingsBackend
    }

    Component { id: bannersComponent; Ost.NotificationBanners { } }

    TestCase {
        name: "BannerReactions"
        when: windowShown

        function buttons(it) {
            let out = []
            for (const c of it.children) {
                if (!c.visible) continue
                if (c.Accessible.role === Accessible.Button) out.push(c)
                out = out.concat(buttons(c))
            }
            return out
        }
        function test_each_reaction_says_its_name_data() {
            return [
                { tag: "Teams' four", quick: "", tone: 0, compact: false, names: ["Like emoji", "Heart emoji", "Laugh emoji", "Surprised emoji"] },
                { tag: "a skin tone", quick: "", tone: 3, compact: true, names: ["Like emoji", "Heart emoji", "Laugh emoji", "Surprised emoji"] },
                { tag: "one's own", quick: JSON.stringify(["rocket", "yes", "heart"]), tone: 0, compact: false, names: ["Rocket emoji", "Like emoji", "Heart emoji"] }
            ]
        }
        function test_each_reaction_says_its_name(row) {
            backend.quickReactionsJson = row.quick
            backend.skinTone = row.tone
            const b = createTemporaryObject(bannersComponent, top)
            b.add({ id: "br-1", kind: "standard", title: "Lee Gu", text: "Hi", chatId: "19:reactions@unq.gbl.spaces", messageId: "1",
                    senderMri: "", senderName: "Lee Gu", quickReply: true, seconds: 120, silent: true })
            b.compact = row.compact
            tryVerify(() => buttons(b.contentItem).some(i => i.Accessible.name === "Send reaction"), 2000, "Send reaction shows")
            // (The menu opens under the pointer, as in Teams.)
            const open = buttons(b.contentItem).find(i => i.Accessible.name === "Send reaction")
            let step = 0
            tryVerify(() => { mouseMove(open, 8 + step++ % 8, open.height / 2); return open.open }, 2000, "the menu opens")
            const menu = b.Overlay.overlay
            tryVerify(() => buttons(menu).length === row.names.length, 2000, "the reactions are open")
            compare(buttons(menu).map(i => i.Accessible.name), row.names)
        }
    }
}
