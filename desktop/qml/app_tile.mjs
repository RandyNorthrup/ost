// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// How Teams desktop draws an app on the app bar and in View more apps
// (TASK-0555), read from Teams 26334's own code and checked on testpc1:
// - the apps platform gives every app two icons (worker modules 95354 and
//   53044): `icon`, Teams' own glyph for its core apps that have one
//   (Activity, Chat, Calendar, Calls, Events, People, Meeting Recaps, …),
//   else the definition's colour icon (largeImageUrl); and `outlineIcon`,
//   the definition's outline icon (smallImageUrl), only for an app that
//   isn't core (`!isCoreApp`) and isn't Copilot;
// - the bar's tile (LaunchTile, async-entry) draws the outline icon as a
//   mask filled with the tile's colour, else the colour icon as it is;
//   View more apps always draws the colour icon;
// - the tile's colour (module 45234 `P`) is colorNeutralForeground3 and,
//   selected, colorNeutralForeground3BrandSelected: #616161 and #5B5FC7
//   in the light theme, for Teams' glyphs and outline icons alike.
// Shifts isn't core: its outline icon is a filled rounded square with the
// clock hand cut out, so the bar shows a grey tile, brand purple once
// selected. Both images come from the app's definition at run time; OST
// ships none of them. Tested by desktop/tests/app_tile.test.mjs.

/// What the bar draws for `app` (api::app_bar's BarApp: `core`, `icon` =
/// largeImageUrl, `outline` = smallImageUrl) when OST has no glyph of its
/// own for it: `{ outline, color }`, one of them set (both empty: OST's
/// fallback glyph).
export function barIcon(app) {
    const icon = (app && app.icon) || "";
    if (app && app.core) {
        return { outline: "", color: icon };
    }
    return { outline: (app && app.outline) || icon, color: "" };
}

/// The colour icon View more apps draws for `app` ("" when OST draws a
/// glyph of its own for it instead).
export function flyoutTile(app, glyph) {
    return glyph ? "" : (app && app.icon) || "";
}

/// The colour a tile's glyph or outline icon is drawn in: `theme`'s brand
/// when selected, else its NeutralForeground3 (`textSecondary`).
export function tint(selected, theme) {
    return selected ? theme.brand : theme.textSecondary;
}

// How long an app opened from View more apps stays on the bar (TASK-0556),
// read from Teams 26334's own code (async-entry module 221020, the app
// bar's context) and checked on testpc1:
// - the bar's extra tile (`hoistedItem`) isn't kept for the app you
//   opened: it is the app in use (`isInUse`, which follows the bar's
//   selection) whenever the bar doesn't show that app (its place in
//   Teams' order is past the pinned apps that fit) and it isn't anchored
//   (Store). Teams works it out again whenever the selection changes, so
//   picking an app on the bar drops it at once, and another app from View
//   more apps takes its place. How the app was opened doesn't matter:
//   View more apps, a deep link (msteams:/l/entity/…) or Back all select
//   it.
// - It sits under the pinned apps, above Store and View more apps.
// - View more apps leaves out the app in use (`overflowItems` filters
//   `!isInUse`). Its search covers every app instead (View more apps',
//   the bar's, the extra tile's and Store, each once), grouped as the
//   flyout groups them (Qpt): the locked and pinned apps, a divider, then
//   the rest. In each group, the apps whose name starts with the search
//   come first, then those with a word that starts with it (no other
//   match), each by name. Escape in a search box with text empties it.
//   An unpinned Store stays at the foot unless nothing is found (Teams
//   then offers "Search in Store").
// - A pinned app the bar shows is never hoisted; one that doesn't fit is
//   (TASK-0558, below).
// Tested by desktop/tests/app_tile.test.mjs.

/// The app the bar shows for now under its pinned apps (Teams'
/// hoistedItem): `current`, the app in use, unless the bar shows it
/// (`barKeys`) or it's one of `anchored` (Store, View more apps); else "".
export function hoisted(current, barKeys, anchored) {
    if (!current || (barKeys || []).indexOf(current) >= 0 || (anchored || []).indexOf(current) >= 0) {
        return "";
    }
    return current;
}

// Which pinned apps fit on the bar (TASK-0558), read from Teams 26334's
// own code (async-entry: the app bar's Iht visibility vector, its bottom
// padding effect and module 218744's sizes) and measured on testpc1:
// - Teams asks one media query per locked or pinned tile: tile i shows
//   while the window is taller than the first tile's top + (i + 1) tiles
//   + the room kept under them. The first tile always shows.
// - The room kept: 4 + a tile for View more apps + a tile for the extra
//   (hoisted) tile when there is one + a tile per anchored tile (Store,
//   unless unpinned) + 40 + a tile per edge the accounts hub pins, plus
//   one. With ost-test1 signed in alone on testpc1 (no hub shown, Store
//   pinned, no extra tile) tile 5 showed from a 489 px window and tile 6
//   from 533 (first tile at 48): 220 px kept, so one pinned edge; an org
//   pinned from the hub adds its tile.
// - A tile is 44 px, 56 with app names.
// - The apps that don't fit join View more apps at its top, in the bar's
//   order, then a divider and the unpinned apps (overflowItems: the
//   sorted apps from the first that doesn't fit, grouped by Qpt). Picking
//   one hoists it as any app from View more apps, which takes a tile's
//   room, so another pinned app may leave the bar until another app is
//   picked (testpc1: Activity, Chat, Calendar, Calls at 486 px; OneDrive
//   from View more apps showed under Calendar and Calls joined View more
//   apps; Calendar put Calls back).
// - Ctrl+1 … still open the pinned apps in order, shown or not.

