// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// The harness's overlap and clipping analysis (desktop/qml/overlap_scan.mjs).
// `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { analyze, intersect, contains, seen, describe, allowed, ALLOW, badgeOnIcon, clipWith, axisEdges } from "../qml/overlap_scan.mjs";

let next = 0;
/** A node with defaults: visible, opaque, main layer, no clip. */
function node(p, kind, x, y, w, h, extra = {}) {
    return { i: next++, p, type: extra.type || kind, name: "", path: extra.path || kind, kind, x, y, w, h,
             op: 1, vis: true, clip: null, clipBy: -1, scroll: false, ownClip: false, layer: "main", layout: false, ...extra };
}
function snap(build) {
    next = 0;
    const root = node(-1, "item", 0, 0, 800, 600, { type: "Main", path: "Main" });
    const nodes = [root, ...build(root)];
    return { window: { w: 800, h: 600 }, nodes };
}
const kinds = r => r.findings.map(f => f.kind).sort();

test("geometry helpers", () => {
    assert.deepEqual(intersect({ x: 0, y: 0, w: 10, h: 10 }, { x: 5, y: 5, w: 10, h: 10 }), { x: 5, y: 5, w: 5, h: 5 });
    assert.equal(intersect({ x: 0, y: 0, w: 10, h: 10 }, { x: 10, y: 0, w: 5, h: 5 }), null);
    assert.ok(contains({ x: 0, y: 0, w: 10, h: 10 }, { x: 1, y: 1, w: 8, h: 8 }));
    assert.ok(!contains({ x: 0, y: 0, w: 10, h: 10 }, { x: 5, y: 5, w: 8, h: 8 }));
    const n = { x: 0, y: 0, w: 100, h: 20, px: 0, py: 0, pw: 150, ph: 20, clip: { x: 0, y: 0, w: 120, h: 600 } };
    assert.deepEqual(seen(n, { w: 800, h: 600 }), { x: 0, y: 0, w: 120, h: 20 });
});

test("a clean row reports nothing", () => {
    const s = snap(root => {
        const row = node(root.i, "item", 0, 0, 300, 40, { layout: false });
        return [row,
            node(row.i, "rect", 0, 0, 300, 40, { fill: true }), // background
            node(row.i, "image", 8, 4, 32, 32),
            node(row.i, "text", 48, 10, 200, 20, { px: 48, py: 10, pw: 120, ph: 20, text: "OST Test 2" })];
    });
    const r = analyze(s);
    assert.deepEqual(r.findings, []);
});

test("text running into an icon is an overlap", () => {
    const s = snap(root => [
        node(root.i, "text", 10, 10, 200, 20, { px: 10, py: 10, pw: 180, ph: 20, text: "A long name that runs" }),
        node(root.i, "image", 150, 10, 20, 20),
    ]);
    const r = analyze(s);
    assert.deepEqual(kinds(r), ["overlap"]);
    assert.equal(r.findings[0].rect.w, 20);
    assert.match(r.findings[0].aDesc, /A long name/);
});

test("touching edges and 1 px anti-aliasing slivers are not overlaps", () => {
    const s = snap(root => [
        node(root.i, "text", 0, 0, 100, 20, { px: 0, py: 0, pw: 100, ph: 20 }),
        node(root.i, "text", 100, 0, 100, 20, { px: 100, py: 0, pw: 100, ph: 20 }),
        node(root.i, "image", 199.5, 0, 20, 20),
    ]);
    assert.deepEqual(analyze(s).findings, []);
});

test("stacked labels whose line boxes touch only in their leading do not overlap", () => {
    // 14 px text in 24 px line boxes: 3.6 px of leading above and below each line
    const s = snap(root => [
        node(root.i, "text", 0, 0, 200, 24, { px: 0, py: 0, pw: 120, ph: 24, fpx: 14, lines: 1 }),
        node(root.i, "text", 0, 21, 200, 24, { px: 0, py: 21, pw: 120, ph: 24, fpx: 14, lines: 1 }),
    ]);
    assert.deepEqual(analyze(s).findings, []);
    // without the font size the whole line box counts
    s.nodes[1].fpx = 0; s.nodes[2].fpx = 0;
    assert.deepEqual(kinds(analyze(s)), ["overlap"]);
});

test("an item and its own descendants never collide", () => {
    const s = snap(root => {
        const img = node(root.i, "image", 0, 0, 100, 100);
        return [img, node(img.i, "text", 10, 10, 50, 20, { px: 10, py: 10, pw: 50, ph: 20 })];
    });
    assert.deepEqual(analyze(s).findings, []);
});

