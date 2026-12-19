// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// QTBUG-137166 (TASK-0877): reading a Rectangle's `border` from JavaScript makes its pen, and from
// then on Qt Quick draws the rectangle as an opaque black box whenever its colour goes fully
// transparent (6.10.2 and 6.11.2 reproduce it; QSG_NO_DEPTH_BUFFER=1 avoids it). Setting
// `border.width:` / `border.color:` in QML is fine (the border is then really drawn, or width 0
// drops the node). So JavaScript reads of `<item>.border` in OST's QML are listed here, each with
// why it's safe; a new one fails this test until it's checked and added.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";

const dir = new URL("../qml/", import.meta.url);
const ALLOWED = new Map([
    ["EventStagePreview.qml|tile.border.width", "the tile sets its border itself and its colour is opaque"],
    ["CalendarView.qml|c.border.width", "layoutForTest: test-only"],
    ["CalendarView.qml|c.border", "layoutForTest: test-only"],
    ["CalendarView.qml|pk.border.width", "pk sets its border itself (width 0 when flat, so Qt drops the node)"],
    ["CalendarView.qml|pk.border.color", "pk sets its border itself"],
    ["SettingsView.qml|highlight.border.color", "highlightForTest: test-only"],
    ["SettingsView.qml|highlight.border.width", "highlightForTest: test-only"],
    ["HarnessMode_meeting_window_test.qml|f.border.width", "test harness only"],
    ["HarnessMode_meeting_window_test.qml|f.border.color", "test harness only"],
    ["HarnessTimers.qml|f.border.width", "test harness only"],
    ["HarnessTimers.qml|f.border.color", "test harness only"],
    ["CodeBoxes.qml|r.border", "a field of the native helper's JSON, not a Rectangle"],
    ["CodeBoxes.qml|root.border", "CodeBoxes' own number property, not a Rectangle's border"],
    ["FunPicker.qml|font.border", "a field of the editor's font object, not a Rectangle"],
    ["SettingsView.qml|c.border", "the Find in Settings highlight reads a Settings card's border, which the card sets itself (0.67 px, drawn): the pen exists already"],
]);

test("no new JavaScript reads of a Rectangle's border (QTBUG-137166)", () => {
    const found = [];
    for (const name of readdirSync(dir).filter(n => n.endsWith(".qml"))) {
        const src = readFileSync(new URL(name, dir), "utf8");
        // `<id>.border` or `<id>.border.<x>`, not followed by `:` (a property binding in QML)
        for (const m of src.matchAll(/\b([A-Za-z_]\w*)\.border(\.(?:width|color|pixelAligned))?\b(?!\s*:)/g)) {
            if (m[1] === "parent" && /^\s*\./.test(src.slice(m.index + m[0].length))) continue;
            found.push(`${name}|${m[0]}`);
        }
    }
    const fresh = [...new Set(found)].filter(k => !ALLOWED.has(k));
    assert.deepEqual(fresh, [], "JavaScript reads of `.border`: check each can't arm a rectangle that goes fully transparent, then list it here");
});
