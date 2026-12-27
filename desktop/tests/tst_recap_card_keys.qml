// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A meeting's recap card by keyboard (RecapCard.qml, TASK-0857), in a list
// as a conversation's: a card is one Tab stop, Left and Right along its
// buttons, Enter or Space pressing one, and the list scrolls to it. Real key
// events, offscreen (tools/ci/qml-tests.sh).
Item {
    id: page
    width: 800
    height: 400

    Ost.Theme { id: theme }
    Backend {
        id: backend
        mockReturns: ({ durationText: "31m", regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }) })
    }
    Component.onCompleted: Backends.core = backend

    readonly property var recap: ({ subject: "Weekly", start: "2026-11-18T20:00:00Z", end: "2026-11-18T21:00:00Z", transcript: true, recordings: [{ duration_seconds: 1860, expires_days: 9 }] })
    property var done: []
    property Item anchor: null

    Rectangle { id: before; objectName: "before"; width: 20; height: 20; activeFocusOnTab: true }
    Flickable {
        id: list
        y: 30; width: 800; height: 150; clip: true
        contentHeight: 1000
        Repeater {
            id: cards
            model: 2
            Ost.RecapCard {
                required property int index
                y: index * 500
                recap: page.recap
                highlights: page.event
                narrow: page.inCalls
                width: narrow ? 306 : 646
                onOpenRecap: tab => page.done = page.done.concat([index + ":" + (tab || "recap")])
                onOpenHighlights: page.done = page.done.concat([index + ":highlights"])
                onShare: anchor => { page.anchor = anchor; page.done = page.done.concat([index + ":share"]) }
            }
        }
    }
    property bool event: false
    property bool inCalls: false
    Rectangle { objectName: "after"; y: 380; width: 20; height: 20; activeFocusOnTab: true }

    KeyTestCase {
        name: "RecapCardKeys"

        function init() {
            guard()
            page.done = []; page.event = false; page.inCalls = false
            cards.model = 0; cards.model = 2
            list.contentY = 0
            before.forceActiveFocus()
        }
        /// What a card's buttons are, by the arrows; back at the first.
        function along(names) {
            keyClick(Qt.Key_Tab)
            on(names[0])
            for (const n of names.slice(1)) { keyClick(Qt.Key_Right); on(n, "Right") }
            keyClick(Qt.Key_Right)
            on(names[names.length - 1], "the end")
            keyClick(Qt.Key_Home)
            on(names[0], "Home")
        }

        function test_a_card_is_one_stop() {
            along(["Share", "View recap", "Transcript", "31m"])
            compare(focused().Accessible.description, "Weekly")
            keyClick(Qt.Key_Tab)
            on("Share", "the next card")
            keyClick(Qt.Key_Tab)
            onStop("after")
            keyClick(Qt.Key_Backtab)
            on("Share")
            keyClick(Qt.Key_Backtab)
            on("Share")
            keyClick(Qt.Key_Backtab)
            onStop("before")
        }
        function test_back_on_the_button_left() {
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_End)
            on("31m")
            keyClick(Qt.Key_Tab)
            on("Share", "the next card")
            keyClick(Qt.Key_Backtab)
            on("31m")
        }
        function test_enter_and_space_press_once() {
            keyClick(Qt.Key_Tab)
            for (const want of ["share", "recap", "transcript", "recording"]) {
                for (const key of [Qt.Key_Return, Qt.Key_Space]) {
                    page.done = []
                    keyClick(key)
                    compare(page.done, ["0:" + want])
                }
                if (want === "share") compare(page.anchor, focused(), "its menu opens at the button")
                keyClick(Qt.Key_Right)
            }
        }
        // As they stand in the Calls app's Details.
        function test_the_narrow_card() {
            page.inCalls = true
            along(["View recap", "Share", "31m"])
        }
        function test_an_events_highlights_and_their_menu() {
            page.event = true
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_Right)
            on("Highlights")
            keyClick(Qt.Key_Return)
            compare(page.done, ["0:highlights"])
            keyClick(Qt.Key_Right)
            on("Highlights", "its chevron")
            const chevron = focused()
            compare(chevron.Accessible.role, Accessible.ButtonMenu)
            keyClick(Qt.Key_Space)
            tryVerify(() => focused() !== chevron, 1000, "the menu has the keyboard")
            page.done = []
            keyClick(Qt.Key_Escape)
            tryVerify(() => focused() === chevron, 1000, "Esc: back on the chevron")
            compare(page.done, [])
            keyClick(Qt.Key_Return)
            tryVerify(() => focused() !== chevron)
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Return)
            tryCompare(page, "done", ["0:recap"])
            tryVerify(() => focused() === chevron, 1000, "chosen: back on the chevron")
        }
        function test_the_list_scrolls_to_it() {
            keyClick(Qt.Key_Tab)
            compare(list.contentY, 0)
            keyClick(Qt.Key_End)
            on("31m")
            const shown = () => { const y = focused().mapToItem(list, 0, 0).y; return y >= 0 && y + focused().height <= list.height }
            tryVerify(shown)
            keyClick(Qt.Key_Tab)
            on("Share", "the next card")
            tryVerify(shown)
            verify(list.contentY > 300)
        }
        function test_the_mouse_moves_no_focus() {
            mouseClick(named(cards.itemAt(0), "View recap")[0])
            compare(page.done, ["0:recap"])
            onStop("before")
        }
    }
}
