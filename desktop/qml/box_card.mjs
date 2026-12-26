// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// An app's card in a compose box is its chat's (TASK-0956), as its files
// are (TASK-0978, KeptBoxes): a card an app's compose action put into the
// box (`appCard.fromApp`, a poll picked in one chat) leaves with the box
// and comes back when you return; it never goes out with the next chat's
// message. A link's preview and card (not an app's) are the box's link's:
// they go too, and the next chat's box reads its own link again.
// desktop/tests/box_card.test.mjs runs it under Node;
// desktop/tests/tst_box_card_kept_with_its_chat.qml with a ComposeBox.

/// The box left for another chat: the app's card it held (null for none;
/// one removed with its X is none), taken out, and its link's preview and
/// card gone.
export function leave(box) {
    const c = box.appCard
    const card = c && c.fromApp && !c.removed ? c : null
    box.appCard = null
    box.urlPreview = null
    box.previewUrl = ""
    return card
}

/// The box left for another chat: its quote (`quote`, the conversation's),
/// delivery option and scheduled time, kept with its files and card
/// (TASK-0978). Its chat's draft keeps them only when it has text: files
/// and a time with no text came back without the time, and Send sent the
/// files at once instead of refusing them. null when none is set.
export function leaveOptions(box, quote) {
    const o = { quote: quote || null, importance: box.importance || "", scheduleAt: box.scheduleAt > 0 ? box.scheduleAt : 0 }
    return o.quote || o.importance || o.scheduleAt ? o : null
}

/// Back in the chat: its app's card into the box (none: as it is).
export function arrive(box, card) {
    if (card) box.appCard = card
}

/// Where an app's answer goes (`pickedIn`: the box's chat it was picked
/// in; `showing`: the chat the box shows now): "box" while it still shows
/// it, "kept" into that chat's kept box when it shows another, "drop" when
/// it's not known where it was picked. Never into another chat's box.
export function place(pickedIn, showing) {
    if (!pickedIn) return "drop"
    return pickedIn === showing ? "box" : "kept"
}
