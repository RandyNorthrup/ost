// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import "../qml" as Ost
import "../qml/post_body.mjs" as Body

// A channel post's bot card (#496's state rule): a replacement stays tied to
// the card it was asked from, so an invoke on a card the bot edited on the
// server never brings an older replacement back; an imBack mentions the bot.
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root

    QtObject {
        id: chat
        signal cardInvokeDone(string op, string result, string error)
        property var invokes: []
        property var replies: []
        function composeTooLarge(html, mentions) { return false }
        function setNextUrlPreview(s) {}
        function setNextAppCard(s) {}
        function setNextLoop(s) {}
        function sendThreadReply(thread, post, html, mentions, subject, important) { chat.replies.push({ thread: thread, post: post, html: html }) }
        function cardInvoke(op, target, action, inputs, refresh) { chat.invokes.push(op) }
    }
    QtObject {
        id: app
        property string userMri: "8:orgid:me"
        function showToast(text, kind) {}
    }
    Ost.BotCardActions { id: actions; threadId: "19:c@thread.tacv2"; chatApi: chat; appApi: app }

    TestCase {
        name: "BotCardActions"

        readonly property var cardA: ({ type: "AdaptiveCard", body: [{ type: "TextBlock", text: "A" }] })
        readonly property var cardB: ({ type: "AdaptiveCard", body: [{ type: "TextBlock", text: "B (edited)" }] })
        readonly property var replacement: ({ type: "AdaptiveCard", body: [{ type: "TextBlock", text: "R" }] })

        function post(content, id) {
            return { id: id || "1700000000123", sender_mri: "28:bot", sender_app: "81fe", sender: "Polly",
                     cards: [{ content: content }] }
        }
        function shown(m) {
            const key = m.id + ":0"
            return Body.cardView(m.cards[0].content, actions.cardOverrides[key], actions.overrideSources[key], null).source
        }
        function answer(result) { chat.cardInvokeDone(chat.invokes[chat.invokes.length - 1], result, "") }
        function card(text) { return JSON.stringify({ kind: "card", card: { type: "AdaptiveCard", body: [{ type: "TextBlock", text: text }] } }) }

        function test_an_edited_card_keeps_its_edit_through_a_new_invoke() {
            const execute = { type: "Action.Execute", verb: "go" }
            // The bot replaces card A.
            actions.cardAction(post(cardA), 0, execute, {}, "1700000000123")
            answer(JSON.stringify({ kind: "card", card: replacement }))
            compare(shown(post(cardA)), replacement)
            // It edits the message on the server: the edit shows.
            compare(shown(post(cardB)), cardB)
            // An action on the edited card, whatever comes back but a card,
            // leaves the edit showing (not the replacement of card A).
            actions.cardAction(post(cardB), 0, execute, {}, "1700000000123")
            compare(shown(post(cardB)), cardB)
            answer(JSON.stringify({ kind: "message", message: "Thanks" }))
            compare(shown(post(cardB)), cardB)
            chat.cardInvokeDone(chat.invokes[chat.invokes.length - 1], "", "unreachable")
            compare(shown(post(cardB)), cardB)
            // A card coming back replaces the edited one.
            actions.cardAction(post(cardB), 0, execute, {}, "1700000000123")
            answer(JSON.stringify({ kind: "card", card: replacement }))
            compare(shown(post(cardB)), replacement)
        }

        function test_a_refresh_answered_after_an_edit_and_a_new_invoke_replaces_nothing() {
            const id = "1700000000200", key = id + ":0"
            const refreshing = { type: "AdaptiveCard", body: [{ type: "Input.Text", id: "name" }], refresh: { action: { type: "Action.Execute", verb: "r" } } }
            const edited = { type: "AdaptiveCard", body: [{ type: "Input.Text", id: "name" }, { type: "TextBlock", text: "edited" }] }
            // A refresh of the card goes out; the bot edits the card on the
            // server; someone fills in the edited card and acts on it.
            actions.maybeRefreshCard(post(refreshing, id), 0, refreshing, id)
            const refreshOp = chat.invokes[chat.invokes.length - 1]
            actions.keepInputs(key, { name: "Ada" }, edited)
            actions.cardAction(post(edited, id), 0, { type: "Action.Execute", verb: "go" }, { name: "Ada" }, id)
            const invokeOp = chat.invokes[chat.invokes.length - 1]
            verify(refreshOp !== invokeOp)
            // The refresh answers last-but-one: its card was for the old one.
            chat.cardInvokeDone(refreshOp, card("refreshed"), "")
            compare(shown(post(edited, id)), edited)
            compare(actions.inputsFor(key, edited), { name: "Ada" })
            // The invoke's answer replaces the edited card, its answers gone.
            chat.cardInvokeDone(invokeOp, card("done"), "")
            compare(shown(post(edited, id)).body[0].text, "done")
            compare(actions.inputsFor(key, edited), null)
        }

        function test_an_older_requests_card_never_replaces_a_newer_ones() {
            const id = "1700000000400", key = id + ":0"
            const refreshing = { type: "AdaptiveCard", body: [{ type: "Input.Text", id: "name" }], refresh: { action: { type: "Action.Execute", verb: "r" } } }
            const edited = { type: "AdaptiveCard", body: [{ type: "Input.Text", id: "name" }, { type: "TextBlock", text: "edited" }] }
            actions.maybeRefreshCard(post(refreshing, id), 0, refreshing, id)
            const refreshOp = chat.invokes[chat.invokes.length - 1]
            actions.cardAction(post(edited, id), 0, { type: "Action.Execute", verb: "go" }, {}, id)
            const invokeOp = chat.invokes[chat.invokes.length - 1]
            // The invoke on the edited card answers first, and someone fills
            // in its new card; then the older refresh answers.
            chat.cardInvokeDone(invokeOp, card("newer"), "")
            const newer = shown(post(edited, id))
            compare(newer.body[0].text, "newer")
            actions.keepInputs(key, { name: "Cy" }, newer)
            chat.cardInvokeDone(refreshOp, card("older"), "")
            compare(shown(post(edited, id)).body[0].text, "newer")
            compare(actions.inputsFor(key, newer), { name: "Cy" })
        }

        function test_a_stale_answer_keeps_what_was_filled_in_on_the_edited_card() {
            const id = "1700000000300", key = id + ":0"
            const edited = { type: "AdaptiveCard", body: [{ type: "Input.Text", id: "name" }, { type: "TextBlock", text: "edited" }] }
            actions.cardAction(post(cardA, id), 0, { type: "Action.Execute", verb: "go" }, {}, id)
            actions.keepInputs(key, { name: "Bo" }, edited)
            answer(card("for A"))
            compare(shown(post(edited, id)), edited)
            compare(actions.inputsFor(key, edited), { name: "Bo" })
        }

        function test_a_channel_imback_mentions_the_bot() {
            const m = post({ type: "AdaptiveCard", body: [] })
            actions.cardAction(m, 0, { type: "Action.Submit", title: "Yes", data: { msteams: { type: "imBack", value: "Yes" } } }, {}, "1700000000123")
            compare(chat.replies.length, 1)
            compare(chat.replies[0].post, "1700000000123")
            compare(chat.replies[0].html, '<p><a href="mention-bot:28:bot|81fe">Polly</a>&nbsp;Yes</p>')
        }
    }
}