/// How many of the bar's `count` locked and pinned tiles fit: `space`
/// from the first tile's top to the window's foot, `tile` a tile's pitch,
/// `extra` whether the bar shows a hoisted tile, `anchored` how many
/// anchored tiles it shows (Store), `accounts` the edges its accounts hub
/// pins (1 with none pinned).
export function barFit(count, space, tile, extra, anchored, accounts) {
    const kept = 4 + tile + (extra ? tile : 0) + tile * anchored + 40 + (1 + accounts) * tile;
    let n = 0;
    while (n < count && space > (n + 1) * tile + kept) {
        n++;
    }
    return Math.min(count, Math.max(n, 1));
}

/// The bar for `keys` (its locked and pinned apps in order) with
/// `current` in use: `{ shown, hoisted }`, how many of `keys` it shows and
/// the extra tile's key ("" for none). `o`: `space`, `tile`, `anchored`,
/// `accounts` (barFit), `anchoredKeys` (never hoisted) and `isApp(key)`
/// (whether `current` is an app the bar can show). Teams works the two
/// out from each other, starting from what the bar showed (`prev`, its
/// `shown`): a pinned app in use that only fits without an extra tile
/// stays hoisted once it is (picked from View more apps) and stays in
/// its place once it is (picked on the bar).
export function barLayout(keys, current, o, prev) {
    const fit = (extra) => barFit(keys.length, o.space, o.tile, extra, o.anchored, o.accounts);
    const extraAt = (n) => {
        const k = hoisted(current, keys.slice(0, n), o.anchoredKeys);
        return k && o.isApp(k) ? k : "";
    };
    let shown = prev === undefined || prev < 0 ? fit(false) : Math.min(prev, keys.length);
    for (let i = 0; i < 3; i++) {
        const next = fit(!!extraAt(shown));
        if (next === shown) {
            break;
        }
        shown = next;
    }
    return { shown: shown, hoisted: extraAt(shown) };
}

/// How `label` matches a View more apps search `q` (lower case): 0 when
/// it starts with it, 1 when one of its words does, -1 otherwise.
export function searchMatch(label, q) {
    const name = (label || "").toLowerCase();
    if (name.startsWith(q)) {
        return 0;
    }
    return name.split(/\s+/).some((w) => w.startsWith(q)) ? 1 : -1;
}

/// View more apps' rows for `query`: with no query, the pinned apps that
/// don't fit (`rows.overflow`), `{ divider: true }` and `rows.flyout`,
/// each without the app in use (`hoistedKey`). With one, the apps that match it
/// (searchMatch): `rows.bar`'s, then `{ divider: true }`, then those of
/// `rows.flyout`, `rows.hoisted` and `rows.anchored` (Store), each key
/// once; in each group the names that start with it first, then the
/// others, each by name.
export function moreAppsRows(rows, hoistedKey, query) {
    const flyout = rows.flyout || [];
    if (!query) {
        const over = (rows.overflow || []).filter((e) => e.key !== hoistedKey);
        const rest = flyout.filter((e) => e.key !== hoistedKey);
        return over.length && rest.length ? over.concat([{ key: "", divider: true }], rest) : over.concat(rest);
    }
    const q = query.toLowerCase();
    const seen = new Set();
    const byName = (a, b) => (a.label || "").localeCompare(b.label || "");
    const group = (list) => {
        const starts = [];
        const words = [];
        for (const e of list) {
            const m = seen.has(e.key) ? -1 : searchMatch(e.label, q);
            if (m < 0) {
                continue;
            }
            seen.add(e.key);
            (m === 0 ? starts : words).push(e);
        }
        return starts.sort(byName).concat(words.sort(byName));
    };
    const pinned = group(rows.bar || []);
    const rest = group(flyout.concat(rows.hoisted || [], rows.anchored || []));
    return pinned.length && rest.length ? pinned.concat([{ key: "", divider: true }], rest) : pinned.concat(rest);
}

// View more apps' list (TASK-0559), read from Teams 26334's own code
// (async-entry Tht and its Griffel classes) and checked on testpc1:
// - the list (menuScrollContainer) is 420 px tall, at most half the
//   window (30% in a window 400 px tall or less), and scrolls;
// - it fits its rows instead (height: fit-content) while View more apps
//   lists fewer than 10 apps without a search; a search doesn't change
//   that, so with 10 or more apps the flyout keeps its height and the
//   rows found sit at its top;
// - with nothing found it shows "No results found", a divider and the
//   tenant's first app acquisition link ("Search in Store", which opens
//   the Store's search for the text) in a box of that same full height,
//   with no Store footer;
// - with text in the box, a clear button (Dismiss 20, "Clear search")
//   sits at its right end; it empties the box and focuses it.

/// The list's tallest height in a window `windowHeight` tall.
export function flyoutListCap(windowHeight) {
    return Math.min(420, windowHeight * (windowHeight <= 400 ? 0.3 : 0.5));
}

/// Whether the list fits its rows: fewer than 10 apps to list without a
/// search (`count`), unless it shows No results found.
export function flyoutListFits(count, noResults) {
    return !noResults && count < 10;
}
