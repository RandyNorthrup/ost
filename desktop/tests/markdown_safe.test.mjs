// Copilot's Markdown made safe for Text.MarkdownText, code left as it is
// (desktop/qml/markdown_safe.mjs, TASK-0459). `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { safeMarkdown } from "../qml/markdown_safe.mjs";

test("outside code: images become links, HTML shows as text", () => {
    assert.equal(safeMarkdown("See ![chart](https://example.invalid/x.png)"), "See [chart](https://example.invalid/x.png)");
    assert.equal(safeMarkdown('Hi <img src="https://example.invalid/x"> there'), 'Hi &lt;img src="https://example.invalid/x"> there');
    assert.equal(safeMarkdown("**Decisions**\n- a < b"), "**Decisions**\n- a &lt; b");
    assert.equal(safeMarkdown(undefined), "");
    assert.equal(safeMarkdown(null), "");
});

test("code spans keep their text", () => {
    assert.equal(safeMarkdown("Use `x < 10` here, <b>not</b> there"), "Use `x < 10` here, &lt;b>not&lt;/b> there");
    assert.equal(safeMarkdown("``a ` <i> ![b](c)`` then <i>"), "``a ` <i> ![b](c)`` then &lt;i>");
    // An unclosed backtick is text.
    assert.equal(safeMarkdown("a ` <b>"), "a ` &lt;b>");
});

test("fenced code blocks keep their text", () => {
    const md = "Before <i>\n```html\n<img src=\"x\">\n![a](b)\n```\nAfter <i>\n~~~\n<p>\n~~~";
    assert.equal(md.replace("Before <i>", "Before &lt;i>").replace("After <i>", "After &lt;i>"), safeMarkdown(md));
    // An unclosed fence runs to the end.
    assert.equal(safeMarkdown("```\n<b>"), "```\n<b>");
    // A shorter or different fence doesn't close it.
    assert.equal(safeMarkdown("````\n```\n<b>\n````\n<b>"), "````\n```\n<b>\n````\n&lt;b>");
});
