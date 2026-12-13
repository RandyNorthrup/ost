pragma Singleton
import QtQuick

// What this session of OST has seen of each chat, shared by every view of it
// (the main window's conversation, pop-outs, side chats).
QtObject {
    /// When this session first loaded each chat's messages (chat id -> ms):
    /// Teams' "Show hidden chat history" row needs the chat to have been
    /// loaded before it was hidden (TASK-0706).
    property var loadedAt: ({})
    function noteLoaded(chatId) {
        if (chatId === "" || loadedAt[chatId] !== undefined) return
        const next = Object.assign({}, loadedAt)
        next[chatId] = Date.now()
        loadedAt = next
    }
}
