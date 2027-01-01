// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// An Adaptive Card's Fluent icon: its drawings come from the engine
// (backend.cardIcon), at once when kept, else when emoticonsVersion says
// they landed; the card asks for nothing on the network itself. Read back
// from the drawn picture. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 480; height: 200

    Ost.Theme { id: theme }
    Backend { id: backend }
    ChatBackend { id: chatBackend }
    AppHostBackend { id: appHostBackend }
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend; Backends.appHost = appHostBackend }
    Component { id: cardC; Ost.AdaptiveCard { width: 448 } }

    // An icon that fills its whole square.
    readonly property string square: JSON.stringify({ regular: { "20": ["M0 0h20v20H0z"] } })

    TestCase {
        name: "CardIcon"
        when: windowShown
        // What cardIcon answers, by name.
        property var kept: ({})
        function init() {
            kept = ({})
            backend.mockReturns = ({ cardIcon: name => kept[name] || "" })
            backend.mockCalls = []
        }
        function asked() { return backend.mockCalls.filter(c => c[0] === "cardIcon").map(c => c[1]) }
        property Item card: null
        function show(name) {
            card = createTemporaryObject(cardC, root)
            card.content = { type: "AdaptiveCard", version: "1.5", body: [{ type: "Icon", name: name, size: "xxLarge", color: "Attention" }] }
        }
        // The card's icon item and the solid red in the middle of it.
        function icon(name) {
            const find = i => {
                if (i.Accessible && i.Accessible.role === Accessible.Graphic && i.Accessible.name === name) return i
                for (const c of i.children) { const f = find(c); if (f) return f }
                return null
            }
            return find(card)
        }
        function drawn(name) {
            const i = icon(name)
            if (!i) return false
            const c = grabImage(i).pixel(48, 48)
            return c.a > 0.9 && c.r - Math.max(c.g, c.b) > 0.2
        }

        function test_a_kept_icon_shows_at_once() {
            kept["KeptSquare"] = root.square
            show("KeptSquare")
            tryVerify(() => drawn("KeptSquare"))
            compare(asked()[0], "KeptSquare")
        }
        function test_an_icon_shows_when_it_lands() {
            show("LateSquare")
            tryVerify(() => asked().length > 0)
            wait(100)
            verify(!drawn("LateSquare"), "nothing yet")
            kept["LateSquare"] = root.square
            backend.emoticonsVersion += 1
            tryVerify(() => drawn("LateSquare"))
        }
        function test_an_answer_that_is_no_drawing_shows_nothing_data() {
            return [
                { tag: "a page", name: "APage", text: "<html></html>" },
                { tag: "null", name: "Null", text: "null" },
                { tag: "no styles", name: "NoStyles", text: "{}" },
                { tag: "no sizes", name: "NoSizes", text: '{"regular":{}}' },
                { tag: "a text for the paths", name: "NoPaths", text: '{"regular":{"20":"x"}}' },
                { tag: "a text for the sizes", name: "TextSizes", text: '{"regular":"x"}' },
            ]
        }
        function test_an_answer_that_is_no_drawing_shows_nothing(row) {
            failOnWarning(/TypeError/)
            kept[row.name] = row.text
            show(row.name)
            tryVerify(() => asked().length > 0)
            wait(100)
            verify(!drawn(row.name))
        }
    }
}
