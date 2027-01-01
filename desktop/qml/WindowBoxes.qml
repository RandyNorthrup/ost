// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import "draft_keys.mjs" as DraftKeys

// One unsent message lives in one box (TASK-1112). A chat open in a window
// of its own (ChatWindow) has two boxes, that window's and the main
// window's, each with a draft and kept files of its own:
// - The window opens: the message in the main window's box moves into it
//   whole (text, pictures, files, quote, delivery option, schedule), and
//   the main window's is empty. One it can't take whole (a recorded clip, a
//   Loop component) stays where it is, and the window opens empty; so does
//   one held since OST closed (TASK-1083), which is kept, with its files
//   and its own id, for the main window's box. The window's own from before
//   is in it as it opens, and the main window's stays.
// - It closes: its message moves back the same way when the main window's
//   box has none for the chat. Else both stay as they are: the window's has
//   its own row in Drafts, and is in the window when that opens again.
// Teams keeps one draft for a chat and shows it in both boxes, where it can
// be sent twice (the two boxes of a chat read on Teams 26334, 2026-12-27
// and 2026-12-28: text typed in one is in the other once that is made
// anew). OST doesn't, on purpose.
// desktop/tests/tst_chat_draft_one_box.qml.
QtObject {
    id: root
    /// The main window's Conversation: it keeps a closed window's box too.
    required property var main
    /// chatBackend: draftJson, moveDraft, takeReturnedFiles.
    required property var chats

    function drafted(key) { return root.chats.draftJson(key) !== "" }

    /// `chat`'s own window is about to open: its message is moved to that
    /// window's draft. What its box holds besides, for `opened` (null for
    /// nothing).
    function opening(chat) {
        const key = DraftKeys.windowKey(chat)
        const left = root.main.boxOut(key)
        if (left || root.drafted(key)) return left
        if (!root.main.boxMoves(chat)) return null
        const box = root.main.boxOut(chat)
        if (root.drafted(chat) && !root.chats.moveDraft(chat, key)) {
            // (Not moved: it stays whole where it is.)
            root.main.boxIn(chat, box)
            return null
        }
        // (The files of a message that didn't go while no box showed the
        // chat: its text is in the draft that moved.)
        const back = root.chats.takeReturnedFiles(chat)
        root.main.boxIn(chat, null)
        if (!back) return box
        return Object.assign({ files: [], conflicts: ({}), reshared: ({}), keptCopies: ({}), uploaded: ({}), cloud: [] }, box, { returned: JSON.parse(back) })
    }
    /// The window is open (`view`: its Conversation), with its draft in its
    /// box: the rest of what it holds.
    function opened(view, box) { if (box) view.boxIn(view.draftChat, box) }

    /// The window of `view` closes.
    function closing(view) {
        const key = view.draftChat
        const chat = DraftKeys.windowOf(key)
        // (Let go of its chat already: another account signed in.)
        if (!chat) return
        view.loopAsLink()
        const box = view.boxOut(key)
        // (Nothing it still shows is saved from here on.)
        view.draftChat = ""
        if (!box && !root.drafted(key)) return
        const free = root.main.boxIsFree(chat) && !root.drafted(chat)
        if (free && (!root.drafted(key) || root.chats.moveDraft(key, chat))) root.main.boxIn(chat, box)
        else root.main.boxIn(key, box)
    }
}
