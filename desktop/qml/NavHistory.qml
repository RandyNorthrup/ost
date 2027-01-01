// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import "title_nav.mjs" as TitleNav

/// The title bar's Back/Forward history: the places you visited, as Teams'
/// window history keeps them (title_nav.mjs; Main.qml shows and applies
/// them).
QtObject {
    /// The place shown now, {view, chatId, chatName, tab, page}: whoever
    /// uses this type gives it (Main.qml's navCurrent).
    function here() { return ({}) }
    property var stack: []
    property int index: -1
    /// Set while Back, Forward or a history menu shows a place: what that
    /// changes isn't a visit.
    property bool applying: false

    function record() {
        if (applying) return
        const h = TitleNav.visit(stack, index, here())
        if (h.stack === stack) return
        stack = h.stack
        index = h.index
    }
    /// The app shown changed to `view`. Chat counts once the turn is over:
    /// whoever switched to it to open a chat (a search result, a
    /// suggestion, Calendar, Activity) selects that chat right after, and
    /// the chat that was open before is no place of its own (Back from it
    /// goes where you were; TASK-1241). Any other app counts at once.
    function appChanged(view) {
        if (view === "chat") Qt.callLater(record)
        else record()
    }
}
