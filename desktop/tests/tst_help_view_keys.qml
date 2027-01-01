// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import com.ost.desktop
import "../qml" as Ost

// Help by keyboard (HelpView.qml, TASK-0857), as the web page it stands for:
// every link and button is a Tab stop in reading order, once each (a card's
// picture is the mouse's alone), the page scrolling along; a link opened
// takes its page away, and the keyboard goes on from Previous page. Real key
// events, offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1000
    height: 700

    Ost.Theme { id: theme }
    Backend { id: backend }
    Component.onCompleted: Backends.core = backend

    Rectangle { id: before; objectName: "before"; width: 20; height: 20; activeFocusOnTab: true }
    Loader {
        id: made
        active: false
        y: 30; width: 946; height: 600
        sourceComponent: Ost.HelpView {}
    }
    Rectangle { id: after; objectName: "after"; y: 660; width: 20; height: 20; activeFocusOnTab: true }

    KeyTestCase {
        id: t
        name: "HelpViewKeys"
        scene: top
        readonly property var v: made.item

        readonly property var library: [
            { id: "get-started", title: "Get started", description: "First steps", articles: [
                { id: "get-started/a", category: "get-started", title: "First article", description: "One", body: "Text", featured: true },
                { id: "get-started/b", category: "get-started", title: "Second article", description: "Two", body: "Text" }] },
            { id: "chat", title: "Chat", description: "Messages", articles: [] }
        ]
        readonly property var nav: ["Home", "Search help", "Search"]
        readonly property var home: ["Learn how: Find anything in a chat", "Send feedback: Tell us what you think",
            "Get started: Find your way around OST", "Get started", "Chat", "First article"]

        function init() {
            guard()
            backend.mockReturns = ({ helpLibrary: JSON.stringify(library), feedbackLink: "https://example.com",
                                     helpSearch: q => JSON.stringify(q === "second" ? [library[0].articles[1]] : []) })
            made.active = false
            made.active = true
            waitForRendering(v)
            backend.mockCalls = []
            before.forceActiveFocus()
        }
        /// Tab through these; the search box shows its own line, no outline.
        function walkTabs(names) {
            for (const n of names) {
                keyClick(Qt.Key_Tab)
                if (n === "Search help") onStop(n)
                else on(n, "Tab")
            }
        }

        function test_home_in_reading_order_each_link_once() {
            walkTabs(["More Help actions"].concat(nav, home))
            const y = focused().mapToItem(v, 0, 0).y
            verify(y >= 61 && y + focused().height <= v.height, "the page scrolled to it: " + y)
            keyClick(Qt.Key_Tab)
            onStop("after")
        }

        function test_a_link_opens_once_and_the_keyboard_goes_on_from_the_top() {
            walkTabs(["More Help actions"].concat(nav, home.slice(0, 4)))
            keyClick(Qt.Key_Return)
            compare(v.current, { page: "category", id: "get-started" })
            compare(v.history.length, 1, "opened once")
            on("Previous page")
            walkTabs(nav.concat(["First article", "Second article"]))
            keyClick(Qt.Key_Space)
            compare(v.current, { page: "article", id: "get-started/b" })
            compare(v.history.length, 2)
            on("Previous page")
            walkTabs(nav.concat(["Yes", "No"]))
            keyClick(Qt.Key_Space)
            compare(backend.mockCalls.filter(c => c[0] === "requestFeedback"),
                    [["requestFeedback", "problem", "Help", "Help article: Second article (docs/help/get-started/b.md)"]])
        }

        function test_previous_and_home() {
            v.openForTest({ page: "category", id: "get-started" })
            walkTabs(["More Help actions", "Previous page"])
            keyClick(Qt.Key_Space)
            compare(v.current, { page: "home" })
            on("Previous page", "the first page: it keeps the focus")
            keyClick(Qt.Key_Space)
            compare(v.current, { page: "home" }, "and does nothing")
            walkTabs(["Home"])
            keyClick(Qt.Key_Backtab)
            on("More Help actions", "left, it is no stop any more")
            v.openForTest({ page: "article", id: "get-started/a" })
            walkTabs(["Previous page", "Home"])
            keyClick(Qt.Key_Return)
            compare(v.current, { page: "home" })
            on("Home")
        }

        function test_search_by_its_button() {
            walkTabs(["More Help actions"].concat(nav.slice(0, 2)))
            for (const c of "second") keyClick(c)
            walkTabs(["Search"])
            keyClick(Qt.Key_Return)
            compare(v.current, { page: "search", q: "second" })
            compare(v.history.length, 1)
            on("Search")
            walkTabs(["Second article"])
        }

        function test_more_actions_and_about() {
            walkTabs(["More Help actions"])
            keyClick(Qt.Key_Return)
            tryVerify(() => focusName() === "Reload app", 1000, "the menu, on its first row")
            keyClick(Qt.Key_Escape)
            on("More Help actions")
            keyClick(Qt.Key_Space)
            tryVerify(() => focusName() === "Reload app")
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Return)
            walkTabs(["Close"])
            keyClick(Qt.Key_Return)
            on("More Help actions", "About closed: back where it was opened")
        }

        function test_the_picture_still_opens_its_article() {
            const card = named(v, "Learn how: Find anything in a chat")[0].parent
            mouseClick(card.children[0], 100, 60)
            compare(v.current, { page: "article", id: "chat/find-in-a-chat" })
            compare(v.history.length, 1)
            verify(before.activeFocus, "a click takes no focus")
        }
    }
}