test("a popup over content is intended (another layer)", () => {
    const s = snap(root => [
        node(root.i, "text", 10, 10, 200, 20, { px: 10, py: 10, pw: 200, ph: 20 }),
        node(root.i, "text", 20, 12, 100, 20, { px: 20, py: 12, pw: 100, ph: 20, layer: "popup:0" }),
        node(root.i, "rect", 0, 0, 300, 300, { fill: true, layer: "popup:0" }),
    ]);
    assert.deepEqual(analyze(s).findings, []);
});

test("text wider than its box without elide overflows; elided text does not", () => {
    const s = snap(root => [
        node(root.i, "text", 0, 0, 100, 20, { px: 0, py: 0, pw: 140, ph: 20, text: "Overflowing" }),
        node(root.i, "text", 0, 40, 100, 20, { px: 0, py: 40, pw: 100, ph: 20, elide: true, truncated: true }),
        node(root.i, "text", 0, 80, 100, 20, { px: 0, py: 80, pw: 140, ph: 20, ownClip: true }),
    ]);
    assert.deepEqual(kinds(analyze(s)), ["text-clipped", "text-overflow"]);
    assert.deepEqual(kinds(analyze(s, { reportElided: true })), ["text-clipped", "text-elided", "text-overflow"]);
});

test("content cut by a clipping parent is reported; inside a scroll viewport it is not", () => {
    const s = snap(root => {
        const box = node(root.i, "item", 0, 0, 100, 50, { ownClip: true, type: "Pane", path: "Main/Pane" });
        const view = node(root.i, "item", 200, 0, 100, 50, { ownClip: true, type: "ListView" });
        return [box, view,
            node(box.i, "text", 0, 30, 100, 40, { px: 0, py: 30, pw: 80, ph: 40, clip: { x: 0, y: 0, w: 100, h: 50 }, clipBy: box.i }),
            node(view.i, "text", 200, 30, 100, 40, { px: 200, py: 30, pw: 80, ph: 40, clip: { x: 200, y: 0, w: 100, h: 50 }, clipBy: view.i, scroll: "v" })];
    });
    const r = analyze(s);
    assert.deepEqual(kinds(r), ["clipped"]);
    assert.match(r.findings[0].detail, /Pane/);
});

test("a painted rectangle cutting across text is a cover; a background is not", () => {
    const s = snap(root => [
        node(root.i, "rect", 0, 0, 400, 100, { fill: true }), // background: contains the text
        node(root.i, "text", 10, 10, 200, 20, { px: 10, py: 10, pw: 200, ph: 20, text: "Under the pill" }),
        node(root.i, "rect", 150, 5, 100, 30, { fill: true, type: "Rectangle" }), // drawn after: covers
        node(root.i, "rect", 10, 29, 200, 1, { fill: true }), // underline drawn after, inside the text box
    ]);
    const r = analyze(s);
    assert.deepEqual(kinds(r), ["cover"]);
    assert.equal(r.findings[0].severity, "error");
});

test("children of a layout that overlap", () => {
    const s = snap(root => {
        const row = node(root.i, "item", 0, 0, 300, 40, { type: "RowLayout" });
        return [row,
            node(row.i, "item", 0, 0, 120, 40, { layout: true }),
            node(row.i, "item", 100, 0, 120, 40, { layout: true })];
    });
    assert.deepEqual(kinds(analyze(s)), ["layout-overlap"]);
});

test("invisible, transparent and zero-sized items are ignored", () => {
    const s = snap(root => [
        node(root.i, "text", 0, 0, 100, 20, { px: 0, py: 0, pw: 100, ph: 20 }),
        node(root.i, "text", 10, 0, 100, 20, { px: 10, py: 0, pw: 100, ph: 20, vis: false }),
        node(root.i, "image", 10, 0, 100, 20, { op: 0 }),
        node(root.i, "image", 10, 0, 0, 20),
    ]);
    assert.deepEqual(analyze(s).findings, []);
});

test("content partly outside the window", () => {
    const s = snap(root => [node(root.i, "image", 780, 10, 40, 20)]);
    assert.deepEqual(kinds(analyze(s)), ["offscreen"]);
    assert.deepEqual(analyze(s, { reportOffscreen: false }).findings, []);
});

