// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

.pragma library
// The chat list's paging (ChatList.qml): plain functions, so
// desktop/tests/chat_page.test.mjs can run them under Node.
//
// Teams lists a section's first page and "See more" under it. A chat opened
// from further down (from search, a link or a notification) is loaded into
// the list by Teams' selectedIdHint and shown under the page. It stays
// there after you open another chat, and so does each one opened that way
// after it, in the order they were opened (ost-test1 on testpc1,
// 2026-12-07, GitHub #283: "OST TEST 513 recording consent", "OST Q16 lobby
// test" and "OST TEST 506 video perf", opened by link one after the other,
// stayed under the page in that order after switching to "OST group
// test"). OST used to keep only the open one, so a meeting chat opened from
// search left the list as soon as another chat was opened.

/// One page of a section's `items` (in list order): the first `n`, then
/// the chats opened from below the page (`opened`, ids in the order they
/// were opened) and the open one (`currentId`). `more`: how many See more
/// would add; `count`: the unread, unmuted ones among them.
function page(items, n, currentId, opened) {
    const shown = items.slice(0, n)
    const below = items.slice(n)
    if (below.length === 0) return { shown: shown, more: 0, count: 0 }
    const held = (opened || []).slice()
    if (currentId && held.indexOf(currentId) < 0) held.push(currentId)
    const keep = {}
    for (const id of held) keep[id] = true
    const found = {}
    const rest = []
    for (const c of below) {
        if (keep[c.id] === true) found[c.id] = c
        else rest.push(c)
    }
    for (const id of held) if (found[id]) shown.push(found[id])
    let count = 0
    for (const c of rest) if (c.unread && !c.muted) count++
    return { shown: shown, more: rest.length, count: count }
}

/// `opened` after opening chat `id`: with it added at the end when it is
/// below the first `n` of `items` and not held yet; else `opened` itself
/// (unchanged, so a binding on it isn't disturbed).
function noteOpened(items, n, id, opened) {
    if (!id || opened.indexOf(id) >= 0) return opened
    let at = -1
    for (let i = 0; i < items.length; i++) if (items[i].id === id) { at = i; break }
    return at >= n ? opened.concat([id]) : opened
}
