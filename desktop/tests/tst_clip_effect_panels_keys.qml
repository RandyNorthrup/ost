// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The clip recorder's effect drawers by keyboard (ClipEffectPanels.qml,
// TASK-0857): each row of tabs, carousel and grid of pictures is one Tab stop
// with the arrows inside, Enter or Space acts once, the colour bar takes the
// arrows, what has the focus is scrolled into view, and Esc goes back or
// closes the drawer, the focus back on what had it. Offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 900
    height: 700

    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }) }) }
    Component.onCompleted: { Backends.core = backend }
    Ost.Theme { id: theme }

    Component {
        id: hostC
        Item {
            width: 900; height: 700
            property alias before: beforeStop
            property alias fx: state
            property alias panels: effectPanels
            Item { id: beforeStop; objectName: "before"; activeFocusOnTab: true }
            Ost.ClipEffectsState { id: state }
            Ost.ClipCatalog { id: effects }
            Ost.ClipEffectPanels {
                id: effectPanels
                property int uploads: 0
                width: 800; height: 584
                fx: state; catalog: effects
                onUploadBackdrop: uploads++
            }
            Item { objectName: "after"; activeFocusOnTab: true }
        }
    }

    TestCase {
        name: "ClipEffectPanelsKeys"
        when: windowShown

        function init() { failOnWarning(/^(?![\s\S]*Invalid image provider: image:\/\/fluent)/) }
        function focused() { return top.Window.activeFocusItem }
        function nameOf(a) { return a ? String(a.Accessible.name) || a.objectName : "" }
        /// Fluent's outline shows on `a`.
        function ringed(a) { return a.children.some(c => c.visible && c.border && c.border.width === 2 && c.color.a === 0) }
        /// The focus is on `name`, with its outline.
        function on(name, why) {
            compare(nameOf(focused()), name, why)
            if (focused().objectName !== name) verify(ringed(focused()), "the outline on " + name)
        }

        function pictures(what, n) {
            const out = []
            for (let i = 0; i < n; i++) out.push({ name: what + " " + i, url: "https://example.com/" + what + i, thumb: "", kind: "image", width: 160, height: 90 })
            return out
        }
        function make(drawer) {
            const h = createTemporaryObject(hostC, top)
            verify(h)
            h.before.forceActiveFocus()
            if (drawer) h.fx.drawer = drawer
            waitForRendering(h.panels)
            return h
        }
        function tabs(n) { for (let i = 0; i < n; i++) keyClick(Qt.Key_Tab) }
        /// The focused item is inside each scrolling part it is in.
        function inView() {
            const a = focused()
            for (let p = a.parent; p; p = p.parent) {
                if (p.contentX === undefined || p.contentWidth === undefined) continue
                const at = a.mapToItem(p, 0, 0)
                verify(at.x >= -0.5 && at.x + a.width <= p.width + 0.5, nameOf(a) + " in view across, at " + at.x)
                verify(at.y >= -0.5 && at.y + a.height <= p.height + 0.5, nameOf(a) + " in view down, at " + at.y)
            }
        }

        function test_filter_carousel() {
            const h = make("filter")
            for (const n of ["Previous options", "Clear filters", "Next options", "after"]) { keyClick(Qt.Key_Tab); on(n) }
            keyClick(Qt.Key_Backtab)
            keyClick(Qt.Key_Backtab)
            on("Clear filters")
            keyClick(Qt.Key_Right)
            on("Lift")
            keyClick(Qt.Key_Return)
            compare(h.fx.filter, 0)
            verify(focused().Accessible.selected)
            keyClick(Qt.Key_End)
            on("Pixelated")
            inView()
            keyClick(Qt.Key_Left)
            inView()
            keyClick(Qt.Key_Space)
            compare(h.fx.filter, h.panels.catalog.filters.length - 2)
            keyClick(Qt.Key_Escape)
            compare(h.fx.drawer, "")
            on("after", "the stop it was on before the drawer")
            h.before.forceActiveFocus()
            h.fx.drawer = "filter"
            tabs(2)
            on("Bricks", "opened again: on the one chosen")
            inView()
            keyClick(Qt.Key_Home)
            keyClick(Qt.Key_Space)
            compare(h.fx.filter, -1)
        }
        function test_frame_and_board() {
            const h = make("frame")
            tabs(2)
            on("Clear frame")
            keyClick(Qt.Key_Right)
            keyClick(Qt.Key_Space)
            compare(h.fx.frame, 0)
            keyClick(Qt.Key_Escape)
            h.fx.drawer = "board"
            tabs(2)
            on("Clear boards")
            keyClick(Qt.Key_Right)
            keyClick(Qt.Key_Return)
            compare(h.fx.board, 0)
            tabs(2)
            verify(nameOf(focused()).startsWith("The camera is"), "the split's slider")
            keyClick(Qt.Key_Right)
            fuzzyCompare(h.fx.boardRatio, 0.51, 0.001)
        }
        function test_draw_colour_bar() {
            const h = make("draw")
            keyClick(Qt.Key_Tab)
            compare(nameOf(focused()), "Color picker")
            compare(focused().Accessible.role, Accessible.Slider)
            const steps = [[Qt.Key_Right, 0.46], [Qt.Key_Left, 0.45], [Qt.Key_PageUp, 0.55], [Qt.Key_Down, 0.54], [Qt.Key_Home, 0], [Qt.Key_Left, 0], [Qt.Key_End, 1]]
            for (const [k, v] of steps) { keyClick(k); fuzzyCompare(h.fx.inkValue, v, 0.0001) }
            mouseClick(focused(), focused().width / 4, 15)
            fuzzyCompare(h.fx.inkValue, 0.25, 0.01)
            keyClick(Qt.Key_Tab)
            compare(nameOf(focused()), "4 pixels")
        }
        function test_photo() {
            const h = make("photo")
            keyClick(Qt.Key_Tab)
            on("Choose image file to upload")
            const dialog = Array.from(h.panels.data).find(o => o.fileMode !== undefined && String(o).indexOf("FileDialog") >= 0)
            verify(dialog)
            keyClick(Qt.Key_Return)
            tryCompare(dialog, "visible", true)
            tryVerify(() => nameOf(focused()) !== "Choose image file to upload", 5000, "the dialog has the focus")
            dialog.close()
            tryCompare(dialog, "visible", false)
            // (Offscreen the dialog is a window of its own, and no window
            // manager activates this one again.)
            top.Window.window.requestActivate()
            tryVerify(() => nameOf(focused()) === "Choose image file to upload")
        }
        // Its outline must not move it: the words stay where they were, once
        // a frame has been laid out with it.
        function test_see_more_stays_in_place_with_the_focus() {
            const h = make("backdrop")
            backend.hubbleResults("bd-home", JSON.stringify([pictures("Image", 30), pictures("Video", 3)]))
            waitForRendering(h.panels)
            tabs(3)
            const more = focused()
            on("See more Images")
            const text = i => i.text === "See more" ? i : Array.from(i.children).reduce((f, c) => f || text(c), null)
            const place = () => { const at = text(more).mapToItem(h.panels, 0, 0); return [Math.round(at.x), Math.round(at.y), Math.round(more.width)] }
            keyClick(Qt.Key_Backtab)
            verify(!more.activeFocus)
            waitForRendering(h.panels)
            const was = place()
            verify(was[2] > 50, "as wide as its words: " + was)
            keyClick(Qt.Key_Tab)
            verify(more.activeFocus)
            waitForRendering(h.panels)
            compare(place(), was)
        }
        function test_backdrops() {
            const h = make("backdrop")
            backend.hubbleResults("bd-home", JSON.stringify([pictures("Image", 30), pictures("Video", 3)]))
            waitForRendering(h.panels)
            keyClick(Qt.Key_Tab)
            on("Images tab")
            keyClick(Qt.Key_Right)
            on("Videos tab")
            keyClick(Qt.Key_Tab)
            on("None")
            keyClick(Qt.Key_Right)
            keyClick(Qt.Key_Return)
            compare(h.panels.uploads, 1)
            keyClick(Qt.Key_Right)
            keyClick(Qt.Key_Space)
            compare(h.fx.backdrop.kind, "blur")
            keyClick(Qt.Key_Tab)
            on("See more Images")
            keyClick(Qt.Key_Tab)
            on("Add Image 0 backdrop.")
            inView()
            keyClick(Qt.Key_Right)
            on("Add Image 1 backdrop.")
            const x = focused().mapToItem(h.panels, 0, 0).x, y = focused().mapToItem(focused().parent.parent, 0, 0).y
            keyClick(Qt.Key_Down)
            fuzzyCompare(focused().mapToItem(h.panels, 0, 0).x, x, 30, "the picture under it")
            verify(focused().mapToItem(focused().parent.parent, 0, 0).y > y)
            inView()
            keyClick(Qt.Key_Up)
            on("Add Image 1 backdrop.")
            keyClick(Qt.Key_Return)
            compare(h.fx.backdrop.name, "Image 1")
            keyClick(Qt.Key_Tab)
            on("Add Video 0 backdrop.")
            inView()
            for (let i = 0; i < 2; i++) keyClick(Qt.Key_Backtab)
            on("See more Images")
            keyClick(Qt.Key_Space)
            compare(h.panels.bdMore, "images")
            on("Add Image 0 backdrop.", "See more goes, the keyboard goes on in the pictures")
            keyClick(Qt.Key_End)
            on("Add Image 29 backdrop.")
            waitForRendering(h.panels)
            inView()
            keyClick(Qt.Key_Escape)
            compare(h.panels.bdMore, "")
            compare(h.fx.drawer, "backdrop")
            verify(focused().cursorPosition !== undefined, "on the search box")
            keyClick(Qt.Key_Escape)
            compare(h.fx.drawer, "")
            on("before")
        }
        function test_stickers() {
            const h = make("stickers")
            backend.hubbleResults("st-home", JSON.stringify([pictures("Smile", 40), pictures("Cat", 2)]))
            waitForRendering(h.panels)
            tabs(2)
            on("Smilies tab")
            keyClick(Qt.Key_End)
            on("Symbols tab")
            inView()
            tabs(2)
            on("See more Smilies")
            keyClick(Qt.Key_Tab)
            verify(nameOf(focused()).startsWith("Add Smile 0 sticker"))
            keyClick(Qt.Key_Down)
            verify(focused().index > 5, "the row below")
            compare(focused().x, 0)
            keyClick(Qt.Key_Tab)
            verify(nameOf(focused()).startsWith("Add Cat 0 sticker"))
            keyClick(Qt.Key_Return)
            compare(h.fx.items.length, 1)
            compare(h.fx.drawer, "", "the drawer closes")
            on("before")
        }
        function test_text_menus() {
            const h = make()
            h.fx.add({ kind: "text", text: "Hi", style: "classic", fill: "#fcfcfc", stroke: "", shadow: "", bg: "", cx: 0, cy: 0, w: 10, h: 10 })
            h.fx.drawer = "font"
            keyClick(Qt.Key_Tab)
            on("Classic")
            keyClick(Qt.Key_Right)
            keyClick(Qt.Key_Return)
            compare(h.fx.items[0].style, "compact")
            keyClick(Qt.Key_Escape)
            on("before")
            h.fx.drawer = "background"
            keyClick(Qt.Key_Tab)
            on("Remove color")
            keyClick(Qt.Key_Right)
            on("Gray white")
            keyClick(Qt.Key_Space)
            compare(h.fx.items[0].bg, "#fcfcfc")
            keyClick(Qt.Key_End)
            on("Custom")
            keyClick(Qt.Key_Home)
            keyClick(Qt.Key_Return)
            compare(h.fx.items[0].bg, "")
            keyClick(Qt.Key_Escape)
            h.fx.drawer = "color"
            keyClick(Qt.Key_Tab)
            on("Gray white", "opened again: from its first")
        }
    }
}