test("the allowlist moves intended overlaps out of the findings, with their reasons", () => {
    const s = snap(root => [
        node(root.i, "image", 0, 0, 32, 32, { type: "Avatar", path: "Main/Avatar" }),
        node(root.i, "image", 22, 22, 12, 12, { type: "Presence", path: "Main/Presence" }),
    ]);
    const r = analyze(s, { allow: ALLOW, reportOffscreen: false });
    assert.deepEqual(r.findings, []);
    assert.equal(r.allowed.length, 1);
    assert.match(r.allowed[0].reason, /presence/);
    assert.equal(allowed({ kind: "overlap", a: 1, b: 2 }, [{ kind: "overlap", a: "nothing-matches" }], s.nodes), "");
    assert.match(describe(s.nodes[2]), /Presence/);
});

test("many items stay fast (grid buckets, not every pair)", () => {
    const s = snap(root => {
        const out = [];
        for (let k = 0; k < 4000; k++) out.push(node(root.i, "text", (k % 40) * 20, Math.floor(k / 40) * 6, 18, 5, { px: (k % 40) * 20, py: Math.floor(k / 40) * 6, pw: 18, ph: 5 }));
        return out;
    });
    s.window.h = 700;
    const t = Date.now();
    const r = analyze(s);
    assert.deepEqual(r.findings, []);
    assert.ok(Date.now() - t < 2000, `took ${Date.now() - t} ms`);
});

test("a count badge on an icon's corner is Teams' design; over its middle it is not", () => {
    // the app bar: a 24 px icon, a 20x16 pill with "19" at its top-right corner (seen live 2026-12-13)
    const s = snap(root => {
        const icon = node(root.i, "image", 30, 50, 24, 24, { type: "FluentIcon" });
        const pill = node(root.i, "rect", 42, 46, 20, 16, { fill: true });
        return [icon, pill, node(pill.i, "text", 45, 48, 14, 12, { px: 45, py: 48, pw: 14, ph: 12, text: "19" })];
    });
    const r = analyze(s, { reportOffscreen: false });
    assert.deepEqual(r.findings, []);
    assert.equal(r.allowed.length, 2);
    assert.match(r.allowed[0].reason, /badge/);
    // the same pill centred on the icon hides it: reported
    s.nodes[2].x = 32; s.nodes[2].y = 54; Object.assign(s.nodes[3], { x: 35, y: 56, px: 35, py: 56 });
    assert.deepEqual(kinds(analyze(s, { reportOffscreen: false })), ["cover", "overlap"]);
    assert.equal(badgeOnIcon(s.nodes, s.nodes[1], s.nodes[3]), "");
});

test("a vertical list may cut a row at its foot, never at its sides", () => {
    const s = snap(root => {
        const view = node(root.i, "item", 0, 0, 300, 200, { ownClip: true, type: "ListView" });
        const clip = { x: 0, y: 0, w: 300, h: 200 };
        return [view,
            node(view.i, "text", 10, 190, 100, 20, { px: 10, py: 190, pw: 100, ph: 20, clip, clipBy: view.i, scroll: "v" }),
            node(view.i, "text", 250, 40, 100, 20, { px: 250, py: 40, pw: 100, ph: 20, clip, clipBy: view.i, scroll: "v", text: "Call ended 1h 28m" })];
    });
    const r = analyze(s);
    assert.deepEqual(kinds(r), ["clipped"]);
    assert.equal(r.findings[0].cut, "x");
    assert.match(r.findings[0].detail, /at a side/);
    // a horizontal carousel may cut at its sides
    s.nodes[3].scroll = "h"; s.nodes[2].scroll = "h";
    assert.deepEqual(kinds(analyze(s)), ["clipped"]); // now the foot cut counts
});

test("an image with no picture loaded paints nothing, so a placeholder in its place is fine", () => {
    const s = snap(root => {
        const card = node(root.i, "item", 0, 0, 120, 96, { type: "UrlPreviewCard" });
        return [card,
            node(card.i, "image", 0, 0, 120, 96, { type: "Image", px: 60, py: 48, pw: 0, ph: 0 }),
            node(card.i, "graphic", 44, 32, 32, 32, { type: "IconImage" })];
    });
    assert.deepEqual(analyze(s).findings, []);
    s.nodes[2].px = 0; s.nodes[2].py = 0; s.nodes[2].pw = 120; s.nodes[2].ph = 96; // a loaded picture under the icon
    assert.deepEqual(kinds(analyze(s)), ["overlap"]);
});

