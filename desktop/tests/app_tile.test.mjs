// The app bar's tiles as Teams desktop draws them (desktop/qml/
// app_tile.mjs, TASK-0555): `node --test desktop/tests/`. Teams draws
// Shifts (not a core app) from its definition's outline icon, a filled
// square with the clock hand cut out, in the tile's colour: #616161
// (colorNeutralForeground3), brand once selected. OST drew its glyphs and
// outline icons #424242 when not selected.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { barIcon, flyoutTile, hoisted, moreAppsRows, searchMatch, tint } from "../qml/app_tile.mjs";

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

// TASK-0556: Teams 26334 (async-entry module 221020) hoists the app in use
// onto the bar only while the bar doesn't show it, and works it out again
// on every selection; checked on testpc1. OST kept the app opened from View
// more apps on the bar after you picked another app.
test("the app in use shows under the pinned apps only while it's in use", () => {
    const bar = ["activity", "chat", "calendar", "calls", "onedrive", "copilot"];
    const anchored = ["add", "more"];
    // Shifts from View more apps (or a link, or Back).
    assert.equal(hoisted("shifts", bar, anchored), "shifts");
    // Pick Calendar: Shifts leaves the bar at once.
    assert.equal(hoisted("calendar", bar, anchored), "");
    // Another app from View more apps takes the place.
    assert.equal(hoisted("app:loop", bar, anchored), "app:loop");
    // Store and View more apps are never hoisted, nor is nothing.
    assert.equal(hoisted("add", bar, anchored), "");
    assert.equal(hoisted("more", bar, anchored), "");
    assert.equal(hoisted("", bar, anchored), "");
});

test("View more apps leaves out the app in use; a search finds every app", () => {
    const row = (key, label) => ({ key, label });
    const rows = {
        flyout: [row("shifts", "Shifts"), row("app:loop", "Loop"), row("onenote", "OneNote"), row("app:viva", "Viva Learning")],
        bar: [row("calendar", "Calendar"), row("calls", "Calls"), row("chat", "Chat"), row("onedrive", "OneDrive")],
        hoisted: [row("shifts", "Shifts")],
        anchored: [row("add", "Store")],
    };
    const keys = (q) => moreAppsRows(rows, "shifts", q).map((e) => (e.divider ? "|" : e.key));
    assert.deepEqual(keys(""), ["app:loop", "onenote", "app:viva"]);
    // Teams on testpc1: Shi → Shifts; Cal → Calendar, Calls; Sto → Store;
    // o → OneDrive, a divider, OneNote (not Loop: no word starts with o).
    assert.deepEqual(keys("shi"), ["shifts"]);
    assert.deepEqual(keys("Cal"), ["calendar", "calls"]);
    assert.deepEqual(keys("sto"), ["add"]);
    assert.deepEqual(keys("o"), ["onedrive", "|", "onenote"]);
    // A word's start matches; the middle of a word doesn't.
    assert.deepEqual(keys("learn"), ["app:viva"]);
    assert.deepEqual(keys("ift"), []);
    // Nothing in use: every unpinned app.
    assert.deepEqual(moreAppsRows(rows, "", "").map((e) => e.key), ["shifts", "app:loop", "onenote", "app:viva"]);
});

test("a search lists the names that start with it first, each group by name", () => {
    const row = (key, label) => ({ key, label });
    const rows = { flyout: [row("pulse", "Viva Pulse"), row("polly", "Polly"), row("planner", "Planner")], bar: [], hoisted: [], anchored: [] };
    assert.deepEqual(moreAppsRows(rows, "", "p").map((e) => e.key), ["planner", "polly", "pulse"]);
    assert.equal(searchMatch("Viva Pulse", "pu"), 1);
    assert.equal(searchMatch("Polly", "po"), 0);
    assert.equal(searchMatch("Loop", "o"), -1);
});

test("the rail keeps no list of opened apps", () => {
    assert.doesNotMatch(RAIL, /property var opened\b/);
    const hoist = RAIL.match(/readonly property var hoistedEntries: ([^\n]*)/);
    assert.ok(hoist, "AppRail.qml has hoistedEntries");
    assert.match(hoist[1], /AppTile\.hoisted\(current, barEntries\.map\(a => a\.key\), \["add", "more"\]\)/);
    assert.match(RAIL, /barEntries\.concat\(hoistedEntries\)/);
    // A bar app found by a search opens as its tile does (pickNow).
    assert.match(RAIL, /function openAppNow\(key\) \{[^}]*barEntries\.some\(a => a\.key === key\)\) pickNow\(key\)\n\s*else current = key/);
    // Escape empties a search first; an unpinned Store stays at a search's foot.
    assert.match(RAIL, /Keys\.onEscapePressed: \{ if \(appSearch\.text\) appSearch\.text = ""; else moreApps\.close\(\) \}/);
    assert.match(RAIL, /visible: root\.storeUnpinned && \(!appSearch\.text \|\| moreApps\.shown\.length > 0\)/);
    assert.match(RAIL, /readonly property var shown: root\.moreAppsFor\(appSearch\.text\)/);
    const more = RAIL.match(/function moreAppsFor\(query\) \{([\s\S]*?)\n {4}\}/);
    assert.ok(more, "AppRail.qml has moreAppsFor");
    assert.match(more[1], /AppTile\.moreAppsRows\(/);
    assert.match(more[1], /hoistedKey, query\)/);
});
