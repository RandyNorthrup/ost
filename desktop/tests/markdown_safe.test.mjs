// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Copilot's Markdown made safe for Text.MarkdownText: no picture and no raw
// HTML, whatever the input (desktop/qml/markdown_safe.mjs, TASK-0459,
// TASK-0566). `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { safeMarkdown } from "../qml/markdown_safe.mjs";

// Nothing md4c could load: no "![" (an image) and no "<" (HTML).
const inert = s => !s.includes("![") && !s.includes("<");

test("images become links, HTML shows as text", () => {
    assert.equal(safeMarkdown("See ![chart](https://example.invalid/x.png)"), "See [chart](https://example.invalid/x.png)");
    assert.equal(safeMarkdown('Hi <img src="https://example.invalid/x"> there'), 'Hi &lt;img src="https://example.invalid/x"> there');
    assert.equal(safeMarkdown("**Decisions**\n- a < b"), "**Decisions**\n- a &lt; b");
    assert.equal(safeMarkdown("[notes](https://example.invalid/n) stay links"), "[notes](https://example.invalid/n) stay links");
    assert.equal(safeMarkdown(undefined), "");
    assert.equal(safeMarkdown(null), "");
});

test("a run of ! before [ leaves no image", () => {
    assert.equal(safeMarkdown("!![a](https://example.invalid/p)"), "[a](https://example.invalid/p)");
    assert.equal(safeMarkdown("x !!!![a][r]\n\n[r]: https://example.invalid/p"), "x [a][r]\n\n[r]: https://example.invalid/p");
    assert.equal(safeMarkdown("Wow! [a](b)"), "Wow! [a](b)");
});

test("code is escaped too: md4c's idea of code can't fool it", () => {
    const cases = [
        // Three backticks and a backtick after them: not a fence.
        "```a`b\n![p](https://example.invalid/p)\n<img src=\"https://example.invalid/i\">",
        // An escaped backtick opens no code span.
        "\\` ![p](https://example.invalid/p) <img src=x> `",
        // A code span over two lines.
        "`a\nb` ![p](https://example.invalid/p) <img src=x> `c`",
        // A fence in a list item ends with the item.
        "- item\n  ```\n  x\nafter ![p](https://example.invalid/p) <img src=x>\n```",
        // Inside real code: escaped as well.
        "Use `x < 10` here\n```html\n<img src=\"x\">\n![a](b)\n```"
    ];
    for (const md of cases) {
        const out = safeMarkdown(md);
        assert.ok(inert(out), JSON.stringify(md) + " -> " + JSON.stringify(out));
    }
    assert.equal(safeMarkdown("Use `x < 10` here"), "Use `x &lt; 10` here");
});

test("whatever the input, nothing is left that loads", () => {
    const parts = ["!", "!", "[", "]", "(", ")", "<", ">", "`", "\\", "\n", " ", "~", "-", "a", "&", "img"];
    let seed = 1;
    const rnd = n => { seed = (seed * 1103515245 + 12345) % 2147483648; return seed % n; };
    for (let i = 0; i < 5000; i++) {
        let s = "";
        for (let j = rnd(40); j > 0; j--) s += parts[rnd(parts.length)];
        const out = safeMarkdown(s);
        assert.ok(inert(out), JSON.stringify(s) + " -> " + JSON.stringify(out));
    }
});
