// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Personal chat Photos tab (PersonalPhotosTab.qml, TASK-0782) with its
// component behaviour bound: day headings and photo tiles render from their
// delegates' ids with no unresolved names or warnings.
Item {
    id: top
    width: 600
    height: 500

    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }), picture: "" }) }
    FilesBackend { id: filesBackend }
    Component.onCompleted: {
        Backends.core = backend
        Backends.files = filesBackend
    }

    TestCase {
        name: "PersonalPhotosTabBound"
        when: windowShown

        readonly property var bad: /ReferenceError|is not defined|Required property|Cannot assign|Unable to assign \[undefined\]|is not a function|Cannot read property/

        function texts(item, out) {
            if (!item || item.visible === false) return out
            if (typeof item.text === "string" && item.text.length > 0) out.push(item.text)
            for (let i = 0; i < item.children.length; i++) texts(item.children[i], out)
            return out
        }

        function test_renders_day_groups_and_tiles_bound() {
            failOnWarning(bad)
            filesBackend.mockCalls = []
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/PersonalPhotosTab.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const tab = createTemporaryObject(c, top, {
                width: 560,
                height: 460,
                chatId: "19:photos@thread.v2",
                dayLabel: t => t === "2026-12-26" ? "Today" : "Earlier"
            })
            verify(tab)
            const ask = filesBackend.mockCalls.find(call => call[0] === "driveAction" && String(call[1]).endsWith("personal_photos"))
            verify(!!ask, JSON.stringify(filesBackend.mockCalls))
            filesBackend.driveActionDone(ask[1], JSON.stringify({
                chat: "19:photos@thread.v2",
                base: 0,
                more: false,
                photos: [
                    { name: "beach.png", preview_url: "https://example.invalid/p1", time: "2026-12-26", message_id: "1", sender: "Ada", width: 400, height: 300 },
                    { name: "hill.png", preview_url: "https://example.invalid/p2", time: "2026-12-20", message_id: "2", sender: "Bob", width: 400, height: 300 }
                ]
            }), "")
            compare(tab.groups.length, 2)
            compare(tab.stateForTest().photos.length, 2)
            const shown = texts(tab, [])
            verify(shown.indexOf("Today") >= 0, JSON.stringify(shown))
            verify(shown.indexOf("Earlier") >= 0, JSON.stringify(shown))
        }
    }
}
