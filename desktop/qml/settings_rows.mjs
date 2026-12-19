// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Settings ▸ Notifications and activity's dropdown rows as Teams lays them
// out (Teams desktop 26334.1703.5459.7547 on testpc2, 2026-12-19, over CDP:
// the page at a 1600 wide window, with the width emulated at 984, and the
// window really resized to 1000 x 800, which gave the same rows; then the
// width emulated from 720 to 1600 and every change of layout found to 1 px;
// TASK-0670). Shared by SettingsView.qml and
// desktop/tests/settings_rows.test.mjs.
//
// The layouts follow the width of the page's area (Teams' `slot-container`,
// a size container: the window less the 68 px app bar and the pages list),
// not the window's: at a 1280 wide window the list widens from 320 to 380,
// the area narrows from 891 to 832 and the rows stay as they were.
//
// From STACK_BELOW, a row's dropdown sits at its right, beside the label;
// narrower, the row wraps and the dropdown goes under its label, 6 px
// below it, 40 px in from the row's start (where the label starts after the
// icon), stretched to the row's end, which pads 8 instead of 56. Card rows
// (Missed activity emails, Chat message notifications, Replies, Likes and
// reactions, Reminders: 594 wide at 984) put it at 61 and 524 wide; the
// @Mentions rows, Meeting chat notifications and Calendar rows end it 10 in
// from their card's edge. "Dismiss notifications after this amount of time"
// keeps its 294 px dropdown at the row's end from TIME_BESIDE_FROM and puts
// it 10 under its label below that. The Sound rows keep theirs beside the
// label down to a 420 wide area (Teams stacks them in a 419 one, under a
// 768 wide window, which OST's 800 px least window width doesn't reach): two
// equal columns (each half the row less 64 for the checkbox and the Preview
// button), the dropdown no wider than 250 and ending 45 in from the card's
// edge.

/// The page area's width from which the rows put their dropdowns beside
/// their labels (767 stacked, 768 beside).
export const STACK_BELOW = 768;
/// Dismiss notifications after: beside from this width (833 under its
/// label, 834 beside).
export const TIME_BESIDE_FROM = 834;
/// The dropdown's distance under its label's line (20 tall).
export const DROP_GAP = 6;
/// The label's line height.
export const LABEL_LINE = 20;
/// A stacked dropdown's end, in from its card's edge: card rows 9, the
/// @Mentions, meeting chat and Calendar rows 10.
export const CARD_ROW_END = 9;
export const BODY_ROW_END = 10;
/// The extra height a stacked row takes (its dropdown under the label):
/// Teams' rows go from 64 to 90 (cards) and 70 to 96 (rows in a card).
export const STACK_EXTRA = LABEL_LINE + DROP_GAP;

/// Whether the rows stack in a page area this wide.
export function rowsStacked(areaWidth) {
    return !(areaWidth >= STACK_BELOW);
}

/// Whether Dismiss notifications after has its dropdown beside its label.
export function timeBeside(areaWidth) {
    return areaWidth >= TIME_BESIDE_FROM;
}

/// A card row's stacked dropdown: x (from the card's left) and width, given
/// the card's width and its title's x.
export function cardRowDrop(cardWidth, titleX) {
    const x = titleX - 1;
    return { x, width: Math.max(0, cardWidth - x - CARD_ROW_END) };
}

/// A row inside a card's body (the @Mentions rows, Meeting chat
/// notifications, Calendar): the stacked dropdown's width from its x in the
/// body, the body's x in the card and the card's width.
export function bodyRowDropWidth(cardWidth, bodyX, x) {
    return Math.max(0, cardWidth - bodyX - x - BODY_ROW_END);
}

/// Sound: the label column's width and end, and the dropdown's x and width
/// (a grid of the checkbox's 32, two equal columns and the Preview button's
/// 32, in a row 49 in from the card's left and 13 from its right; the
/// dropdown at most `maxDrop`, at its column's end).
export const SOUND_ROW_START = 49;
export const SOUND_ROW_INSET = 62;
export const SOUND_BOX = 32;
export const SOUND_FIXED = 64;
/// The dropdown's end, in from the card's edge (Preview sits in those 45).
export const SOUND_DROP_END = 45;
export function soundColumns(cardWidth, maxDrop) {
    const column = Math.max(0, (cardWidth - SOUND_ROW_INSET - SOUND_FIXED) / 2);
    const drop = Math.min(maxDrop, column);
    return { labelWidth: column, labelEnd: SOUND_ROW_START + SOUND_BOX + column, dropWidth: drop, dropX: cardWidth - SOUND_DROP_END - drop };
}
