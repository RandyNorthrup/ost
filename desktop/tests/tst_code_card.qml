// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Teams' code block and plain <pre> box (CodeCard.qml, TASK-0782) with its
// component behaviour bound: headered lines draw their line numbers and code
// from the delegate's id and plain boxes render with no unresolved names.
Item {
    id: top
    width: 700
    height: 400

    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }) }) }
    Component.onCompleted: Backends.core = backend

    TestCase {
        name: "CodeCardBound"
        when: windowShown

        readonly property var bad: /ReferenceError|is not defined|Required property|Cannot assign|Unable to assign \[undefined\]|is not a function|Cannot read property/

        function texts(item, out) {
            if (!item || item.visible === false) return out
            if (typeof item.text === "string" && item.text.length > 0) out.push(item.text)
            for (let i = 0; i < item.children.length; i++) texts(item.children[i], out)
            return out
        }

        function test_headered_and_plain_code_cards_bound() {
            failOnWarning(bad)
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/CodeCard.qml"))
            compare(c.status, Component.Ready, c.errorString())

            const card = createTemporaryObject(c, top, {
                maxWidth: 500,
                code: { name: "Rust", lang: "rust", text: "let a = 1;\nlet b = 2;" }
            })
            verify(card)
            const shown = texts(card, [])
            verify(shown.indexOf("Rust") >= 0, JSON.stringify(shown))
            verify(shown.indexOf("1") >= 0, JSON.stringify(shown))
            verify(shown.indexOf("2") >= 0, JSON.stringify(shown))
            verify(shown.indexOf("let a = 1;") >= 0, JSON.stringify(shown))
            verify(shown.indexOf("let b = 2;") >= 0, JSON.stringify(shown))

            const plain = createTemporaryObject(c, top, {
                maxWidth: 500,
                code: { header: false, text: "plain line" }
            })
            verify(plain)
            compare(plain.plain, true)
            const plainShown = texts(plain, [])
            verify(plainShown.indexOf("plain line") >= 0, JSON.stringify(plainShown))
        }
    }
}
