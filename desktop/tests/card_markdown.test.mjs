// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Card Markdown's links, escapes and an Adaptive Card ColumnSet's widths
// (desktop/qml/card_markdown.mjs, TASK-0813, issue #611).
// `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import * as M from "../qml/card_markdown.mjs";

const link = (s) => M.restoreEscapes(M.replaceLinks(M.protectEscapes(s), (text, url) => `<${url}|${text}>`));

// How many characters replaceLinks reads of `text`, those of every part it
// cuts out of it with it.
function charactersRead(text) {
    let read = 0;
    const counted = s => new Proxy(new String(s), {
        get(target, key) {
            if (key === "slice") return (...range) => { const part = s.slice(...range); read += part.length; return counted(part); };
            if (typeof key === "string" && /^\d+$/.test(key)) read++;
            const value = s[key];
            return typeof value === "function" ? value.bind(s) : value;
        },
    });
    M.replaceLinks(counted(text), (label, url) => "<" + url + "|" + label + ">");
    return read;
}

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

test("deeply nested link-shaped text is read in linear time", () => {
    // (Codex on #617: rechecking each label for links made this exponential.)
    const nested = n => "[".repeat(n) + "x" + "](https://a.test)".repeat(n);
    const row = n => "[a](https://b.test) ".repeat(n);
    // The characters read, not the time taken: twice the text, about twice
    // as many. (The short ones first: an exponential reading ends there.)
    for (const text of [nested, row]) {
        for (const n of [8, 1000]) {
            const [once, twice] = [charactersRead(text(n)), charactersRead(text(2 * n))];
            assert.ok(once >= text(n).length, "every character is read: " + once);
            assert.ok(twice < 2.5 * once, text(1) + " times " + n + ": " + once + ", twice that: " + twice);
        }
    }
    const out = link(nested(2000));
    // Only the innermost is a link; the brackets around it stay text.
    assert.ok(out.startsWith("[".repeat(1999) + "<https://a.test|x>"));
    assert.equal(link(row(5000)), "<https://b.test|a> ".repeat(5000));
});

test("a shrinking column follows Teams' flex; its image hangs into the gap, never past it", () => {
    // Teams 26304 (2026-12-15): a 36 px avatar's auto column beside a long
    // auto line shrank to 23.27, the image keeping 36 and hanging into the
    // 12 px gap, the text starting at +51.27 (16 + 23.27 + 12).
    const w = M.columnWidths(["auto", "auto"], [36, 589], 416, 12);
    assert.ok(Math.abs(w[0] - 23.27) < 0.01, "avatar column " + w[0]);
    assert.ok(Math.abs(w[0] + w[1] + 12 - 416) < 1e-9);
    // Its content draws up to the next column: the column and the gap.
    assert.ok(Math.abs(M.columnClip(w, [12, 0], 0) - (w[0] + 12)) < 1e-9);
    // (Codex on #617: a column shrunk to almost nothing must not let its
    // image cover the next column's text: it's cut at that column's edge.)
    const far = M.columnWidths(["auto", "auto"], [36, 20000], 416, 12);
    assert.ok(far[0] < 1);
    assert.ok(M.columnClip(far, [12, 0], 0) < 13);
    assert.equal(M.columnClip([100, 50], [12, 0], 1), 50);
    // A stretch column beside them shrinks too, from 50.
    const s = M.columnWidths(["auto", "stretch", "auto"], [36, 0, 900], 416, 24);
    assert.ok(Math.abs(s[0] + s[1] + s[2] + 24 - 416) < 1e-9);
    assert.ok(Math.abs(s[1] / s[2] - 50 / 900) < 1e-9);
});

test("one line of card HTML cut to fit, the ellipsis inside the open elements", () => {
    const h = '<b style="font-weight:700"><a href="https://x.test" style="color:#4F52B2;font-weight:400">sample[bot]</a></b> commented &amp; more';
    assert.equal(M.visibleLength(h), 28);
    assert.equal(M.truncateHtml(h, 6), '<b style="font-weight:700"><a href="https://x.test" style="color:#4F52B2;font-weight:400">sample\u2026</a></b>');
    assert.equal(M.truncateHtml(h, 13), '<b style="font-weight:700"><a href="https://x.test" style="color:#4F52B2;font-weight:400">sample[bot]</a></b> c\u2026');
    // An entity is one character and is never split.
    assert.equal(M.truncateHtml("a &amp; b", 3), "a &amp;\u2026");
    assert.equal(M.truncateHtml("<br>ab", 1), "<br>a\u2026");
    assert.equal(M.truncateHtml("x", 0), "\u2026");
    // (Characters beyond the BMP count once.)
    assert.equal(M.visibleLength("\u{1F600}a"), 2);
});
