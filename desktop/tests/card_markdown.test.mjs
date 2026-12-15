// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Card Markdown's links, escapes and an Adaptive Card ColumnSet's widths
// (desktop/qml/card_markdown.mjs, TASK-0813, issue #611).
// `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import * as M from "../qml/card_markdown.mjs";

const link = (s) => M.restoreEscapes(M.replaceLinks(M.protectEscapes(s), (text, url) => `<${url}|${text}>`));

test("link text may hold balanced brackets (a GitHub app's name)", () => {
    assert.equal(link("[sample[bot]](https://github.com/apps/sample) commented on this pull request."),
        "<https://github.com/apps/sample|sample[bot]> commented on this pull request.");
    assert.equal(link("**[sample[bot]](https://github.com/apps/sample)** and [#12 Fix [x]](https://github.com/o/r/pull/12)"),
        "**<https://github.com/apps/sample|sample[bot]>** and <https://github.com/o/r/pull/12|#12 Fix [x]>");
});

test("escaped brackets are text, and an escaped link is no link", () => {
    assert.equal(link("[sample\\[bot\\]](https://github.com/apps/sample)"), "<https://github.com/apps/sample|sample[bot]>");
    assert.equal(link("\\[not](https://x.test)"), "[not](https://x.test)");
    assert.equal(link("snake\\_case \\*not bold\\* C:\\\\dir"), "snake_case *not bold* C:\\dir");
    // (A backslash before a letter or digit stays: only punctuation escapes.)
    assert.equal(link("a\\b \\1"), "a\\b \\1");
});

test("what isn't a whole link stays as typed", () => {
    assert.equal(link("[a [b] c"), "[a [b] c");
    assert.equal(link("[a](no close"), "[a](no close");
    assert.equal(link("[a](has space)"), "[a](has space)");
    assert.equal(link("[](https://x.test) []"), "[](https://x.test) []");
    assert.equal(link("x [one](https://a.test) y [two](https://b.test)"), "x <https://a.test|one> y <https://b.test|two>");
});

test("a url keeps balanced parentheses; brackets around a link aren't one", () => {
    assert.equal(link("[Q](https://w.test/Q_(x))."), "<https://w.test/Q_(x)|Q>.");
    assert.equal(link("[see [b](https://in.test)](https://out.test)"), "[see <https://in.test|b>](https://out.test)");
});

test("stand-ins already in the text are dropped, so text can't fake an escape", () => {
    assert.equal(M.restoreEscapes(M.protectEscapes("a\uF05Bb")), "ab");
});

test("the plain text a line shows (natural width)", () => {
    assert.equal(M.plainText("**[sample[bot]](https://github.com/apps/sample)** commented"), "sample[bot] commented");
    assert.equal(M.plainText("_Review_ on \\_private\\_ __x__ *y*"), "Review on _private_ x y");
    assert.equal(M.plainText(undefined), "");
});

test("columns that fit: px, auto content, the rest by weight", () => {
    assert.deepEqual(M.columnWidths(["auto", "stretch"], [32, 0], 400, 8), [32, 360]);
    assert.deepEqual(M.columnWidths(["40px", 1, 3], [], 500, 20), [40, 110, 330]);
    assert.deepEqual(M.columnWidths([undefined, "auto"], [0, 100], 300, 0), [200, 100]);
});

test("columns that don't fit shrink as flex items (0 1 auto, 1 1 50px), never past the set", () => {
    // A long auto line beside a stretch column: both shrink by their size.
    const w = M.columnWidths(["auto", "stretch"], [900, 0], 400, 8);
    assert.equal(Math.round(w[0] + w[1] + 8), 400);
    assert.ok(Math.abs(w[0] / w[1] - 900 / 50) < 1e-9);
    // Two long auto columns and a px avatar: the px keeps its width.
    const v = M.columnWidths(["32px", "auto", "auto"], [0, 600, 200], 400, 16);
    assert.equal(v[0], 32);
    assert.ok(Math.abs(v[1] + v[2] - (400 - 16 - 32)) < 1e-9);
    assert.ok(Math.abs(v[1] / v[2] - 3) < 1e-9);
    // No room at all: the shrinking columns are 0, never negative.
    assert.deepEqual(M.columnWidths(["500px", "auto"], [0, 80], 400, 0), [500, 0]);
});
