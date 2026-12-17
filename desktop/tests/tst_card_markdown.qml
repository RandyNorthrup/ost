// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import "../qml" as Ost

// A synthetic GitHub-style review card (TASK-0813, issue #611) in both card
// renderers: the app's "[sample[bot]](url)" is one link with that text,
// backslash escapes show the character alone, and nothing runs past the
// card. As an Adaptive Card: the author line in an auto column beside the
// avatar, a pull request title too long for one line without wrap (it ends
// in an ellipsis) and a wrapped comment. As an Office 365 connector card:
// the same lines as a section's activity. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 700
    height: 900

    // What the cards read from Main.qml's context.
    Ost.Theme { id: theme }
    QtObject {
        id: backend
        property int emoticonsVersion: 0
        function linkHref(url) { return /^https?:\/\//.test(url) ? url : "" }
        function openExternal(url) {}
        function cardImage(url) { return "" }
        function safeCardHtml(h) { return h }
    }

    readonly property string bot: "[sample[bot]](https://github.com/apps/sample)"
    readonly property string title: "[#611 GitHub review cards show raw bot links and cut off long lines, which is what a long pull request title does](https://github.com/octo-org/octo-repo/pull/611)"

    Ost.AdaptiveCard {
        id: adaptive
        cardWidth: 448
        content: ({
            type: "AdaptiveCard", version: "1.4",
            body: [
                { type: "ColumnSet", columns: [
                    { type: "Column", width: "auto", items: [{ type: "Image", url: "https://avatars.example.test/u/1", size: "small", style: "person" }] },
                    { type: "Column", width: "auto", items: [{ type: "TextBlock", wrap: true, text: "**" + root.bot + "** commented on this pull request in [octo-org/a-repository-with-a-rather-long-name](https://github.com/octo-org/a-repository-with-a-rather-long-name)" }] }
                ] },
                { type: "TextBlock", size: "medium", weight: "bolder", text: root.title },
                { type: "TextBlock", wrap: true, text: "Review on \\_private\\_ helpers: \\[nit\\] keep \\*one\\* blank line" }
            ]
        })
    }

    Ost.ConnectorCard {
        id: connector
        y: 400
        cardWidth: 452
        content: ({
            title: "Review submitted",
            sections: [{ activityTitle: "**" + root.bot + "** reviewed", activitySubtitle: root.title, activityText: "Review on \\_private\\_ helpers: \\[nit\\]" }]
        })
    }

    TestCase {
        name: "CardMarkdown"
        when: windowShown

        function texts(item, out) {
            out = out || []
            if (item.text !== undefined && item.font !== undefined && item.visible && String(item.text).length)
                out.push(item)
            for (let i = 0; i < item.children.length; i++)
                texts(item.children[i], out)
            return out
        }
        function shown(card, part) {
            return texts(card).filter(t => String(t.text).indexOf(part) >= 0)
        }

        function test_botLinkIsOneLink() {
            for (const card of [adaptive, connector]) {
                const t = shown(card, "sample[bot]")
                verify(t.length === 1, card + ": the bot's line")
                verify(/<a href="https:\/\/github.com\/apps\/sample"[^>]*>sample\[bot\]<\/a>/.test(t[0].text), "a link with sample[bot] as its text: " + t[0].text)
                verify(String(t[0].text).indexOf("](") < 0, "no raw Markdown left: " + t[0].text)
            }
        }

        function test_escapesShowTheCharacter() {
            for (const card of [adaptive, connector]) {
                const t = shown(card, "private")
                verify(t.length === 1, card + ": the review line")
                verify(String(t[0].text).indexOf("\\") < 0, "no backslashes: " + t[0].text)
                verify(String(t[0].text).indexOf("_private_") >= 0 && String(t[0].text).indexOf("[nit]") >= 0, "the escaped characters themselves: " + t[0].text)
                verify(String(t[0].text).indexOf("<i>") < 0, "an escaped _ makes no italics: " + t[0].text)
            }
        }

        function test_nothingRunsPastTheCard() {
            for (const card of [adaptive, connector]) {
                tryVerify(() => card.height > 0)
                for (const t of texts(card)) {
                    const p = t.mapToItem(card, 0, 0)
                    const right = p.x + Math.min(t.width, t.contentWidth)
                    verify(p.x >= 0 && right <= card.width - 16 + 0.5, card + ": " + String(t.text).slice(-60) + " ends at " + right + " in a card " + card.width + " wide")
                }
            }
            // The long title without wrap ends in an ellipsis, as Teams'.
            const title = shown(adaptive, "#611")[0]
            verify(title.truncated, "the one-line title is cut")
            compare(title.lineCount, 1)
            // The author line in its auto column wraps within the card.
            const author = shown(adaptive, "commented")[0]
            // (Rich text counts its lines as one: its height shows them,
            // 20 a line, the last one a little less on some fonts.)
            verify(author.height > 30, "the author line wraps: " + author.height)
            // ...beside the avatar, which keeps its 36 px (no overlap).
            verify(author.mapToItem(adaptive, 0, 0).x >= 16 + 36 + 12 - 0.5, "the author line starts after the avatar: " + author.mapToItem(adaptive, 0, 0).x)
        }
    }
}
