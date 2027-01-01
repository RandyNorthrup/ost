// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Share this file says why a chat, a channel or a person somebody searches
// for can't join what is picked (TASK-1070): before, it was just not
// offered. One conversation at a time: a chat or a channel by itself, or
// people together. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 800
    height: 800

    // The app's own font: the line's height is measured below.
    FontLoader { id: appFont; source: "../assets/fonts/OSTSans-Regular.ttf" }
    Ost.Theme { id: theme }
    Backend { id: backend }
    FilesBackend { id: filesBackend }
    RichText { id: richText }
    Component.onCompleted: { Backends.core = backend; Backends.files = filesBackend }

    Ost.ShareFileDialog { id: dialog }

    readonly property var ann: ({ kind: "person", oid: "0e1a0000-0000-4000-8000-0000000e0a01", name: "Ann Lee", sub: "", upn: "" })
    readonly property var ben: ({ kind: "person", oid: "0e1a0000-0000-4000-8000-0000000e0b02", name: "Ben Ito", sub: "", upn: "" })
    readonly property var design: ({ kind: "chat", id: "19:design@thread.v2", name: "Design review", sub: "", thread_type: "chat" })
    readonly property var launch: ({ kind: "chat", id: "19:launch@thread.v2", name: "Launch", sub: "", thread_type: "chat" })
    readonly property var general: ({ kind: "chat", id: "19:general@thread.tacv2", name: "General", sub: "Contoso", thread_type: "channel", group: "g1" })
    readonly property string why: "A chat or channel can only be shared to by itself"

    TestCase {
        name: "ShareFileDialogMix"
        when: windowShown

        function init() {
            dialog.openFor({ site: "s", list: "l", item: "i" }, "Plan.docx", "docx", "https://contoso.sharepoint.com/Plan.docx")
            tryCompare(dialog, "opened", true)
        }
        function cleanup() {
            theme.highContrast = false; theme.dark = false
            dialog.close(); tryCompare(dialog, "opened", false)
        }
        function named(name) {
            const all = dialog.contentItem.children
            for (let i = 0; i < all.length; ++i) if (all[i].objectName === name) return all[i]
            return null
        }
        // The line shown, or "".
        function line() { const t = named("leftOutLine"); return t && t.visible ? t.text : "" }
        function input() { return dialog.contentItem.Window.window.activeFocusItem }
        // The picker's service answers what is typed now with `items`.
        function found(items) {
            filesBackend.shareDone("sf:recipients", JSON.stringify({ query: input().text, items: items }), "")
        }
        // Typed by keyboard, as the person does.
        function search(q, items) {
            for (let i = 0; i < q.length; ++i) keyClick(q[i])
            found(items)
        }
        function pick(who) { search("x", [who]); keyClick(Qt.Key_Return); compare(input().text, "") }
        function picked() { return dialog.stateForTest().picked }
        function offered() { return dialog.suggestions.map(s => s.name) }

        function test_a_mix_says_why_data() {
            return [
                { tag: "two chats", first: root.design, then: root.launch },
                { tag: "a chat, then a person", first: root.design, then: root.ann },
                { tag: "a person, then a chat", first: root.ann, then: root.design },
                { tag: "a channel, then a chat", first: root.general, then: root.design },
                { tag: "a chat, then a channel", first: root.design, then: root.general },
            ]
        }
        function test_a_mix_says_why(d) {
            pick(d.first)
            compare(line(), "", "nothing said before a search")
            search("la", [d.then])
            compare(line(), root.why)
            compare(input().text, "la", "typed into the picker")
            compare(offered(), [])
            // Enter picks nothing, and what was typed stays.
            keyClick(Qt.Key_Return)
            compare(picked(), [d.first.name])
            compare(input().text, "la")
            compare(line(), root.why)
            // The search cleared: gone; a Backspace more takes the pick off.
            keyClick(Qt.Key_Backspace); keyClick(Qt.Key_Backspace)
            compare(line(), "")
            compare(picked(), [d.first.name])
            keyClick(Qt.Key_Backspace)
            compare(picked(), [])
        }

        function test_what_can_be_picked_says_nothing() {
            search("a", [root.ann, root.design, root.general])
            compare(line(), "", "nothing is picked: anything goes")
            keyClick(Qt.Key_Return)
            search("b", [root.ben])
            compare(line(), "", "people add up")
            found([root.ann])
            compare(line(), "", "picked already, not refused")
            found([])
            compare(line(), "", "nothing found")
        }

        // The picked chat, found again, is in the box already: nothing is
        // refused. Another chat found next to it is.
        function test_the_picked_chat_itself_is_not_refused() {
            pick(root.design)
            search("de", [root.design])
            compare(line(), "")
            compare(offered(), [])
            found([root.design, root.launch])
            compare(line(), root.why)
        }

        // The pick taken off: the line goes, and what was found is offered
        // for what is still typed; the note stays through all of it.
        function test_the_line_goes_with_the_pick_and_the_note_stays() {
            dialog.noteForTest("For Friday")
            pick(root.design)
            search("la", [root.launch, root.ann])
            compare(line(), root.why)
            dialog.unpick(0)
            compare(line(), "")
            compare(input().text, "la")
            compare(offered(), ["Launch", "Ann Lee"])
            verify(named("suggestionList").visible)
            keyClick(Qt.Key_Return)
            compare(picked(), ["Launch"])
            filesBackend.mockCalls = []
            dialog.share()
            const post = filesBackend.mockCalls.find(c => c[0] === "shareAction" && c[1] === "sf:post")
            verify(post)
            compare(JSON.parse(post[3]).note, "For Friday")
            compare(JSON.parse(post[3]).targets.map(t => t.id), ["19:launch@thread.v2"])
        }

        // People and a chat found: the people are offered and nothing is
        // said, until the search finds the chat alone.
        function test_people_offered_nothing_said() {
            pick(root.ann)
            search("be", [root.design, root.ben])
            compare(offered(), ["Ben Ito"])
            compare(line(), "")
            found([root.design])
            compare(offered(), [])
            compare(line(), root.why)
            found([root.design, root.ben])
            compare(line(), "")
            verify(named("suggestionList").visible)
            keyClick(Qt.Key_Return)
            compare(picked(), ["Ann Lee", "Ben Ito"])
            compare(input().text, "")
        }

        // It opens empty the next time.
        function test_opened_again_it_says_nothing() {
            pick(root.design)
            search("a", [root.ann])
            compare(line(), root.why)
            dialog.close(); tryCompare(dialog, "opened", false)
            init()
            compare(line(), "")
            compare(input().text, "")
            compare(offered(), [], "found for the last search")
        }

        // A screen reader finds it as an alert, and hears it when it comes.
        function test_a_screen_reader_hears_it() {
            const text = named("leftOutLine")
            verify(text, "the line")
            pick(root.design)
            verify(dialog.stateForTest().spoken !== root.why, "nothing left out yet")
            search("a", [root.ann])
            compare(dialog.stateForTest().spoken, root.why)
            compare(text.Accessible.role, Accessible.AlertMessage)
            compare(text.Accessible.name, root.why)
            verify(!text.Accessible.ignored)
        }

        // In the gap above "Message preview" and no wider than the picker,
        // in the narrowest window the app allows (800, or a smaller screen's
        // width): nothing moves, nothing is covered; a long translation
        // takes a second line at most.
        function test_it_fits_where_it_is() {
            pick(root.design)
            const height = dialog.height
            search("a", [root.ann])
            const text = named("leftOutLine")
            verify(text, "the line")
            compare(text.text, root.why)
            compare(appFont.status, FontLoader.Ready)
            compare(dialog.height, height)
            compare(text.width, 534.67)
            verify(!text.truncated)
            const items = dialog.contentItem.children
            let label = null
            for (let i = 0; i < items.length; ++i) if (items[i].text === "Message preview") label = items[i]
            verify(label, "Message preview")
            const twoLines = 2 * text.height / text.lineCount
            verify(text.y + twoLines <= label.y, "two lines of it reach Message preview")
        }

        function luminance(c) {
            const f = v => v <= 0.04045 ? v / 12.92 : Math.pow((v + 0.055) / 1.055, 2.4)
            return 0.2126 * f(c.r) + 0.7152 * f(c.g) + 0.0722 * f(c.b)
        }
        function test_it_reads_in_each_theme_data() {
            return [{ tag: "Light", dark: false, hc: false }, { tag: "Dark", dark: true, hc: false }, { tag: "High contrast", dark: true, hc: true }]
        }
        function test_it_reads_in_each_theme(d) {
            theme.dark = d.dark; theme.highContrast = d.hc
            pick(root.design)
            search("a", [root.ann])
            const text = named("leftOutLine")
            verify(text && text.visible, "the line")
            const a = luminance(text.color), b = luminance(theme.surface)
            const ratio = (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05)
            verify(ratio >= (d.hc ? 7 : 4.5), "contrast " + ratio.toFixed(1))
        }
    }
}
