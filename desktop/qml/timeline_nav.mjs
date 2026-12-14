// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Teams' timeline navigation in a chat (TASK-0614): the floating "Jump to
// newest", "Jump to last read" and "New messages" buttons and Ctrl+J
// (Teams' UnreadThreadNavigation). Read from Teams 26304's message pane
// (74041 `Ya`: _updateJumpToNewestButtonVisibility,
// _updateJumpToLastReadVisibility, _handleNewMessageUpdate,
// _updateUnreadIncomingMessagesOnScroll, _jumpToShortcutHandler) and
// checked live (Teams on the web as OST Test 3, 2026-12-09). Conversation
// .qml feeds it what the list shows; desktop/tests/timeline_nav.test.mjs
// tests it.
//
// Rows are newest first (the list grows upward): index 0 is the newest.
// A view is what the list shows now:
//   lowest       the newest row on show (the lowest on screen), -1 for none
//   atNewest     the list is scrolled all the way down
//   lastRead     the row the "Last read" line sits above, -1 for none
//   lastReadSeen that line is on screen
//   filled       the rows are in (not the ones kept from the last visit)
//   newestTime   the time (ms) of the newest row on show

/// A chat's state when it opens.
export function opened() {
    return {
        // "Jump to newest" (bottom right): after landing on the last read
        // message, until the newest message comes into view (then not again
        // this visit: Teams' _clickedOnJumpToNewestButton).
        landed: false, newestShown: false, newestDone: false,
        // "Jump to last read" (top right): with "take me to" the newest
        // message, while the chat opened unread and its "Last read" line is
        // off screen; once the line is seen, not again this visit.
        openedUnread: false, lastReadShown: false, lastReadDone: false,
        // "New messages": the times of others' messages that came while the
        // view was away from the newest and are still below it.
        incoming: [],
    };
}

/// Teams' _isLatestMessageInViewport: the newest or the one above it is
/// the lowest on show, the "Last read" line is right above the newest, or
/// the list is at its end.
export function latestInView(view) {
    return (view.lowest >= 0 && view.lowest <= 1) || view.lastRead === 1 || !!view.atNewest;
}

/// The state after the view changed. `landOnLastRead` is Settings ▸ Chats
/// ▸ "When I open a chat, take me to: Last read message".
export function update(state, view, landOnLastRead) {
    const s = Object.assign({}, state);
    // Jump to newest.
    if (landOnLastRead && s.landed && !s.newestDone && view.filled) {
        if (latestInView(view)) { s.newestShown = false; s.newestDone = true; s.landed = false; }
        else s.newestShown = true;
    } else s.newestShown = false;
    // Jump to last read.
    if (landOnLastRead || !s.openedUnread) s.lastReadShown = false;
    else if (view.lastRead >= 0 && view.lastReadSeen) { s.lastReadShown = false; s.lastReadDone = true; }
    else s.lastReadShown = view.lastRead >= 0 && !s.lastReadDone;
    // New messages: those now on show or above it are seen.
    if (s.incoming.length > 0 && view.newestTime > 0) s.incoming = s.incoming.filter(t => t > view.newestTime);
    if (view.atNewest) s.incoming = [];
    return s;
}

/// Others' messages just added below a view that wasn't at the newest
/// (`rows` are the new rows): Teams' unread incoming messages.
export function arrived(state, rows, wasAtNewest) {
    if (wasAtNewest) return state;
    const add = rows.filter(m => m && !m.mine && m.kind === "message" && !m.scheduled_at).map(m => new Date(m.time).getTime());
    if (add.length === 0) return state;
    return Object.assign({}, state, { incoming: state.incoming.concat(add) });
}

/// Whether the "New messages" button shows (never with "Jump to newest").
export function newMessagesShown(state, view) {
    return state.incoming.length > 0 && !state.newestShown && !view.atNewest;
}

/// Where Ctrl+J goes from this view (Teams' _jumpToShortcutHandler in a
/// chat): "lastRead" or "newest".
export function ctrlJ(view, landOnLastRead) {
    const l = view.lastRead;
    if (l < 0) return "newest";
    // The newest is on show (below the line): back to the last read.
    if (latestInView(view)) return "lastRead";
    // Everything on show is older than the line: to the newest.
    if (view.lowest > l) return "newest";
    // On or below the line, short of the newest.
    return landOnLastRead ? "newest" : "lastRead";
}
