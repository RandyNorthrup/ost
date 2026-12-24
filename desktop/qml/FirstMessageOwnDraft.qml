// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick

// A chat's own draft, set aside while a new chat's first message has its
// compose box (Conversation.adoptAndSend). The first message goes with
// exactly what the New chat form held: none of the draft's quote, delivery
// option, schedule or post fields. What the box held for the chat (text,
// pictures, a Loop component, app card or clip, quote, delivery option,
// schedule, post fields, attached files) comes back once the first message
// went or was refused, or as the chat is left while it waits for its clip;
// meanwhile the box isn't saved as the chat's draft, so the kept draft
// stays whole through a quit.
// (Conversation.qml; desktop/tests/tst_first_message_own_draft.qml.)
QtObject {
    id: root
    // The chat whose box the first message has ("" when none), what the box
    // held for it (Conversation.boxOwn: {text, html, media, loop, appCard,
    // clip, quote, importance, scheduleAt, post, files, cloud}; null when
    // nothing) and the first message (NewChat.message()).
    property string chat: ""
    property var own: null
    property var message: null

    /// Whether `s` holds anything of yours.
    function holdsAny(s) {
        return !!s && (!!String(s.text || "").trim() || (s.media || []).length > 0 || !!s.loop || !!s.appCard || !!s.clip || !!s.quote
            || !!s.importance || s.scheduleAt > 0 || !!s.post || (s.files || []).length > 0 || (s.cloud || []).length > 0)
    }
    /// The first message `message` takes `chat`'s box, which held `s`.
    function setAside(chat, s, message) {
        root.chat = chat || ""
        root.own = root.holdsAny(s) ? s : null
        root.message = message || null
    }
    /// Whether `chat`'s box is a first message's now.
    function holds(chat) { return !!root.chat && root.chat === chat }
    /// The box is `chat`'s own again: what it held (null when nothing).
    function takeBack(chat) {
        if (!root.holds(chat)) return null
        const o = root.own
        root.chat = ""; root.own = null; root.message = null
        return o
    }
    /// `s`'s options as its chat's draft keeps them (setDraftOptions).
    function optionsOf(s) {
        return { quote: s && s.quote || null, importance: s && s.importance || "", scheduleAt: s && s.scheduleAt > 0 ? s.scheduleAt : 0, post: s && s.post || null }
    }
}
