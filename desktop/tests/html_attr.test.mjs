// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Attributes read out of sanitized HTML by their whole name (Q25 audit,
// TASK-0581): a data-src or data-href marker, which html_safe keeps, never
// stands in for src or href. `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { tagAttr, rasterDataImage, fileLinkShown, keepBodyParts, linkHrefs, innerFontSizesWin } from "../qml/html_attr.mjs";

const PNG = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==";

// An invite body as html_safe::sanitize returns it (captured from the
// sanitizer at 1a68a246): Outlook's read-only link entity, whose icon has a
// data: src and, after it, a data-src naming another server.
const entity = (a) =>
    "<p>Hi</p><span class=\"entityDelimiterBefore\">​</span>"
    + "<span class=\"_Entity _EType_OWALink _EId_OWALink _EReadonly_1\"><span>" + a
    + "</span></span><span class=\"entityDelimiterAfter\">​</span>";
const fileLink = "<a href=\"https://contoso.sharepoint.com/x\" data-loopstyle=\"linkonly\">"
    + "<img src=\"" + PNG + "\" data-src=\"https://attacker.example/track.png\" width=\"16\">Report.docx</a>";

test("an attribute is read by its whole name, in order", () => {
    const tag = "<img data-src=\"https://a.example/x\" src=\"" + PNG + "\" data-href='https://b.example' alt=\"x src=y\">";
    assert.equal(tagAttr(tag, "src"), PNG);
    assert.equal(tagAttr(tag, "data-src"), "https://a.example/x");
    assert.equal(tagAttr(tag, "href"), null);
    assert.equal(tagAttr(tag, "alt"), "x src=y");
    assert.equal(tagAttr("<a HREF=https://c.example/ title=t>", "href"), "https://c.example/");
    assert.equal(tagAttr("<img data-src=\"x\">", "src"), null);
    assert.equal(tagAttr("<input disabled src=\"" + PNG + "\">", "disabled"), null);
    assert.equal(tagAttr("", "src"), null);
});

test("only a raster data: picture is an icon", () => {
    assert.ok(rasterDataImage(PNG));
    for (const u of ["https://attacker.example/x.png", "file:///etc/passwd", "data:image/svg+xml;base64,PHN2Zz4=", "data:text/html;base64,PGI+", ""])
        assert.ok(!rasterDataImage(u), u);
});

test("a file link's icon is its own data: picture, never a data-src", () => {
    const shown = fileLinkShown(fileLink, "#FAFAFA");
    assert.ok(!shown.includes("attacker.example"), shown);
    assert.ok(shown.includes("<img src=\"" + PNG + "\""), shown);
    // Only a data-src, or a src that isn't a raster data: picture: no icon.
    for (const img of ["<img data-src=\"https://attacker.example/t.png\">", "<img src=\"https://attacker.example/t.png\">", "<img src=\"file:///home/u/x.png\">"]) {
        const s = fileLinkShown("<a href=\"https://contoso.sharepoint.com/x\" data-loopstyle=\"linkonly\">" + img + "Report.docx</a>", "#FAFAFA");
        assert.ok(!s.includes("<img"), s);
    }
});

test("the meeting form's body never gets a picture from a data- marker", () => {
    const r = keepBodyParts(entity(fileLink), "#FAFAFA", () => null);
    assert.ok(!r.html.includes("attacker.example"), r.html);
    assert.ok(r.html.includes("<a href=\"https://contoso.sharepoint.com/x\""), r.html);
    assert.deepEqual(Object.keys(r.links), ["https://contoso.sharepoint.com/x"]);
});

