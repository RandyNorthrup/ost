// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import com.ost.desktop
import "post_body.mjs" as Body

QtObject {
    id: root
    required property string threadId
    required property var chatApi
    required property var appApi
    signal send(string text)

    // (m: the card's message, its bot mentioned in the reply.)
    function imBack(text, postId, m) {
        if (!postId) { root.send(text); return }
        if (!threadId || !text) return
        const html = Body.imBackHtml(text, m ? { mri: m.sender_mri, app: m.sender_app, name: m.sender } : null)
        if (root.chatApi.composeTooLarge(html, "[]")) {
            root.appApi.showToast(qsTranslate("DiscoverView", "Message is too large to send."), "error")
            return
        }
        // Nothing staged by an earlier send (a link preview, an app card, a
        // Loop) goes with it, as Discover's reply box clears them.
        root.chatApi.setNextUrlPreview(""); root.chatApi.setNextAppCard(""); root.chatApi.setNextLoop("")
        const no = root.chatApi.sendThreadReply(root.threadId, postId, html, "[]", "", false)
        if (no) root.appApi.showToast(no, "error")
    }

    // A card's imBack button (a hero, thumbnail or list card's): its value
    // sent as you, or as a reply in a post's thread, as the bot gave it: the
    // view's copy is masked in a meeting that hides names (TASK-0642; the
    // backend maps it back to the stored one, chatApi.itemAsSent).
    function imBackButton(b, m, index, postId) {
        const key = m.id + ":" + index
        const sent = JSON.parse(root.chatApi.itemAsSent(JSON.stringify(root.cardTarget(m, postId)), root.cardInvokeTag + key, JSON.stringify(b)) || "{}")
        root.imBack(String(sent.value || sent.title || ""), postId, m)
    }

    // Bot cards' actions (api::bot_invoke, docs/spec/messages-and-composer.md
    // "Bot card actions"): an invoke Action.Submit or an Action.Execute goes
    // to the message's bot; a card's refresh runs once a session for the
    // people it names. What comes back replaces the card (shown "Updated")
    // or fills Teams' response bar under it.
    property var cardOverrides: ({})
    property var cardFooters: ({})
    property var cardRefreshed: ({})
    // The card each replacement was asked from (by its key): a post's
    // replacement card stands only while the message still carries that
    // card, so one the bot edits on the server shows its edit
    // (post_body.freshOverride). (Changed in place.)
    property var overrideSources: Object.create(null)
    // Each request's cards, by its op (one per request, a refresh's too):
    // the message's card it was asked from and the card shown then, until
    // its answer comes back. An answer to a request made before the bot
    // edited the card replaces only what it was asked from: a replacement
    // stays tied to that card, and answers typed on the edited card stay.
    // (Changed in place.)
    // An older request's card answering after a newer one's is dropped
    // (installedSeqs: the request behind each key's replacement).
    property var pendingRequests: Object.create(null)
    property var installedSeqs: Object.create(null)
    property int requestSeq: 0
    function requestOp(key, refresh, content) {
        root.requestSeq += 1
        const op = root.cardInvokeTag + root.requestSeq + "|" + (refresh ? "refresh:" : "") + key
        const shown = Body.freshOverride(root.cardOverrides[key], root.overrideSources[key], content) || content
        root.pendingRequests[op] = { seq: root.requestSeq, source: Body.sourceKey(content), shown: Body.sourceKey(shown) }
        return op
    }
    // What was filled in on each card (by its key), kept outside the posts'
    // delegates: a post list rebuilt by new activity shows it again.
    // (Changed in place, so a card doesn't re-read it as you type.)
    property var cardInputs: Object.create(null)
    // (Kept with the card they were filled in on: a card the bot edits on
    // the server starts afresh, a redraw of the same one gets them back.)
    function keepInputs(key, values, source) { root.cardInputs[key] = Body.keptInputs(values, source) }
    function inputsFor(key, source) { return Body.inputsFor(root.cardInputs[key], source) }
    readonly property string cardInvokeTag: "card-invoke-" + Math.floor(Math.random() * 1e9) + ":"
    function setCardFooter(key, state) { const f = Object.assign({}, root.cardFooters); if (state) f[key] = state; else delete f[key]; root.cardFooters = f }
    // (A post's card: its reply chain, "<channel>;messageid=<post>", as the
    // invoke's conversation and its refresh's thread (Teams' reply-chain-aware
    // threadId), and reply_root, so that a messageBack's display text is a
    // reply in the post's thread, as imBack's.)
    function cardTarget(m, postId) {
        return { thread_id: Body.replyChain(root.threadId, postId), server_message_id: m.id, client_message_id: m.client_message_id || "",
                 bot_mri: m.sender_mri || "", app_id: "", message_type: "RichText/Media_Card", reply_root: postId || "" }
    }
    function cardAction(m, index, a, inputs, postId) {
        const t = String(a.type || "").toLowerCase()
        const key = m.id + ":" + index
        if (t === "action.submit") {
            const ms = a.data && a.data.msteams ? a.data.msteams : null
            const mtype = ms ? String(ms.type || "").toLowerCase() : ""
            if (mtype === "imback") { root.imBack(String(ms.value || a.title || ""), postId, m); return }
            // Invoke, messageBack and a plain Action.Submit go to the bot
            // (Teams: a plain submit is a messageBack); sign-in and task
            // modules aren't built yet.
            if (mtype && mtype !== "invoke" && mtype !== "messageback") { console.warn("card: unsupported Action.Submit type"); return }
        } else if (t !== "action.execute" && t !== "messageback") return
        if (!String(m.sender_mri || "").startsWith("28:")) return
        root.setCardFooter(key, { busy: true, text: "" })
        const op = root.requestOp(key, false, ((m.cards || [])[index] || {}).content)
        root.chatApi.cardInvoke(op, JSON.stringify(root.cardTarget(m, postId)), JSON.stringify(a), JSON.stringify(inputs || {}), false)
    }
    function maybeRefreshCard(m, index, content, postId) {
        const r = content && content.refresh
        if (!r || !r.action || !String(m.sender_mri || "").startsWith("28:")) return
        const key = m.id + ":" + index
        if (root.cardRefreshed[key]) return
        // Teams refreshes for the people the card names (all, if it names none).
        const ids = r.userIds || []
        if (ids.length && ids.indexOf(root.appApi.userMri) < 0) return
        const done = Object.assign({}, root.cardRefreshed); done[key] = true; root.cardRefreshed = done
        root.chatApi.cardInvoke(root.requestOp(key, true, content), JSON.stringify(root.cardTarget(m, postId)), JSON.stringify(r.action), "{}", true)
    }
    // A meeting's masking changed (TASK-0642): the cards bots sent back
    // were shown as the masking was, so they go (the message's own card
    // shows as it allows now) with the answers under them, and an answer to
    // a request made before the change is let go (Codex).
    property int maskedBefore: 0
    readonly property Connections masking: Connections {
        target: Backends.chat
        function onMaskingGenerationChanged() {
            root.cardOverrides = ({}); root.cardFooters = ({})
            root.overrideSources = Object.create(null)
            root.maskedBefore = root.requestSeq
        }
    }
    readonly property Connections replies: Connections {
        target: root.chatApi
        function onCardInvokeDone(op, result, error) {
            if (!op.startsWith(root.cardInvokeTag)) return
            const req = root.pendingRequests[op] || null
            delete root.pendingRequests[op]
            if (req && req.seq <= root.maskedBefore) return
            let key = op.slice(root.cardInvokeTag.length)
            key = key.slice(key.indexOf("|") + 1)
            const refresh = key.startsWith("refresh:")
            if (refresh) key = key.slice("refresh:".length)
            const v = result ? JSON.parse(result) : null
            if (v && v.kind === "card") {
                if (req && (root.installedSeqs[key] || 0) > req.seq) return
                root.installedSeqs[key] = req ? req.seq : root.requestSeq
                // (A new card: what was filled in on the card it replaces
                // goes, before the card is drawn again.)
                const kept = root.cardInputs[key]
                if (kept && req && kept.source === req.shown) delete root.cardInputs[key]
                root.overrideSources[key] = req ? req.source : ""
                const o = Object.assign({}, root.cardOverrides); o[key] = v.card; root.cardOverrides = o
                if (!refresh) root.setCardFooter(key, null)
                return
            }
            if (refresh) return
            // The bot couldn't be reached (the service answered with an
            // error): Teams' red bar under the card (OST TEST 169, winpc).
            if (error) root.setCardFooter(key, { error: true, text: qsTranslate("Conversation", "Unable to reach app. Please try again.") })
            else if (v && v.kind === "message") root.setCardFooter(key, { text: v.message })
            else if (v && v.kind === "error") root.setCardFooter(key, { error: true, text: v.message })
            else root.setCardFooter(key, { text: qsTranslate("Conversation", "Your response was sent to the app") })
        }
    }
}
