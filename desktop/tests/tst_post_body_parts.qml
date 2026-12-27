// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A post's parts (PostBody.qml, TASK-0782), each a PartRow that makes only
// what its part needs: words, a picture, a Loop component, a video clip, a
// quote, a code block and the four kinds of card. Each is drawn with a
// height of its own, one under the other, with no unresolved name.
Item {
    id: top
    width: 700
    height: 900

    Ost.Theme { id: theme }
    Backend {
        id: backend
        mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }),
                        safeRichHtml: h => h, safeCardHtml: h => h, cardImage: "", picture: "" })
    }
    ChatBackend { id: chatBackend }
    CallBackend { id: callBackend }
    SettingsBackend { id: settingsBackend }
    FilesBackend { id: filesBackend }
    AppHostBackend { id: appHostBackend }
    Component.onCompleted: {
        Backends.core = backend; Backends.chat = chatBackend; Backends.call = callBackend
        Backends.settings = settingsBackend; Backends.files = filesBackend; Backends.appHost = appHostBackend
    }
    Ost.BotCardActions { id: cardActions; threadId: "19:c@thread.tacv2"; chatApi: chatBackend; appApi: appHostBackend }
    Component { id: bodyMade; Ost.PostBody { width: 600; actions: cardActions; postId: "1" } }

    function card(type, content) { return { content_type: "application/vnd.microsoft." + type, content: content } }

    TestCase {
        name: "PostBodyParts"
        when: windowShown

        readonly property var bad: /ReferenceError|TypeError|is not defined|Required property|Cannot assign|Unable to assign \[undefined\]/

        function init() { failOnWarning(bad); appHostBackend.mockCalls = [] }
        function body(message, place) {
            const b = createTemporaryObject(bodyMade, top, Object.assign({ message: Object.assign({ id: "7" }, message) }, place || {}))
            verify(b)
            return b
        }
        // A Loop card makes its web page once a frame has drawn the card on
        // screen, and no test makes one (tools/ci/qml-tests.sh): it stands
        // below the window, where the app makes none either.
        readonly property var below: ({ y: 2000 })
        function rows(b) {
            const out = []
            for (const c of b.children) if (c.isPic !== undefined && c.modelData !== undefined) out.push(c)
            return out
        }
        function texts(item, out) {
            if (!item.visible) return out
            if (typeof item.text === "string" && item.text.length) out.push(item.text)
            for (let i = 0; i < item.children.length; i++) texts(item.children[i], out)
            return out
        }
        function made(item, test) {
            if (test(item)) return item
            for (let i = 0; i < item.children.length; i++) { const f = made(item.children[i], test); if (f) return f }
            return null
        }

        function test_words_a_picture_a_quote_and_code() {
            const b = body({ images: [{ width: 200, height: 100, url: "" }],
                             flow: [{ html: "<p>first</p>" }, { pic: 0 }, { quote: "<p>quoted</p>" }, { code: { name: "Rust", lang: "rust", text: "let a = 1;" } }] })
            const r = rows(b)
            compare(r.length, 4)
            for (let i = 0; i < 4; i++) verify(r[i].height > 0, "part " + i + " has a height")
            for (let i = 1; i < 4; i++) verify(r[i].y >= r[i - 1].y + r[i - 1].height, "part " + i + " is under the one before")
            verify(r[1].isPic)
            compare(b.picRanges.length, 1)
            compare(b.picRanges[0], [r[1].y + 2, r[1].y + r[1].height])
            verify(texts(r[2], []).join().indexOf("quoted") >= 0, "the quote's words")
            verify(texts(r[3], []).join().indexOf("let a = 1;") >= 0, "the code's")
        }

        function test_a_loop_component_and_a_clip() {
            const b = body({ videos: [{ width: 320, height: 180 }], flow: [{ loop_url: "https://example.invalid/loop" }, { video: 0 }] }, below)
            const r = rows(b)
            compare(r.length, 2)
            compare(r[0].height, 9 + 372 + 7)
            const loop = made(r[0], i => i.componentUrl !== undefined)
            verify(loop, "the Loop card")
            compare(loop.componentUrl, "https://example.invalid/loop")
            const asked = appHostBackend.mockCalls.filter(c => c[0] === "loopHostRequest" && c[1] === "pageName")
            compare(asked.length, 1)
            compare(asked[0][2], "postloop:7:0")
            appHostBackend.loopHostReply("postloop:7:0", JSON.stringify({ name: "Plan" }))
            compare(loop.name, "Plan")
            const clip = made(r[1], i => i.videoClip !== undefined)
            verify(clip, "the clip's card")
            compare(clip.maxWidth, 596)
            compare(r[1].height, clip.height + 4)
        }

        function test_a_loop_component_sent_as_a_card() {
            const b = body({ cards: [top.card("card.fluidEmbedCard", { componentUrl: "https://example.invalid/fluid" })] }, below)
            const r = rows(b)
            compare(r.length, 1)
            compare(r[0].height, 8 + 372)
            appHostBackend.loopHostReply("postfluid:7:0", JSON.stringify({ name: "Notes" }))
            compare(made(r[0], i => i.componentUrl !== undefined).name, "Notes")
        }

        function test_each_kind_of_card_data() {
            return [
                { tag: "adaptive", type: "card.adaptive", says: "An adaptive card", content: { type: "AdaptiveCard", version: "1.4", body: [{ type: "TextBlock", text: "An adaptive card" }] } },
                { tag: "connector", type: "teams.card.o365connector", says: "A connector card", content: { title: "A connector card", text: "Body" } },
                { tag: "list", type: "teams.card.list", says: "A list card", content: { title: "A list card", items: [{ type: "resultItem", title: "One" }] } },
                { tag: "hero", type: "card.hero", says: "A hero card", content: { title: "A hero card", text: "Body" } }
            ]
        }
        function test_each_kind_of_card(d) {
            const b = body({ cards: [top.card(d.type, d.content)] })
            const r = rows(b)
            compare(r.length, 1)
            tryVerify(() => r[0].height > 20, 2000, "the card's height")
            verify(texts(r[0], []).join("\n").indexOf(d.says) >= 0, texts(r[0], []).join("\n"))
        }
    }
}
