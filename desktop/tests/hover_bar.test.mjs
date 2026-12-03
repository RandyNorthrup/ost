// Where the message hover bar goes (desktop/qml/hover_bar.js, TASK-0475),
// with Node's own test runner: `node --test desktop/tests/`. The cases are
// what Teams desktop showed on 2026-12-03 (ost-test1's chat with OST Test 3).
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import vm from "node:vm";

const SOURCE = readFileSync(new URL("../qml/hover_bar.js", import.meta.url), "utf8")
    .replace(/^\.pragma library\s*$/m, "");
const lib = {};
vm.runInNewContext(SOURCE + "\nObject.assign(out, { barX });", { out: lib });
const { barX } = lib;

// OST's chat bar: 7 + 6 x 32 + 8 (reactions, More reactions, divider),
// one action, More options, 6.
const BAR = 7 + 6 * 32 + 8 + 32 + 32 + 6;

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

test("a short incoming message's bar starts at the bubble, not under the sidebar", () => {
    // The reported bug: right-aligned it would start at 64 + 40 - BAR < 0.
    assert.ok(64 + 40 - BAR < 0);
    assert.equal(barX(64, 40, BAR, 1000), 64);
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

test("a message starting near the list's end shifts back inside", () => {
    // Start-aligned would run past the list's end: kept inside instead.
    assert.equal(barX(200, 30, BAR, 400), 400 - BAR);
});

test("channel posts and replies (anchor at 0) stay inside their card", () => {
    // Post card 800 wide: 10 in from its end.
    assert.equal(barX(0, 790, BAR, 800), 790 - BAR);
    // A card narrower than the bar: from its start.
    assert.equal(barX(0, 240, BAR, 250), 0);
});
