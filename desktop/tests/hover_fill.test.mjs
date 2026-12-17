// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// TASK-0877: under WSLg, the people hover card's email row, going from its hover colour to
// "transparent", was drawn as a black bar (window alpha 0, (0,0,0,0) over the opaque card; on
// screen a solid black row). The card's hover fills now fall back to the colour under them, so
// none of them is ever fully transparent.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const qml = readFileSync(new URL("../qml/HoverCard.qml", import.meta.url), "utf8");

test("no hover fill in the hover card goes fully transparent", () => {
    // `color: <hover handler>.hovered ? <hover colour> : <unhovered colour>` on a fill
    const fills = [...qml.matchAll(/color:\s*(\w+)\.hovered\s*\?\s*([^:\n]+?)\s*:\s*([^\n;]+)/g)];
    assert.ok(fills.length >= 6, `found ${fills.length} hover fills`);
    for (const [line, , , unhovered] of fills) {
        assert.ok(!/["']transparent["']|#00[0-9a-f]{6}\b|Qt\.rgba\([^)]*,\s*0\s*\)/i.test(unhovered.trim()),
            `a hover fill that goes fully transparent: ${line.trim()}`);
    }
});
