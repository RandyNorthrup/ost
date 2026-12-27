// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Teams list card (ListCard.qml, TASK-0782) with its component behaviour
// bound: sections, result items and action buttons render from their
// delegates' own ids and deliver imBack clicks with no unresolved names.
Item {
    id: top
    width: 600
    height: 700

    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }), cardImage: "" }) }
    Component.onCompleted: Backends.core = backend

    TestCase {
        name: "ListCardBound"
        when: windowShown

        readonly property var bad: /ReferenceError|is not defined|Required property|Cannot assign|Unable to assign \[undefined\]|is not a function|Cannot read property/

        function texts(item, out) {
            if (!item || item.visible === false) return out
            if (typeof item.text === "string" && item.text.length > 0) out.push(item.text)
            for (let i = 0; i < item.children.length; i++) texts(item.children[i], out)
            return out
        }

        function test_renders_items_and_buttons_bound() {
            failOnWarning(bad)
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/ListCard.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const card = createTemporaryObject(c, top, {
                content: {
                    title: "Open tasks",
                    items: [
                        { type: "section", title: "Today" },
                        { type: "resultItem", title: "Ship release", subtitle: "Assigned to Ada", tap: { type: "openUrl", value: "https://example.invalid/1" } }
                    ],
                    buttons: [
                        { type: "imBack", title: "Refresh", value: "refresh" }
                    ]
                }
            })
            verify(card)
            const got = []
            card.imBack.connect(b => got.push(b.value))
            const shown = texts(card, [])
            verify(shown.indexOf("Open tasks") >= 0, JSON.stringify(shown))
            verify(shown.indexOf("Today") >= 0, JSON.stringify(shown))
            verify(shown.indexOf("Ship release") >= 0, JSON.stringify(shown))
            verify(shown.indexOf("Assigned to Ada") >= 0, JSON.stringify(shown))
            verify(shown.indexOf("Refresh") >= 0, JSON.stringify(shown))
            card.act(card.buttons[0])
            compare(got, ["refresh"])
        }
    }
}
