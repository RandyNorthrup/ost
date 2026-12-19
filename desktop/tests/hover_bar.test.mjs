// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Where the message hover bar goes (desktop/qml/hover_bar.js, TASK-0475),
// with Node's own test runner: `node --test desktop/tests/`. The cases are
// what Teams desktop showed on 2026-12-03 (ost-test1's chat with OST Test
// 3, on winpc: testpc1 and testpc2 were in another agent's meeting test).
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import vm from "node:vm";

const SOURCE = readFileSync(new URL("../qml/hover_bar.js", import.meta.url), "utf8")
    .replace(/^\.pragma library\s*$/m, "");
const lib = {};
vm.runInNewContext(SOURCE + "\nObject.assign(out, { barX, inSafeZone });", { out: lib });
const { barX, inSafeZone } = lib;

// OST's chat bar: 7 + 6 x 32 + 8 (reactions, More reactions, divider),
// one action, More options, 7 (Teams desktop 26334: 246 wide).
const BAR = 7 + 6 * 32 + 8 + 32 + 32 + 7;

test("a long message's bar sits on its end edge", () => {
    // Incoming, 600 wide at x 64 in an 1000-wide list.
    assert.equal(barX(64, 600, BAR, 1000), 664 - BAR);
    // Your own, ending at the list's right gutter.
    assert.equal(barX(400, 560, BAR, 1000), 960 - BAR);
});

test("your short message's bar still ends with the bubble (room on its left)", () => {
    // Teams: "ok" on the right, the bar's end on the bubble's end.
    assert.equal(barX(920, 40, BAR, 1000), 960 - BAR);
});

test("a short incoming message's bar starts at the list's edge, not under the sidebar", () => {
    // The reported bug: end-aligned it would start at 64 + 40 - BAR < 0.
    // Teams shifts it to start exactly at the list's start (its "ok" from
    // OST Test 3: bar at the chat pane's left border, full width and in a
    // half-screen window).
    assert.ok(64 + 40 - BAR < 0);
    assert.equal(barX(64, 40, BAR, 1000), 0);
    // Just narrow enough to fit: unchanged.
    assert.equal(barX(64, BAR - 64, BAR, 1000), 0);
    assert.equal(barX(64, BAR - 60, BAR, 1000), 4);
});

test("the bar never leaves the list on either side", () => {
    for (const area of [200, 300, BAR, 400, 1000])
        for (const ax of [0, 16, 64, 120])
            for (const aw of [10, 40, 150, 300, 900]) {
                if (ax + aw > area) continue;
                const x = barX(ax, aw, BAR, area);
                assert.ok(x >= 0, `x ${x} for ${ax}+${aw} in ${area}`);
                if (BAR <= area) assert.ok(x + BAR <= area, `end ${x + BAR} for ${ax}+${aw} in ${area}`);
            }
});

test("a narrow list keeps the bar's start (reactions) in view", () => {
    // Narrower than the bar: pinned to the list's start.
    assert.equal(barX(64, 40, BAR, 200), 0);
    assert.equal(barX(0, 180, BAR, 200), 0);
});

test("a message running past the list's end keeps the bar inside", () => {
    assert.equal(barX(200, 300, BAR, 400), 400 - BAR);
});

test("channel posts and replies (anchor at 0) stay inside their card", () => {
    // Post card 800 wide: 10 in from its end.
    assert.equal(barX(0, 790, BAR, 800), 790 - BAR);
    // A card narrower than the bar: from its start.
    assert.equal(barX(0, 240, BAR, 250), 0);
});

test("the bar sits on a whole pixel, as Teams' popover", () => {
    // Teams desktop 26334 (2026-12-14): a bubble from 558 to 838.52 had its
    // 246 px bar at 593, not 592.52.
    assert.equal(barX(558, 280.52, 246, 1172), 593);
    assert.equal(barX(558, 280.27, 246, 1172), 592);
});

// Fluent's safe zone (TASK-0852): a 246 x 32 bar at (600, 100), sitting on
// the top edge (y 132) of a bubble from x 300 to 846; the message above's
// bubble is 300 to 846 wide too, from y 90 to 130.
const R = [600, 100, 246, 32];

test("leaving a bubble towards its bar keeps it while the pointer heads there", () => {
    // Out through the top edge at x 320, far from the bar.
    const zone = (x, y) => inSafeZone(x, y, 320, 132, ...R);
    assert.ok(zone(320, 132), "the point it left from");
    assert.ok(zone(420, 125), "on the way up and over to the bar");
    assert.ok(zone(600, 110), "at the bar's start");
    assert.ok(zone(700, 116), "on the bar");
});

test("anywhere else the zone is over: the message above gets its own bar", () => {
    const zone = (x, y) => inSafeZone(x, y, 320, 132, ...R);
    assert.ok(!zone(320, 110), "straight up into the message above");
    assert.ok(!zone(250, 125), "back away from the bar");
    assert.ok(!zone(500, 95), "above the line to the bar's top corner");
    assert.ok(!zone(320, 150), "down, away from the bar");
});

test("leaving right under the bar, the zone is the bar itself", () => {
    const zone = (x, y) => inSafeZone(x, y, 700, 132, ...R);
    assert.ok(zone(700, 120));
    assert.ok(!zone(560, 120), "beside the bar, over the message above");
});

test("the tolerance is a px around the zone, not along its sides' lines", () => {
    // Left just under the bar's bottom edge, then 70 px straight away from
    // it: out, though on the line of the zone's lower side (Codex on #687).
    assert.ok(!inSafeZone(250, 135, 320, 135, ...R));
    assert.ok(inSafeZone(321, 135, 320, 135, ...R), "a px from where it left");
    assert.ok(inSafeZone(450, 134, 320, 135, ...R), "on the way, along the lower side");
});
