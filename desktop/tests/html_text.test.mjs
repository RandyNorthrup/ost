// QML's edits of sanitized HTML work on its text or on whole tags (Q25
// audit, release candidate 3 L-5). `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { tokens, rewriteTags, replaceInText, indexInText, afterNames } from "../qml/html_text.mjs";

const escape = s => String(s).replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");

test("tokens are tags, entities and text, in order, covering the whole HTML", () => {
    const html = '<p class="a">R&amp;D &lt;x&gt; & more</p><img src="b"';
    const t = tokens(html);
    assert.deepEqual(t.slice(0, 3), [{ tag: '<p class="a">' }, { text: "R" }, { entity: "&amp;" }]);
    assert.equal(t.map(x => x.tag ?? x.entity ?? x.text).join(""), html);
    assert.deepEqual(t.at(-1), { tag: '<img src="b"' });
});

test("a tag is rewritten whole; text that reads like one stays", () => {
    const html = '<h1>Title</h1><p>&lt;h1&gt; src="ost-contact-card"</p><img src="ost-contact-card" alt="c">';
    const out = rewriteTags(html, tag => {
        if (/^<img\s/.test(tag)) return tag.replace(/(\s)src="ost-contact-card"/, '$1src="icon.svg"');
        const h = /^<(\/?)h([123])>$/.exec(tag);
        return h ? (h[1] ? "</p>" : `<p class="h${h[2]}">`) : tag;
    });
    assert.equal(out, '<p class="h1">Title</p><p>&lt;h1&gt; src="ost-contact-card"</p><img src="icon.svg" alt="c">');
});

test("search terms are marked in text only, never in a tag or an entity", () => {
    const re = /(^|[^A-Za-z0-9_])(amp|ost)/gi;
    const out = replaceInText('<a href="https://ost.example/amp">OST &amp; amp</a>', re, "$1<mark>$2</mark>");
    assert.equal(out, '<a href="https://ost.example/amp"><mark>OST</mark> &amp; <mark>amp</mark></a>');
});

test("a separator is found in the text, not in a link", () => {
    const html = '<p>Agenda <a href="https://x.example/________/y">doc</a></p><div>________________</div><p>Join</p>';
    const at = indexInText(html, "________");
    assert.equal(html.slice(0, at), '<p>Agenda <a href="https://x.example/________/y">doc</a></p><div>');
    assert.equal(indexInText("<p>none</p>", "________"), -1);
});

test("a badge goes after each name, found in the text before escaping", () => {
    const badge = '&nbsp;<img src="badge-16.svg" width="16">';
    // "16" would be found in an earlier badge's markup by a search of the
    // escaped result.
    const out = afterNames("Ann <x> added 16 and Bo", ["Ann <x>", "16", "Bo", "", "missing"], escape, badge);
    assert.equal(out, `Ann &lt;x&gt;${badge} added 16${badge} and Bo${badge}`);
    assert.equal(afterNames("a & b", [], escape, badge), "a &amp; b");
});
