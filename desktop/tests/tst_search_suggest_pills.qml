// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The title bar search popup's scope pills, Expand/Collapse filters chevron,
// keyboard roving focus, zero-query People row with "(You)", and Send feedback
// footer (TASK-0687 #2, #3), tested with real SearchSuggest and TitleBar.
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 1000
    height: 900

    Ost.Theme { id: theme }
    Backend { id: backend; userMri: "8:orgid:t2"; mockReturns: ({ regionalFormatsJson: "{}" }) }
    ChatBackend { id: chatBackend }
    SettingsBackend { id: settingsBackend }
    FilesBackend { id: filesBackend }
    AppHostBackend { id: appHostBackend }
    Component.onCompleted: {
        Backends.core = backend
        Backends.chat = chatBackend
        Backends.settings = settingsBackend
        Backends.files = filesBackend
        Backends.appHost = appHostBackend
    }
    Ost.QuickMessageSender { id: sender; chats: chatBackend; me: "8:orgid:t2" }

    Ost.TitleBar {
        id: bar
        width: 984
        quickSender: sender
        onSearchFeedback: (kind, q) => root.feedbackSent = root.feedbackSent.concat([[kind, q]])
    }
    property var feedbackSent: []

    Component {
        id: suggestC
        Ost.SearchSuggest { width: 468; maxHeight: 600 }
    }

    TestCase {
        name: "SearchSuggestPills"
        when: windowShown

        function find(item, pred) {
            if (!item) return null
            if (pred(item)) return item
            const kids = item.children || []
            for (let i = 0; i < kids.length; i++) {
                const f = find(kids[i], pred)
                if (f) return f
            }
            return null
        }
        function findAll(item, pred, out) {
            out = out || []
            if (!item) return out
            if (pred(item)) out.push(item)
            const kids = item.children || []
            for (let i = 0; i < kids.length; i++) findAll(kids[i], pred, out)
            return out
        }
        function texts(item, out) {
            out = out || []
            if (!item || !item.visible) return out
            if (typeof item.text === "string" && item.text.length) out.push(item.text.replace(/<[^>]*>/g, ""))
            const kids = item.children || []
            for (let i = 0; i < kids.length; i++) texts(kids[i], out)
            return out
        }
        function makeSuggest(props) {
            const s = createTemporaryObject(suggestC, root, Object.assign({ y: 60 }, props))
            verify(s)
            waitForRendering(s)
            return s
        }
        function expandButton(scope) {
            return find(scope, it => it.Accessible && it.Accessible.role === Accessible.Button
                && (it.Accessible.name === "Expand filters" || it.Accessible.name === "Collapse filters"))
        }

        function init() {
            failOnWarning(/ReferenceError|TypeError|Binding loop|Required property|Cannot assign/)
            theme.dark = false
            theme.highContrast = false
            bar.width = 984
            bar.searchFieldItem.text = ""
            bar.searchFieldItem.focus = false
            bar.leaveResults(true)
            root.feedbackSent = []
        }

        function test_pills_fold_at_468_and_expand_with_chevron() {
            const s = makeSuggest({ width: 468 })
            const btn = expandButton(s)
            verify(btn, "Expand filters chevron exists")
            verify(btn.visible, "chevron shown when pills overflow at 468 px")
            compare(btn.width, 28)
            compare(btn.height, 28)
            compare(btn.Accessible.role, Accessible.Button)
            compare(btn.Accessible.name, "Expand filters")
            compare(btn.Accessible.description, "Collapsed")
            const icon = find(btn, it => it.name === "chevron-down-16" || it.name === "chevron-up-16")
            verify(icon, "chevron icon")
            compare(icon.name, "chevron-down-16")

            const folded = s.pillsForTest()
            compare(folded.length, 6)
            const shownFolded = folded.filter(p => p.whole)
            verify(shownFolded.length >= 4 && shownFolded.length < 6, "only the pills that fit show before expand: " + JSON.stringify(folded))
            compare(folded[folded.length - 1].whole, false, "last pill (Images) is folded initially")

            const foldedH = s.height
            mouseClick(btn)
            compare(s.filtersExpanded, true)
            compare(btn.Accessible.name, "Collapse filters")
            compare(btn.Accessible.description, "Expanded")
            compare(icon.name, "chevron-up-16")
            verify(s.height > foldedH, "popup grows when filters expand: " + foldedH + " -> " + s.height)
            const expanded = s.pillsForTest()
            verify(expanded.every(p => p.whole), "all pills show after expand: " + JSON.stringify(expanded))

            // Collapse again.
            mouseClick(btn)
            compare(s.filtersExpanded, false)
            compare(btn.Accessible.name, "Expand filters")
            compare(btn.Accessible.description, "Collapsed")
            compare(icon.name, "chevron-down-16")
            compare(s.height, foldedH)

            // Hiding resets expanded state.
            mouseClick(btn)
            compare(s.filtersExpanded, true)
            s.visible = false
            compare(s.filtersExpanded, false)

            // Wide popup (664 px): all 6 pills fit on one row, chevron hidden.
            s.visible = true
            s.width = 664
            waitForRendering(s)
            compare(btn.visible, false, "chevron hides when all pills fit at 664 px")
            verify(s.pillsForTest().every(p => p.whole), "all 6 pills fit at 664 px")
        }

        function test_expand_chevron_high_contrast_hover() {
            theme.dark = true
            theme.highContrast = true
            const s = makeSuggest({ width: 468 })
            const btn = expandButton(s)
            verify(btn && btn.visible, "Expand filters chevron exists")
            const icon = find(btn, it => it.name === "chevron-down-16")
            verify(icon)
            mouseMove(btn, btn.width / 2, btn.height / 2)
            compare(String(btn.color), "#1aebff")
            compare(String(icon.color), "#000000")
            mouseMove(root, 1, 890)
        }

        function test_keyboard_arrows_through_pills_and_chevron_in_title_bar() {
            bar.focusSearch()
            const field = bar.searchFieldItem
            verify(field.activeFocus, "search field focused")
            verify(bar.searchGeoForTest().popup !== null, "suggestions popup open")

            const suggest = find(bar, it => typeof it.pillsForTest === "function")
            verify(suggest, "SearchSuggest inside TitleBar")
            compare(suggest.width, 468)
            const btn = expandButton(suggest)
            verify(btn, "Expand filters chevron exists")
            // (Whether the pills fit is known once they are laid out, a frame later.)
            tryVerify(() => btn.visible, 5000, "chevron visible at 984 window / 468 popup")

            const shownBefore = suggest.pillsForTest().filter(p => p.whole).map(p => p.t)
            verify(shownBefore.length < 6, "some pills folded at 468: " + JSON.stringify(shownBefore))

            // Tab from search field enters the pill group; popup stays open.
            keyClick(Qt.Key_Tab)
            verify(bar.searchGeoForTest().popup !== null, "popup stays open while a pill has focus")
            compare(root.Window.activeFocusItem.Accessible.name, shownBefore[0])

            // Right arrow steps through each shown pill and stops before folded ones.
            const visited = [root.Window.activeFocusItem.Accessible.name]
            for (let i = 0; i < 8; i++) {
                keyClick(Qt.Key_Right)
                const nm = root.Window.activeFocusItem ? root.Window.activeFocusItem.Accessible.name : ""
                if (visited[visited.length - 1] !== nm) visited.push(nm)
            }
            compare(visited, shownBefore, "Right arrow visits only the shown pills while collapsed")

            // Home and Left move back inside the pills.
            keyClick(Qt.Key_Left)
            compare(root.Window.activeFocusItem.Accessible.name, shownBefore[shownBefore.length - 2])
            keyClick(Qt.Key_Home)
            compare(root.Window.activeFocusItem.Accessible.name, shownBefore[0])
            keyClick(Qt.Key_End)
            compare(root.Window.activeFocusItem.Accessible.name, shownBefore[shownBefore.length - 1])

            // Tab moves to the Expand filters chevron; Space expands it and updates a11y.
            keyClick(Qt.Key_Tab)
            verify(bar.searchGeoForTest().popup !== null, "popup stays open on Expand filters")
            compare(root.Window.activeFocusItem, btn)
            compare(btn.Accessible.name, "Expand filters")
            compare(btn.Accessible.description, "Collapsed")
            keyClick(Qt.Key_Space)
            compare(suggest.filtersExpanded, true)
            compare(btn.Accessible.name, "Collapse filters")
            compare(btn.Accessible.description, "Expanded")

            // Shift+Tab back to the pills; End now reaches the expanded Images pill.
            keyClick(Qt.Key_Backtab)
            keyClick(Qt.Key_End)
            compare(root.Window.activeFocusItem.Accessible.name, "Images")

            // Return activates the focused pill and writes is:Images into the box.
            keyClick(Qt.Key_Return)
            compare(field.text, "is:Images ")
            verify(field.activeFocus, "activating a pill returns focus to the box")

            // Escape from a pill returns focus to the search box.
            field.text = ""
            bar.focusSearch()
            // (All six pills are made anew: laid out a frame later.)
            tryVerify(() => btn.visible, 5000, "the pills are folded again")
            keyClick(Qt.Key_Tab)
            compare(root.Window.activeFocusItem.Accessible.name, "Messages")
            keyClick(Qt.Key_Escape)
            verify(field.activeFocus, "Escape from pills returns focus to search field")

            // Alt+Right / Alt+Left from the field expand and collapse the pills.
            keyClick(Qt.Key_Right, Qt.AltModifier)
            compare(suggest.filtersExpanded, true)
            keyClick(Qt.Key_Left, Qt.AltModifier)
            compare(suggest.filtersExpanded, false)
        }

        function test_zero_query_people_order_and_you_tag() {
            const s = makeSuggest({
                width: 664,
                local: [{
                    id: "PEOPLE",
                    title: "People",
                    items: [
                        { kind: "person", oid: "t1", mri: "8:orgid:t1", name: "OST Test 1", plain_name: "OST Test 1" },
                        { kind: "person", oid: "t3", mri: "8:orgid:t3", name: "OST Test 3", plain_name: "OST Test 3" },
                        { kind: "person", oid: "t2", mri: "8:orgid:t2", name: "OST Test 2 (You)", plain_name: "OST Test 2", you: true },
                        { kind: "person", oid: "t4", mri: "8:orgid:t4", name: "OST Test 4", plain_name: "OST Test 4" }
                    ]
                }]
            })
            const cells = findAll(s, it => it.visible && it.it && it.it.kind === "person" && it.Accessible.role === Accessible.ListItem)
            compare(cells.length, 4)
            compare(cells.map(c => c.it.mri), ["8:orgid:t1", "8:orgid:t3", "8:orgid:t2", "8:orgid:t4"])
            const youCell = cells[2]
            compare(youCell.first, "OST")
            compare(youCell.rest, "Test 2 (You)")
            compare(youCell.Accessible.name, "Person OST Test 2 (You)")
        }

        function test_send_feedback_footer_thumbs_keyboard_and_high_contrast() {
            bar.focusSearch()
            const suggest = find(bar, it => typeof it.pillsForTest === "function")
            verify(suggest && suggest.visible)
            waitForRendering(suggest)

            const allTexts = texts(suggest)
            verify(allTexts.indexOf("Send feedback") >= 0, "Send feedback label shown: " + JSON.stringify(allTexts))
            const up = find(suggest, it => it.Accessible && it.Accessible.role === Accessible.Button && it.Accessible.name === "This was helpful")
            const down = find(suggest, it => it.Accessible && it.Accessible.role === Accessible.Button && it.Accessible.name === "Didn't help")
            verify(up && up.visible, "thumbs up visible")
            verify(down && down.visible, "thumbs down visible")

            // Click and keyboard activation both emit searchFeedback.
            mouseClick(up)
            compare(root.feedbackSent, [["compliment", ""]])
            down.forceActiveFocus()
            verify(down.activeFocus, "thumb button accepts keyboard focus")
            verify(suggest.visible, "popup stays open while a feedback button has focus")
            keyClick(Qt.Key_Space)
            compare(root.feedbackSent, [["compliment", ""], ["problem", ""]])

            // High contrast hover: icon stays legible (black on #1aebff, not cyan-on-cyan).
            theme.dark = true
            theme.highContrast = true
            const upIcon = find(up, it => it.name === "thumb-like-16")
            verify(upIcon)
            mouseMove(up, up.width / 2, up.height / 2)
            compare(String(up.color), "#1aebff")
            compare(String(upIcon.color), "#000000")
            mouseMove(root, 1, 890)
        }
    }
}
