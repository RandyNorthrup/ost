// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Post file attachment grid (PostFiles.qml, TASK-0782) with its component
// behaviour bound: single-file and multi-file grids lay out FileCards from
// their delegate's id and report geometry via cardsForTest() with no warnings.
Item {
    id: top
    width: 800
    height: 500

    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }), fileThumbnail: "" }) }
    FilesBackend { id: filesBackend }
    Component.onCompleted: {
        Backends.core = backend
        Backends.files = filesBackend
    }

    TestCase {
        name: "PostFilesBound"
        when: windowShown

        readonly property var bad: /ReferenceError|is not defined|Required property|Cannot assign|Unable to assign \[undefined\]|is not a function|Cannot read property/

        function test_single_and_multiple_files_bound() {
            failOnWarning(bad)
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/PostFiles.qml"))
            compare(c.status, Component.Ready, c.errorString())

            const single = createTemporaryObject(c, top, {
                width: 600,
                files: [{ name: "spec.pdf", file_type: "pdf", object_url: "https://example.invalid/spec.pdf" }]
            })
            verify(single)
            compare(single.cards.length, 1)
            compare(single.several, false)
            const one = single.cardsForTest()
            compare(one.length, 1)
            compare(one[0].name, "spec.pdf")
            verify(one[0].height > 0)

            const multi = createTemporaryObject(c, top, {
                width: 600,
                files: [
                    { name: "one.docx", file_type: "docx", object_url: "https://example.invalid/one.docx" },
                    { name: "two.xlsx", file_type: "xlsx", object_url: "https://example.invalid/two.xlsx" },
                    { name: "ignored", file_type: "deeplink", object_url: "https://example.invalid/tab" }
                ]
            })
            verify(multi)
            compare(multi.cards.length, 2)
            compare(multi.several, true)
            const two = multi.cardsForTest()
            compare(two.length, 2)
            compare(two[0].name, "one.docx")
            compare(two[1].name, "two.xlsx")
        }
    }
}
