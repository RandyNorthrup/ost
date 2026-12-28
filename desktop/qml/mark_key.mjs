// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// A list's mark kept by its item's key, not its row (TASK-1272). Up and Down
// move a mark over suggestions that can change by themselves (a search
// answer after the typing stopped, people joining a call, apps loaded late):
// kept as a row number, Enter would act on whoever took that row. The list
// keeps the key of the item the arrows went to ("" for none) and asks here
//     at(rows, key, keyOf)       where that item stands now (-1: gone or none)
//     enter(rows, key, keyOf)    what Enter does
//     moved(seen, p)             whether a hover may mark (the pointer moved)
// `node --test desktop/tests/mark_key.test.mjs`.

/// Where the item of `key` stands in `rows` (-1: no key, or it is gone).
export function at(rows, key, keyOf) {
    if (!key || !rows) return -1;
    for (let i = 0; i < rows.length; i++) if (keyOf(rows[i]) === key) return i;
    return -1;
}

/// Enter on the list: { take: i } acts on rows[i]; { mark: 0 } marks the first
/// instead (the one the arrows went to is gone: Enter mustn't act on another
/// one unannounced; a second Enter acts); null: nothing to act on. With no
/// mark, `first` says whether Enter takes the first row (as a typed name's
/// best match) or nothing.
export function enter(rows, key, keyOf, first = true) {
    if (!rows || rows.length === 0) return null;
    if (key) {
        const i = at(rows, key, keyOf);
        return i >= 0 ? { take: i } : { mark: 0 };
    }
    return first ? { take: 0 } : null;
}

/// Whether a hover at scene point `p` is the pointer's own move, which may
/// mark a row: Qt also hovers a row made or shown under a pointer that
/// didn't move (TASK-1272). `seen`: the point the list saw last, or null
/// (the first one is only seen).
export function moved(seen, p) {
    return !!seen && !!p && (seen.x !== p.x || seen.y !== p.y);
}
