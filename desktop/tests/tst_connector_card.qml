// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Office 365 connector card (ConnectorCard.qml, TASK-0782) with its component
// behaviour bound: title, markdown paragraphs, bullet lists, activity fields
// and facts all draw from their delegates' own ids with no unresolved names,
// and a section's pictures from theirs.
Item {
    id: top
    width: 600
    height: 800

    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }), cardImage: "", safeCardHtml: h => h }) }
    Component.onCompleted: Backends.core = backend

    TestCase {
        name: "ConnectorCardBound"
        when: windowShown

        readonly property var bad: /ReferenceError|is not defined|Required property|Cannot assign|Unable to assign \[undefined\]|is not a function|Cannot read property/

        function texts(item, out) {
            if (!item || item.visible === false) return out
            if (typeof item.text === "string" && item.text.length > 0) out.push(item.text)
            for (let i = 0; i < item.children.length; i++) texts(item.children[i], out)
            return out
        }

        function test_renders_sections_lists_and_facts_bound() {
            failOnWarning(bad)
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/ConnectorCard.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const card = createTemporaryObject(c, top, {
                content: {
                    title: "Build status",
                    themeColor: "0076D7",
                    text: "Summary line",
                    sections: [{
                        title: "Details",
                        activityTitle: "CI pipeline",
                        activitySubtitle: "main branch",
                        text: "Checks:\n- Unit tests\n- Lint",
                        facts: [
                            { name: "Status", value: "**Passed**" }
                        ]
                    }]
                }
            })
            verify(card)
            verify(card.height > 80)
            const shown = texts(card, []).join("\n")
            verify(shown.indexOf("Build status") >= 0, shown)
            verify(shown.indexOf("Summary line") >= 0, shown)
            verify(shown.indexOf("Unit tests") >= 0, shown)
            verify(shown.indexOf("Lint") >= 0, shown)
            verify(shown.indexOf("Status") >= 0 && shown.indexOf("<b>Passed</b>") >= 0, shown)
        }

        function pictures(item, out) {
            if (item.fillMode !== undefined && item.width === 160 && item.visible) out.push(item)
            for (let i = 0; i < item.children.length; i++) pictures(item.children[i], out)
            return out
        }
        function test_a_sections_pictures_are_drawn_bound() {
            failOnWarning(bad)
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/ConnectorCard.qml"))
            const card = createTemporaryObject(c, top, {
                content: { title: "Photos", sections: [{ title: "Two", images: [{ image: "https://example.invalid/a.png", title: "The first" }, { image: "https://example.invalid/b.png" }] }] }
            })
            verify(card)
            const pics = pictures(card, [])
            compare(pics.map(p => p.Accessible.name), ["The first", ""])
            compare(pics.map(p => [p.x, p.width, p.height]), [[0, 160, 120], [170, 160, 120]])
            compare(backend.mockCalls.filter(m => m[0] === "cardImage").map(m => m[1]).sort(),
                    ["https://example.invalid/a.png", "https://example.invalid/b.png"], "each asked for by its own address")
        }
    }
}
