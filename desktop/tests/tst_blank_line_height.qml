// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A message's blank line is as tall as a line of its text, 20 px at 14 px as
// in Teams, in the chat's bubble and in a post's text (TASK-1239). The HTML
// is what the engine writes: an empty line as Qt's own empty paragraph, the
// first one and one before a table as a no-break space (Qt draws its empty
// paragraph as two lines there, and as none). Offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 1000
    height: 800

    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", longDate: "dddd, MMMM d, yyyy" }) }) }
    ChatBackend { id: chatBackend; currentChatId: "19:lines@thread.v2" }
    SettingsBackend { id: settingsBackend }
    Component.onCompleted: {
        Backends.core = backend
        Backends.chat = chatBackend
        Backends.settings = settingsBackend
    }
    Ost.Conversation { id: pane; anchors.fill: parent; chatId: chatBackend.currentChatId; chatName: "Lines" }
    Ost.MessageText { id: post; width: 400; visible: false }

    TestCase {
        name: "BlankLineHeight"
        when: windowShown

        readonly property string empty: "<p style=\"-qt-paragraph-type:empty\"></p>"
        readonly property string nbsp: "<p>&nbsp;</p>"
        readonly property string table: "<table border=\"0.67\" cellspacing=\"0\" cellpadding=\"0\" style=\"border-collapse:collapse;border-color:#D1D1D1;border-style:solid\"><tbody><tr><td><p>cell</p></td></tr></tbody></table>"

        property int rows: 0
        function find(item, test) {
            if (!item) return null
            if (test(item)) return item
            const kids = item.children || []
            for (let i = 0; i < kids.length; ++i) {
                const f = find(kids[i], test)
                if (f) return f
            }
            return null
        }
        function said(id, word, html) {
            return { id: id, sender: "OST Test 1", sender_mri: "8:orgid:a", text: word, html: html.replace("alpha", word), time: "2026-12-24T10:00:00Z", mine: false, reactions: [] }
        }
        // How tall the text of the message with this word is in the chat:
        // what Qt draws, and what its bubble keeps for it.
        function inChat(word) {
            const text = () => find(pane, i => i.readOnly === true && i.contentHeight !== undefined && String(i.text).indexOf(word) >= 0)
            tryVerify(() => text() !== null, 5000, word)
            const t = text()
            let bubble = t.parent
            while (bubble && bubble.bodyH === undefined) bubble = bubble.parent
            verify(bubble, "its bubble")
            return { drawn: t.contentHeight, kept: bubble.bodyH }
        }
        function inPost(html) { post.message = { id: "1", text: "alpha", html: html }; return post.contentHeight }

        // `without`: the same text without its blank lines; `lines`: how many.
        function test_a_blank_line_is_a_line_tall_data() {
            return [
                { tag: "between two paragraphs", html: "<p>alpha</p>" + empty + "<p>beta</p>", without: "<p>alpha</p><p>beta</p>", lines: 1 },
                { tag: "three in a row", html: "<p>alpha</p>" + empty + empty + empty + "<p>beta</p>", without: "<p>alpha</p><p>beta</p>", lines: 3 },
                { tag: "first and last", html: nbsp + "<p>alpha</p>" + empty, without: "<p>alpha</p>", lines: 2 },
                { tag: "after a list", html: "<ul><li>alpha</li></ul>" + empty + "<p>beta</p>", without: "<ul><li>alpha</li></ul><p>beta</p>", lines: 1 },
                { tag: "before a list", html: "<p>alpha</p>" + empty + "<ol><li>beta</li></ol>", without: "<p>alpha</p><ol><li>beta</li></ol>", lines: 1 },
                { tag: "before and after a table", html: "<p>alpha</p>" + nbsp + table + empty + "<p>beta</p>", without: "<p>alpha</p>" + table + "<p>beta</p>", lines: 2 },
            ]
        }
        function test_a_blank_line_is_a_line_tall(d) {
            // (Words of this row's own: the last row's bubbles may still be there.)
            const row = ++rows
            pane.messages = [said("1797900000001", "without" + row, d.without), said("1797900000002", "with" + row, d.html)]
            const bare = inChat("without" + row), full = inChat("with" + row)
            compare(full.drawn - bare.drawn, 20 * d.lines, "drawn in the chat")
            compare(full.kept - bare.kept, 20 * d.lines, "its bubble")
            const postBare = inPost(d.without), postFull = inPost(d.html)
            compare(postFull - postBare, 20 * d.lines, "in a post")
        }
    }
}
