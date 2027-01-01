// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A PDF in the file preview (PreviewBody.qml, TASK-1284): the page list over
// PdfPages' stand-in, whose pages are pictures of this file's own (their
// index is a fragment, which a data: address ignores).
Item {
    id: top
    width: 900
    height: 700

    Ost.Theme { id: theme }
    // White, 2 x 1: a page twice as wide as it is high. A PNG, which every Qt
    // reads (SVG is a plugin, which the machine that runs this may not have).
    readonly property string page: "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAAAAADRSSBWAAAAC0lEQVR42mP4/x8AAwAB/2+Bq7YAAAAASUVORK5CYII="
    // Nothing at this address: a page that can't be drawn.
    readonly property string bad: "image://pdfpage/0/"
    readonly property var file: ({ kind: "pdf", path: "file:///nonexistent/ost-preview/a.pdf" })

    Component { id: bodies; Ost.PreviewBody { width: 900; height: 700 } }

    TestCase {
        name: "PreviewPdfPages"
        when: windowShown

        function init() { failOnWarning(/ReferenceError|TypeError|is not defined|Cannot assign|Unable to assign|Cannot read property/) }

        // Everything below `item` for which `is` holds.
        function all(item, is) {
            let found = is(item) ? [item] : []
            for (const c of item.children) found = found.concat(all(c, is))
            return found
        }
        function backend(body) { return Array.from(body.resources).concat(Array.from(body.data)).find(o => o.pageCount !== undefined && o.opening !== undefined) }
        function words(body, text) { return all(body, i => i.text === text && i.visible) }
        function list(body) { return all(body, i => i.pageWidth !== undefined)[0] }
        function open(count, from) {
            const body = createTemporaryObject(bodies, top, { preview: top.file })
            const pdf = backend(body)
            compare(pdf.source, top.file.path)
            pdf.pages = from
            pdf.pageCount = count
            return body
        }

        function test_pages_keep_their_width_ratio_and_gap() {
            const body = open(40, top.page + "#")
            const view = list(body)
            verify(view.visible)
            compare(view.count, 40)
            compare(view.spacing, 10)
            compare(body.pageCount, 40)
            const first = view.itemAtIndex(0)
            tryCompare(first, "height", 409)
            compare(first.children[0].width, 818)
            compare(first.children[0].sourceSize.width, 1636)
            compare(first.children[0].source.toString().slice(-2), "#0")
            compare(words(body, "PAGE 1 OF 40").length, 1)
            compare(words(body, "No preview available").length, 0)
            view.positionViewAtIndex(20, ListView.Beginning)
            tryVerify(() => words(body, "PAGE 21 OF 40").length === 1)
            // Only the pages near the view are held.
            verify(all(view.contentItem, i => i.sourceSize !== undefined && i.asynchronous && i.width === 818).length < 10)
        }

        function test_a_page_that_cant_be_drawn_says_so_and_the_others_stay() {
            const body = open(3, top.page + "#")
            const view = list(body)
            tryCompare(view.itemAtIndex(0), "height", 409)
            tryVerify(() => !!view.itemAtIndex(1))
            ignoreWarning(/Invalid image provider|Failed to get image/)
            view.itemAtIndex(1).children[0].source = top.bad + "1"
            tryVerify(() => words(view, "No preview available").length === 1)
            compare(words(view.itemAtIndex(1), "No preview available").length, 1)
            compare(view.itemAtIndex(0).children[0].status, Image.Ready)
            verify(view.visible)
            compare(view.count, 3)
        }

        function test_failed_is_the_no_preview_state_and_the_next_file_opens() {
            const body = open(3, top.page + "#")
            const pdf = backend(body)
            pdf.failed = true
            verify(!list(body).visible)
            compare(list(body).count, 0)
            const none = findChild(body, "noPreview")
            verify(none.visible)
            compare(words(body, "No preview available").length, 1)
            // The next file: PdfPages starts afresh.
            body.preview = { kind: "pdf", path: "file:///nonexistent/ost-preview/b.pdf" }
            compare(pdf.source, "file:///nonexistent/ost-preview/b.pdf")
            pdf.failed = false
            verify(!none.visible)
            compare(list(body).count, 3)
        }

        // As before: a damaged file, an empty one or one with a password has
        // no pages and says nothing.
        function test_a_file_that_cant_be_read_has_an_empty_list() {
            const body = open(0, "")
            verify(list(body).visible)
            verify(!findChild(body, "noPreview").visible)
            compare(words(body, "PAGE 1 OF 0").length, 1)
        }

        function test_opening_waits_as_loading_does() {
            const body = open(0, "")
            const busy = all(body, i => i.running !== undefined && i.contentItem !== undefined)[0]
            verify(!busy.running)
            backend(body).opening = true
            verify(busy.running && busy.visible)
            verify(!list(body).visible)
        }

        function test_only_a_pdf_has_a_process_and_closing_ends_it() {
            const body = createTemporaryObject(bodies, top)
            const pdf = backend(body)
            for (const other of [null, { kind: "text", text: "a" }, { kind: "image", path: "" }, { kind: "none" }]) {
                body.preview = other
                compare(pdf.source, "")
                verify(!list(body).visible)
            }
            body.preview = top.file
            compare(pdf.source, top.file.path)
            body.preview = null
            compare(pdf.source, "")
        }
    }
}