test("a data-href never becomes a link's address or a kept link", () => {
    const a = "<a data-href=\"https://attacker.example/l\" href=\"https://contoso.sharepoint.com/x\" data-loopstyle=\"linkonly\">Report.docx</a>";
    const r = keepBodyParts(entity(a), "#FAFAFA", () => null);
    assert.ok(!r.html.includes("attacker.example\""), r.html);
    assert.ok(r.html.includes("<a href=\"https://contoso.sharepoint.com/x\""), r.html);
    assert.deepEqual(Object.keys(r.links), ["https://contoso.sharepoint.com/x"]);
    // A link with only a data-href isn't a file link at all.
    const only = entity("<a data-href=\"https://attacker.example/l\" data-loopstyle=\"linkonly\">x</a>");
    assert.equal(keepBodyParts(only, "#FAFAFA", () => null).html, only);
    // data-id is not the link's id.
    const ids = keepBodyParts("<a data-id=\"evil\" href=\"https://contoso.example/\">x</a>", "#FAFAFA", () => null).ids;
    assert.deepEqual(ids, {});
    const real = keepBodyParts("<a id=\"m1\" data-id=\"evil\" href=\"https://contoso.example/\">x</a>", "#FAFAFA", () => null);
    assert.deepEqual(real.ids, { "https://contoso.example/": "m1" });
    assert.equal(real.html, "<a data-id=\"evil\" href=\"https://contoso.example/\">x</a>");
});

test("pictures are kept by their own src, sized when they have no width", () => {
    const tag = "<img data-src=\"" + PNG + "\" src=\"" + PNG + "\" data-width=\"9\">";
    const r = keepBodyParts("<p>" + tag + "</p>", "#FAFAFA", () => [1458, 100]);
    assert.deepEqual(Object.keys(r.pictures), [PNG]);
    assert.ok(r.html.startsWith("<p><img width=\"729\" height=\"50\""), r.html);
    // A data-src alone is not a picture to keep.
    assert.deepEqual(keepBodyParts("<img data-src=\"" + PNG + "\">", "#FAFAFA", () => null).pictures, {});
});

test("a message's links are its <a> tags' own http(s) addresses", () => {
    const html = "<p><a data-href=\"https://attacker.example/\" href=\"https://contoso.example/a?x=1&amp;y=2\">a</a>"
        + "<a href=\"mailto:x@contoso.example\">m</a><span data-href=\"https://attacker.example/2\">s</span></p>";
    assert.deepEqual(linkHrefs(html), ["https://contoso.example/a?x=1&y=2"]);
});

test("Outlook's <font size> gives way to the span's own size inside it (TASK-0750)", () => {
    assert.equal(innerFontSizesWin('<font size="2"><span style="font-size:11pt">Agenda</span></font>'),
        '<font><span style="font-size:11pt">Agenda</span></font>');
    assert.equal(innerFontSizesWin('<font face="Calibri" size=2 color="#000"><span style="font-size: 11pt">A</span></font>'),
        '<font face="Calibri" color="#000"><span style="font-size: 11pt">A</span></font>');
});

test("A <font size> keeps its size for text that isn't sized inside it", () => {
    // (Codex, #527: the heading keeps size 5, the detail its 11pt.)
    const mixed = '<font size="5">Heading <span style="font-size:11pt">detail</span></font>';
    assert.equal(innerFontSizesWin(mixed), mixed);
    // All of it sized, through unsized wrappers and nesting: the size goes.
    assert.equal(innerFontSizesWin('<font size="2"><div><span style="font-size:11pt">A <b>b</b></span>&nbsp;<br></div></font>'),
        '<font><div><span style="font-size:11pt">A <b>b</b></span>&nbsp;<br></div></font>');
});

test("A <font size>'s text runs to its own closing tag, nested <font>s included", () => {
    // (Codex, #527: the first </font> is the inner one's; "Heading" is the
    // outer one's own, unsized text.)
    const nested = '<font size="5"><font color="red"><span style="font-size:11pt">detail</span></font>Heading</font>';
    assert.equal(innerFontSizesWin(nested), nested);
    // Every bit of the outer one's text sized, through a nested <font>: its size goes.
    assert.equal(innerFontSizesWin('<font size="2"><font color="red"><span style="font-size:11pt">A</span></font><span style="font-size:11pt">B</span></font>'),
        '<font><font color="red"><span style="font-size:11pt">A</span></font><span style="font-size:11pt">B</span></font>');
    // (An unclosed <font> is left alone.)
    assert.equal(innerFontSizesWin('<font size="2"><span style="font-size:11pt">A</span>'), '<font size="2"><span style="font-size:11pt">A</span>');
});

test("A <font size> with nothing sized inside keeps its size", () => {
    const html = '<font size="4">Big</font><span style="font-size:9pt">small</span>';
    assert.equal(innerFontSizesWin(html), html);
});
