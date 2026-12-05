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
