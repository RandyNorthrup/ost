// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// The meeting-chat card's harness (--meeting-chat-card-test, TASK-0931) runs
// read-only on a real test account: it hands the card's saves to itself
// before Settings' Notifications page opens, so the page's Follow-fallback
// sync can't reach Teams (Codex on #839), and lets them go again only after
// its overrides are gone. `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const src = readFileSync(new URL("../qml/HarnessMode_meeting_chat_card_test.qml", import.meta.url), "utf8");

/** The body of `if (step === <expr>) {` or `} else if (step === <expr>) {`, up to the next step. */
function step(expr) {
    const start = src.indexOf("if (step === " + expr + ") {");
    assert.ok(start >= 0, "step " + expr);
    const next = src.indexOf("} else", start + 1);
    return src.slice(start, next < 0 ? undefined : next);
}

test("the saves are the harness's before the page opens", () => {
    const first = step("0");
    const intercept = first.indexOf("m.savesToTest = true");
    const collect = first.indexOf("m.saveForTest.connect(addSave)");
    const opens = first.indexOf("pageForTest(");
    const rail = first.indexOf('rail.current = "settings"');
    assert.ok(intercept >= 0 && collect >= 0 && opens >= 0 && rail >= 0, first);
    assert.ok(intercept < opens && intercept < rail, "savesToTest before the page opens");
    assert.ok(collect < opens && collect < rail, "the collector connected before the page opens");
});

test("they go back only after the overrides are gone, and nothing else saves", () => {
    const reset = step("2 * n + 9");
    const values = reset.indexOf("m.valuesForTest = null");
    const flags = reset.indexOf("m.flagsForTest = null");
    const release = reset.indexOf("m.savesToTest = false");
    const disconnect = reset.indexOf("m.saveForTest.disconnect(addSave)");
    assert.ok(values >= 0 && flags >= 0 && release >= 0 && disconnect >= 0, reset);
    assert.ok(values < release && flags < release && disconnect < release, "overrides gone before the saves go back");
    // The harness never saves through Settings itself.
    assert.ok(!/setProp|changeSetting|setPropForTest/.test(src), "no save of its own");
    assert.equal((src.match(/m\.savesToTest = false/g) || []).length, 1);
});
