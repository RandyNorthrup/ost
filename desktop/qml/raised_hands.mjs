// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Raised hands in Teams' order (TASK-0597). Each raised hand is a
// "raiseHands" published state whose typeRank the meeting service gives
// in the order hands went up (a hand lowered and raised again gets a new,
// higher one). Teams sorts the raised hands by that rank, lowest first
// (its raiseHandRank, lodash orderBy "asc": a missing rank goes last), and
// numbers the first raiseHandsOrderedRankLimit (20) of them 1, 2, 3…;
// beyond that a hand shows without a number. Read from Teams web's
// calling bundle and checked in a test meeting on 2026-12-08.

/// How many raised hands Teams numbers (raiseHandsOrderedRankLimit).
export const NUMBERED = 20;

/// The ids of the roster's raised hands, in Teams' order. `roster`: the
/// call's participants ({id, hand, hand_rank}); equal or missing ranks keep
/// the roster's order.
export function handOrder(roster) {
    const rank = p => (typeof p.hand_rank === "number" ? p.hand_rank : Infinity);
    return (roster || [])
        .filter(p => !!p.hand)
        .map((p, i) => ({ id: p.id, rank: rank(p), i }))
        .sort((a, b) => (a.rank === b.rank ? a.i - b.i : a.rank < b.rank ? -1 : 1))
        .map(p => p.id);
}

/// The number Teams shows on a raised hand at `index` in that order
/// (1-based), or 0 for none (not raised, or past the numbered ones).
export function handNumber(index) {
    return index >= 0 && index < NUMBERED ? index + 1 : 0;
}
