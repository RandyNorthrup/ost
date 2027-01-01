// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// ConnectorCard's facts column (ConnectorCard.qml): measuring multiple fact
// names inside the `names` binding must align values at the widest fact name
// plus 10 px without triggering a Binding loop on `names` (TASK-0782).
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 600
    height: 500

    Ost.Theme { id: theme }
    QtObject {
        id: backend
        property int emoticonsVersion: 0
        function linkHref(url) { return /^https?:\/\//.test(url) ? url : "" }
        function openExternal(url) {}
        function cardImage(url) { return "" }
        function safeCardHtml(h) { return h }
    }
    Component.onCompleted: { Backends.core = backend }

    TextMetrics { id: mShort; font.family: theme.font; font.pixelSize: 14; font.weight: Font.DemiBold; text: "Status" }
    TextMetrics { id: mLong; font.family: theme.font; font.pixelSize: 14; font.weight: Font.DemiBold; text: "Assigned reviewer" }
    TextMetrics { id: mUpdated; font.family: theme.font; font.pixelSize: 14; font.weight: Font.DemiBold; text: "Deployment environment" }

    TestCase {
        name: "ConnectorCardFactsLoop"
        when: windowShown

        function findText(item, exact) {
            if (!item) return null
            if (item.text !== undefined && String(item.text) === exact) return item
            const kids = item.children || []
            for (let i = 0; i < kids.length; i++) {
                const hit = findText(kids[i], exact)
                if (hit) return hit
            }
            return null
        }

        function test_multiple_facts_measure_without_binding_loop() {
            failOnWarning(/Binding loop detected/)

            const c = Qt.createComponent(Qt.resolvedUrl("../qml/ConnectorCard.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const card = createTemporaryObject(c, root, {
                cardWidth: 452,
                content: {
                    title: "Build report",
                    sections: [
                        {
                            facts: [
                                { name: "Status", value: "Passed" },
                                { name: "Assigned reviewer", value: "Alice" }
                            ]
                        },
                        {
                            facts: [
                                { name: "Branch", value: "main" },
                                { name: "Commit", value: "abc1234" }
                            ]
                        }
                    ]
                }
            })
            verify(card !== null, "ConnectorCard created")

            let statusLabel = null
            tryVerify(() => { statusLabel = findText(card, "Status"); return statusLabel !== null }, 3000, "first fact name rendered")
            const factRow = statusLabel.parent
            const valCol = factRow.children[1]
            const expectedW = Math.max(mShort.advanceWidth, mLong.advanceWidth)
            fuzzyCompare(valCol.x, expectedW + 10, 0.5, "fact value x equals widest fact name advanceWidth + 10")

            // Updating facts recomputes the column width cleanly.
            card.content = {
                title: "Build report",
                sections: [{
                    facts: [
                        { name: "Status", value: "Running" },
                        { name: "Deployment environment", value: "Staging" }
                    ]
                }]
            }
            let updatedValX = 0
            tryVerify(() => {
                const lbl = findText(card, "Deployment environment")
                if (!lbl) return false
                updatedValX = lbl.parent.children[1].x
                return Math.abs(updatedValX - (mUpdated.advanceWidth + 10)) < 0.5
            }, 3000, "updated fact column widens to new widest name + 10")
        }
    }
}
