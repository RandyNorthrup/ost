// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// An event body's own text colours on a dark page (desktop/qml/body_colors.mjs,
// TASK-0829). `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import * as B from "../qml/body_colors.mjs";

const DARK = "#292929", HC = "#000000";

// The Join block of Teams' meeting template, as f20d_812_page showed it
// (#242424 text, the links their own).
const TEMPLATE = '<div style="margin-bottom:24px"><span style="font-size:24px;font-weight:700;color:#242424">Microsoft Teams meeting</span></div>'
    + '<div><span style="font-size:14px;color:#242424">Join: </span><a href="https://teams.microsoft.com/meet/1" style="font-size:14px;color:#5B5FC7">https://teams.microsoft.com/meet/1</a></div>'
    + '<div><span style="font-size:14px;color:#616161">Meeting ID: </span><span style="color:rgb(36, 36, 36)">123 456</span></div>';

test("the meeting template's dark text is dropped on the Dark card, its sizes kept", () => {
    const out = B.readableOn(TEMPLATE, DARK);
    assert.ok(!/#242424/i.test(out), out);
    assert.ok(!/rgb\(36, 36, 36\)/.test(out), out);
    assert.ok(!/#616161/i.test(out), out);
    assert.match(out, /style="font-size:24px;font-weight:700"/);
    assert.match(out, /style="margin-bottom:24px"/);
    assert.match(out, /href="https:\/\/teams.microsoft.com\/meet\/1"/);
});

test("and on High contrast's black", () => {
    assert.ok(!/#242424|#616161|rgb\(36/i.test(B.readableOn(TEMPLATE, HC)));
});

test("a colour that reads keeps its own", () => {
    const html = '<span style="color:#FFB900">Due</span><span style="color: white !important">x</span><font color="#ffffff">y</font>';
    assert.equal(B.readableOn(html, DARK), html);
});

test("font tags lose a colour that can't be read, whatever its quoting", () => {
    assert.equal(B.readableOn('<font face="Segoe UI" color="#000000">a</font>', DARK), '<font face="Segoe UI">a</font>');
    assert.equal(B.readableOn("<font color='black' size=2>a</font>", DARK), "<font size=2>a</font>");
    assert.equal(B.readableOn("<font color=#111>a</font>", DARK), "<font>a</font>");
});

test("backgrounds, borders and colours it can't read stay as written", () => {
    const html = '<p style="background-color:#000000;border-color:#000000;color:windowtext;font-family:&quot;Segoe UI&quot;,sans-serif">a</p>';
    assert.equal(B.readableOn(html, DARK), html);
    // A data-style attribute isn't a style.
    assert.equal(B.readableOn('<p data-style="color:#000">a</p>', DARK), '<p data-style="color:#000">a</p>');
});

test("single-quoted styles too", () => {
    assert.equal(B.readableOn("<p style='color:#242424;margin:0'>a</p>", DARK), "<p style='margin:0'>a</p>");
});

test("contrast is WCAG's", () => {
    assert.equal(Math.round(B.contrast([0, 0, 0], [255, 255, 255])), 21);
    assert.equal(B.contrast([41, 41, 41], [41, 41, 41]), 1);
    assert.deepEqual(B.parseColor("#abc"), [170, 187, 204]);
    assert.deepEqual(B.parseColor("rgba(1, 2, 3, 0.5)"), [1, 2, 3]);
    assert.equal(B.parseColor("currentColor"), null);
});
