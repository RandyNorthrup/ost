// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// The app rail's glyphs (desktop/qml/AppRail.qml), with Node's own test
// runner: `node --test desktop/tests/`. The rail draws an app's glyph
// regular and, once the app is selected, its "-filled" twin (as Teams
// desktop does), so both files must be built in. Events had no filled
// ticket icon (nor Shifts a filled calendar-clock) until TASK-0554: the
// selected rail button was blank and the log said "icon failed:
// ticket-diagonal-20-filled".
import { test } from "node:test";
import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";

const RAIL = readFileSync(new URL("../qml/AppRail.qml", import.meta.url), "utf8");
const ICONS = new URL("../assets/icons/", import.meta.url);

// Every glyph the rail can show for an app: the `glyphs` map and the
// `extraApps` entries (the apps it can pin besides Teams' own).
function railGlyphs() {
    const names = new Set();
    const glyphs = RAIL.match(/readonly property var glyphs: \(\{([\s\S]*?)\}\)/);
    assert.ok(glyphs, "AppRail.qml has a glyphs map");
    for (const m of glyphs[1].matchAll(/:\s*"([a-z0-9-]+)"/g)) names.add(m[1]);
    const extra = RAIL.match(/readonly property var extraApps: \[([\s\S]*?)\n {4}\]/);
    assert.ok(extra, "AppRail.qml has an extraApps list");
    for (const m of extra[1].matchAll(/icon:\s*"([a-z0-9-]+)"/g)) names.add(m[1]);
    return [...names];
}

test("the rail lists the apps' glyphs", () => {
    const names = railGlyphs();
    assert.ok(names.includes("ticket-diagonal-20"), "Events' glyph is found");
    assert.ok(names.includes("calendar-clock-20"), "Shifts' glyph is found");
    assert.ok(names.length >= 10, `found ${names.length} glyphs`);
});

test("every rail glyph has its regular and filled icon", () => {
    const missing = [];
    for (const n of railGlyphs()) {
        for (const f of [`${n}.svg`, `${n}-filled.svg`]) {
            if (!existsSync(new URL(f, ICONS))) missing.push(f);
        }
    }
    assert.deepEqual(missing, []);
});
