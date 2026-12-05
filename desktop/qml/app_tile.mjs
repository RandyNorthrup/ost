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
// - A pinned app is never hoisted.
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

/// How `label` matches a View more apps search `q` (lower case): 0 when
/// it starts with it, 1 when one of its words does, -1 otherwise.
export function searchMatch(label, q) {
    const name = (label || "").toLowerCase();
    if (name.startsWith(q)) {
        return 0;
    }
    return name.split(/\s+/).some((w) => w.startsWith(q)) ? 1 : -1;
}

/// View more apps' rows for `query`: with no query, `rows.flyout` without
/// the app in use (`hoistedKey`). With one, the apps that match it
/// (searchMatch): `rows.bar`'s, then `{ divider: true }`, then those of
/// `rows.flyout`, `rows.hoisted` and `rows.anchored` (Store), each key
/// once; in each group the names that start with it first, then the
/// others, each by name.
export function moreAppsRows(rows, hoistedKey, query) {
    const flyout = rows.flyout || [];
    if (!query) {
        return flyout.filter((e) => e.key !== hoistedKey);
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
