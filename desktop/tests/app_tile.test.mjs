// The app bar's tiles as Teams desktop draws them (desktop/qml/
// app_tile.mjs, TASK-0555): `node --test desktop/tests/`. Teams draws
// Shifts (not a core app) from its definition's outline icon, a filled
// square with the clock hand cut out, in the tile's colour: #616161
// (colorNeutralForeground3), brand once selected. OST drew its glyphs and
// outline icons #424242 when not selected.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { barIcon, flyoutTile, tint } from "../qml/app_tile.mjs";

const RAIL = readFileSync(new URL("../qml/AppRail.qml", import.meta.url), "utf8");
const THEME = readFileSync(new URL("../qml/Theme.qml", import.meta.url), "utf8");

// Shapes of api::app_bar's BarApp (the URLs are placeholders).
const SHIFTS = {
    id: "42f6c1da-a241-483a-a3cc-4f5be9185951",
    name: "Shifts",
    core: false,
    icon: "https://example.test/shifts-large.png",
    outline: "https://example.test/shifts-small.png",
};
const CORE = {
    id: "00000000-0000-4000-8000-000000000001",
    name: "A core app",
    core: true,
    icon: "https://example.test/core-large.png",
    outline: "https://example.test/core-small.png",
};

test("an app that isn't core shows its outline icon", () => {
    assert.deepEqual(barIcon(SHIFTS), { outline: SHIFTS.outline, color: "" });
    // No outline icon: its colour icon, as a mask.
    assert.deepEqual(barIcon({ ...SHIFTS, outline: "" }), { outline: SHIFTS.icon, color: "" });
});

test("a core app without a glyph shows its colour icon as it is", () => {
    assert.deepEqual(barIcon(CORE), { outline: "", color: CORE.icon });
    assert.deepEqual(barIcon({ ...CORE, icon: "" }), { outline: "", color: "" });
});

test("View more apps shows the colour icon unless OST draws a glyph", () => {
    assert.equal(flyoutTile(SHIFTS, undefined), SHIFTS.icon);
    assert.equal(flyoutTile(CORE, undefined), CORE.icon);
    assert.equal(flyoutTile(CORE, "ticket-diagonal-20"), "");
});

test("a tile is NeutralForeground3, brand when selected", () => {
    const theme = { brand: "#5B5FC7", textSecondary: "#616161", icon: "#424242" };
    assert.equal(tint(false, theme), "#616161");
    assert.equal(tint(true, theme), "#5B5FC7");
    // textSecondary is Fluent's NeutralForeground3 in every theme.
    assert.match(THEME, /property color textSecondary: pick\("#616161", "#ADADAD", "#FFFFFF"\)/);
});

test("the rail draws its tiles with app_tile.mjs", () => {
    assert.match(RAIL, /import "app_tile\.mjs" as AppTile/);
    const entry = RAIL.match(/function entryFor\(a\) \{([\s\S]*?)\n {4}\}/);
    assert.ok(entry, "AppRail.qml has entryFor");
    assert.match(entry[1], /AppTile\.barIcon\(a\)/);
    // The glyph and the outline icon's fill both take the tile's colour.
    const glyph = RAIL.match(/FluentIcon \{\n {20}visible: !modelData\.iconUrl && !modelData\.image([\s\S]*?)\n {16}\}/);
    assert.ok(glyph, "the rail has its glyph");
    assert.match(glyph[1], /AppTile\.tint\(parent\.selected, theme\)/);
    const fill = RAIL.match(/id: appOutlineFill([\s\S]*?)\n {16}\}/);
    assert.ok(fill, "the rail has the outline icon's fill");
    assert.match(fill[1], /AppTile\.tint\(parent\.selected, theme\)/);
    assert.doesNotMatch(glyph[1] + fill[1], /theme\.icon/);
    // The outline icon's alpha is kept (soft edges), not cut at 0.
    const mask = RAIL.match(/maskSource: appOutline([\s\S]*?)\n {16}\}/);
    assert.ok(mask, "the rail masks the outline icon");
    assert.match(mask[1], /maskThresholdMin: 0\.5/);
    assert.match(mask[1], /maskSpreadAtMin: 1\.0/);
});