test("an empty input paints nothing, so a placeholder over it is fine; typed text is content", () => {
    const s = snap(root => {
        const box = node(root.i, "item", 0, 0, 300, 32, { type: "Rectangle" });
        return [box,
            node(box.i, "input", 8, 6, 284, 20, { type: "TextInput", px: 8, py: 6, pw: 0, ph: 0 }),
            node(box.i, "text", 8, 6, 120, 20, { px: 8, py: 6, pw: 90, ph: 20, fpx: 14, lines: 1, text: "Type a name" })];
    });
    assert.deepEqual(analyze(s).findings, []);
    Object.assign(s.nodes[2], { pw: 60, ph: 20 }); // typed text under a still-visible placeholder
    assert.deepEqual(kinds(analyze(s)), ["overlap"]);
});

test("at an app zoom, font size and line boxes are both in window pixels: stacked labels stay clean", () => {
    const z = 0.6, at = (y, t) => node(0, "text", 0, y * z, 200 * z, 24 * z,
        { px: 0, py: y * z, pw: 150 * z, ph: 24 * z, fpx: 14 * z, lines: 1, text: t });
    const s = snap(() => [at(0, "Name"), at(21, "Title")]);
    assert.deepEqual(analyze(s).findings.filter(f => f.kind === "overlap"), []);
});

test("clip edges keep where they came from", () => {
    assert.equal(axisEdges("v"), "tb"); assert.equal(axisEdges("h"), "lr"); assert.equal(axisEdges("vh"), "tblr"); assert.equal(axisEdges(""), "");
    const view = clipWith(null, { x: 0, y: 0, w: 300, h: 200 }, "tb", 1);
    assert.deepEqual(view, { x: 0, y: 0, w: 300, h: 200, free: "tb", by: { l: 1, r: 1, t: 1, b: 1 } });
    // a tile inside, reaching below the viewport's foot: its top and sides are its own, the foot the viewport's
    const tile = clipWith(view, { x: 20, y: 150, w: 60, h: 100 }, "", 2);
    assert.deepEqual(tile, { x: 20, y: 150, w: 60, h: 50, free: "b", by: { l: 2, r: 2, t: 2, b: 1 } });
    // a tie keeps the outer edge
    assert.equal(clipWith(view, { x: 0, y: 0, w: 300, h: 100 }, "", 3).free, "t");
    assert.equal(clipWith(view, { x: 400, y: 0, w: 10, h: 10 }, "", 4), null);
});

test("a clipping item inside a scroll viewport: the viewport's cuts stay exempt, the item's own are reported", () => {
    const s = snap(root => {
        const view = node(root.i, "item", 0, 0, 300, 200, { ownClip: true, type: "Flickable", path: "CalendarView/Flickable" });
        const vclip = clipWith(null, view, "tb", view.i);
        const tile = node(view.i, "item", 20, 150, 60, 100, { ownClip: true, type: "Item", path: "CalendarView/Flickable/Item", clip: vclip, clipBy: view.i, scroll: "v" });
        const tclip = clipWith(vclip, tile, "", tile.i);
        const at = (y, x = 22, w = 50) => node(tile.i, "text", x, y, w, 20, { px: x, py: y, pw: w, ph: 20, clip: tclip, clipBy: tile.i, scroll: "v" });
        return [view, tile,
            at(190), // fits the tile; only the viewport's foot cuts it (partly scrolled out): fine
            at(160, 22, 90), // runs past the tile's right side: the tile's own cut
            at(140)]; // starts above the tile's top: the tile's own cut
    });
    const r = analyze(s, { reportOffscreen: false });
    assert.deepEqual(r.findings.map(f => [f.kind, f.a, f.b, f.cut]), [["clipped", 4, 2, "x"], ["clipped", 5, 2, "y"]]);
    assert.match(r.findings[0].detail, /Item/);
});

test("a short calendar tile's line cut at its right edge is Teams' design; cut at its foot it is not", () => {
    const s = snap(root => {
        const tile = node(root.i, "item", 240, 460, 60, 16, { ownClip: true, type: "Item", path: "CalendarView/Item/Flickable/Item/Rectangle/Item" });
        const clip = { x: 240, y: 460, w: 60, h: 16 };
        return [tile, node(tile.i, "text", 245, 461, 135, 14, { px: 245, py: 461, pw: 135, ph: 14, clip, clipBy: tile.i,
            path: "Flickable/Item/Rectangle/Item/Row/Text", text: "Microsoft Teams Meeting" })];
    });
    const r = analyze(s, { allow: ALLOW, reportOffscreen: false });
    assert.deepEqual(r.findings, []);
    assert.match(r.allowed[0].reason, /calendar tile/);
    s.nodes[2].py = 470; s.nodes[2].y = 470;
    assert.deepEqual(kinds(analyze(s, { allow: ALLOW, reportOffscreen: false })), ["clipped"]);
});
