// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// The profile card (ProfileCard.qml, HoverCard.qml) shows
// backend.profileCardJson only when it is the card of the person it was
// opened for (review H7a). The backend tags every card with `for`, the
// `who` it was asked with, and drops answers to older requests; this is the
// QML side of that check, so a card loaded for someone else (an earlier
// card's late answer, or another card's request) is never used for the
// open card's chat, call or quick message.

/// The card in `json` if it is for `who`, else a loading card for `who`.
export function cardFor(json, who) {
    let card;
    try { card = json ? JSON.parse(json) : null } catch (e) { card = null }
    if (card && typeof card === "object" && !Array.isArray(card) && who && card.for === who) return card;
    return { loading: true };
}
