// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// File pictures (thumbnails) for the OneDrive app's tiles and the file
// pickers (TASK-0470). Each picture that comes in reaches only the tiles
// showing that file: no map is copied and no other tile's binding runs, so
// N pictures cost N updates instead of N × N (the old `thumbs` map was
// copied on every answer, which made every tile look its picture up
// again).
//
// A store is a plain object kept in a `property var` that is never
// reassigned; its fields change in place, which QML doesn't watch.

export function create() {
    return { paths: {}, asked: {}, waiters: {} };
}

/// The picture for `id` that came in already, or "".
export function path(store, id) {
    return store.paths[id] || "";
}

/// Whether `id`'s picture is still to be asked for; marks it asked.
export function claim(store, id) {
    if (!id || store.asked[id] || store.paths[id]) return false;
    store.asked[id] = true;
    return true;
}

/// Ask for `id` again later (its request failed or was never sent).
export function release(store, id) {
    delete store.asked[id];
}

/// Call `fn(path)` when `id`'s picture comes in; returns the function
/// that stops it (a tile scrolled away).
export function watch(store, id, fn) {
    const list = store.waiters[id] || (store.waiters[id] = []);
    list.push(fn);
    return () => {
        const l = store.waiters[id];
        if (!l) return;
        const i = l.indexOf(fn);
        if (i >= 0) l.splice(i, 1);
        if (!l.length) delete store.waiters[id];
    };
}

/// `id`'s picture came in: keep it and tell the tiles showing it.
/// Returns how many were told.
export function deliver(store, id, p) {
    if (!id || !p) return 0;
    store.paths[id] = p;
    const l = store.waiters[id];
    if (!l) return 0;
    for (const fn of l.slice()) fn(p);
    return l.length;
}
