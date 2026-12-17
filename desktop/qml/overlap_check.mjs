// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// What a view draws over itself (TASK-0785): walks a Qt Quick item tree in
// paint order (an item, then its children by z, stable) and returns what's
// wrong among the items on show:
//  - "text over text": two texts whose glyph boxes cross (over 3 px both ways;
//    with `inkOf`, by 2 x 2 px or more, but two single lines stacked one over
//    the other whose boxes touch by 3 px or less with their glyphs apart are
//    fine: a day header's date over its weekday);
//  - "text over picture": a text crossing an icon or image that isn't its own;
//  - "text covered": an opaque fill painted after a text, over it;
//  - "picture over picture": two icons or images crossing (over 3 px both
//    ways), neither holding the other;
//  - "picture covered": an opaque fill painted after an icon or image, over
//    it (the event page's … under Join, TASK-0787);
//  - "text overflows its box": a text wider (unwrapped) or taller than its
//    box, with no elide;
//  - "text runs past the side of a list": a list cuts its rows at its top and
//    bottom as they scroll, never at its sides;
//  - "text runs past the window".
// Randy's screenshot (2026-12-13) had the first and the fifth: "Select a chat
// to start messaging" over a chat's rows, and a recording row's text past the
// pane. The test harness's --chat-overlap-test runs it over the chat view at
// several sizes and themes, the Calendar's --cal-overlaps its views, card,
// page, forms and dialogs; desktop/tests/overlap_check.test.mjs over fixtures.
//
// `T` carries Qt's Text enums (the module can't import QtQuick):
// { ElideNone, NoWrap, AlignRight, AlignHCenter, AlignBottom, AlignVCenter }.
//
// Options (`opts`) add rules for whole-window scans (the harness's overlap
// scan, OverlapScan.qml, and its sweep); the chat's and the Calendar's checks
// don't pass them and are unchanged:
//  - layers: each popup in an Overlay is a layer of its own, and so is a
//    flyout raised in the window (z > 0, placed freely, an opaque background
//    over its whole box); pairs across layers aren't compared (a menu or a
//    flyout over the content is its job);
//  - cuts: "text cut off" / "picture cut off", content cut by a clipping parent
//    that isn't a list (with the edges it cuts, `cut`: "x", "y" or "xy");
//  - layouts: "layout items overlap", children of a Row, Column, Grid, Flow or
//    *Layout drawn over each other;
//  - windowHeight: also "runs past the window" at the top and foot, and
//    "picture runs past the window" (what's on show, so a list scrolling it
//    out of view isn't);
//  - allow: [{ kind, a, b, cut, test, reason }] intended findings (kind a
//    string or RegExp; a and b RegExps over the item's "type in text"; cut the
//    cut's edges; test(finding) any extra check); each one met moves its
//    finding to `opts.allowed` (when given) with its reason. ALLOW below is
//    the scan's list. With it, a finding between two children of a row or
//    column with negative spacing carries `stack` ({ spacing, axis }).
// Lists cut at their scroll axes only: a vertical list's top and foot, a
// horizontal list's sides; a cut across is "text runs past the side of a list".

const round = v => Math.round(v * 10) / 10;

// (an item's C++ type: a QML component's "Foo_QMLTYPE_12" is Foo, and a Qt type that a QML file
// gave extra properties, "QQuickColumn_QML_361", is QQuickColumn, so it's still checked as one)
function typeOf(it) { return String(it).replace(/\(0x[0-9a-f]+.*$/, "").replace(/_QMLTYPE_\d+/, "").replace(/_QML_\d+$/, "") }

/** The nearest named (QML-defined) type above an item, to say where it is. */
function placeOf(it) {
    for (let p = it, n = 0; p && n < 12; p = p.parent, n++) {
        const t = typeOf(p);
        if (!/^QQuick/.test(t) && t !== "QObject") return t + (p.objectName ? "#" + p.objectName : "");
    }
    return "";
}

const isFlick = it => !!it && it.contentItem !== undefined && it.flicking !== undefined;
const isText = it => typeof it.text === "string" && it.text.trim() !== "" && it.font !== undefined && it.contentWidth !== undefined && it.width > 0 && it.height > 0;
// (Not Canvas: an avatar's canvas is wider than the circle it draws.)
// (An Image that isn't Ready, an empty source, loading, an error, or has no
// painted size paints nothing: a placeholder drawn in its place is fine.)
const isPicture = it => /Image|SvgIcon|FluentIcon|IconImage/.test(typeOf(it)) && (it.children || []).length === 0
    && (it.status === undefined || it.status === 1) && !(it.paintedWidth === 0 || it.paintedHeight === 0);
// A text field (TextInput, TextEdit) scrolls its text inside itself.
const isInput = it => it.cursorPosition !== undefined;
const isFill = it => typeOf(it) === "QQuickRectangle" && !!it.color && it.color.a > 0.85 && it.width >= 4 && it.height >= 4;

function cross(a, b) {
    const w = Math.min(a.x + a.w, b.x + b.w) - Math.max(a.x, b.x), h = Math.min(a.y + a.h, b.y + b.h) - Math.max(a.y, b.y);
    return w > 3 && h > 3 ? { w: round(w), h: round(h) } : null;
}
function clipTo(r, v) {
    const x = Math.max(r.x, v.x), y = Math.max(r.y, v.y);
    return { x, y, w: Math.max(0, Math.min(r.x + r.w, v.x + v.w) - x), h: Math.max(0, Math.min(r.y + r.h, v.y + v.h) - y) };
}
function isAncestor(a, b) { for (let p = b.parent; p; p = p.parent) if (p === a) return true; return false }
// The row or column that a and b sit under different children of, when it
// overlaps its items on purpose with negative spacing (Teams' live-meeting
// avatar rosters: Conversation.qml's Rows with spacing -10): { spacing, axis }.
// Null when their nearest common parent is anything else.
function stackOf(a, b) {
    for (let p = a.parent; p; p = p.parent) {
        if (!isAncestor(p, b)) continue;
        const t = typeOf(p);
        if (!/^QQuick(Row|Column|Flow|RowLayout|ColumnLayout)$/.test(t) || !(p.spacing < 0)) return null;
        const axis = /Column/.test(t) ? "y" : "x";
        // (the spacing in window pixels, as the overlap is: an app zoom scales both)
        const d = mapRect(p, 0, 0, -p.spacing, -p.spacing);
        return { spacing: p.spacing, axis, px: axis === "x" ? d.w : d.h };
    }
    return null;
}
/** A flyout raised in the window rather than in a Popup (a participants pane
 * over the messages): raised above its siblings (z > 0), placed freely (not by
 * a Row, Column or Layout) and painting an opaque background over its whole
 * box. What's under it is covered by design, as under a popup. */
function raisedPanel(it) {
    if (!((it.z || 0) > 0) || !it.parent || /^QQuick(Row|Column|Grid|Flow)$|Layout$/.test(typeOf(it.parent))) return false;
    if (isFill(it)) return true;
    return Array.prototype.slice.call(it.children || []).some(c => isFill(c) && c.visible !== false
        && Math.abs(c.x) <= 1 && Math.abs(c.y) <= 1 && c.width >= it.width - 2 && c.height >= it.height - 2);
}
/** Whether an item is inside a list (a Flickable, a ListView's content). */
function inList(it) { for (let p = it.parent; p; p = p.parent) if (isFlick(p)) return true; return false }
/** A rectangle of an item's own in window coordinates, its size scaled too
 * (Qt's mapToItem(null, x, y, w, h); test fixtures give only the position). */
function mapRect(it, x, y, w, h) {
    const r = it.mapToItem(null, x, y, w, h);
    return r.width !== undefined ? { x: r.x, y: r.y, w: r.width, h: r.height } : { x: r.x, y: r.y, w, h };
}
/** The ways a list scrolls: "v", "h" or "vh" (a ListView's orientation, or
 * content larger than the view; a list that doesn't scroll yet is vertical). */
function axesOf(list) {
    const h = list.orientation === 1 || (list.contentWidth || 0) > list.width + 1;
    const v = list.orientation === 2 || (list.contentHeight || 0) > list.height + 1 || !h;
    return (v ? "v" : "") + (h ? "h" : "");
}
function meets(a, b, min) {
    const w = Math.min(a.x + a.w, b.x + b.w) - Math.max(a.x, b.x), h = Math.min(a.y + a.h, b.y + b.h) - Math.max(a.y, b.y);
    return w >= min && h >= min ? { w: round(w), h: round(h) } : null;
}
/** Two single-line texts' boxes, one over the other, touching by 3 px or
 * less with their glyphs (ink) apart: no overlap (a 20 px date's descent
 * space over its weekday's line). */
function looseTouch(a, b, inkA, inkB) {
    if (!inkA || !inkB || meets(inkA, inkB, 1)) return false;
    const h = Math.min(a.y + a.h, b.y + b.h) - Math.max(a.y, b.y);
    return h <= 3 && (a.y + a.h <= b.y + 3 || b.y + b.h <= a.y + 3);
}

/** What of an item is on show, cut by its clipping ancestors; with the list
 * that cuts it across its scroll axis (`side`), or the other item that cuts
 * it (`cutBy`) and at which edges (`cut`: "x", "y" or "xy"). */
function shown(it, from) {
    let r = Object.assign(from ? { x: from.x, y: from.y, w: from.w, h: from.h } : mapRect(it, 0, 0, it.width, it.height), { side: "", cutBy: "", cut: "" });
    for (let a = it.parent; a; a = a.parent) {
        if (!a.clip) continue;
        const q = mapRect(a, 0, 0, a.width, a.height);
        const x1 = Math.max(r.x, q.x), y1 = Math.max(r.y, q.y);
        const x2 = Math.min(r.x + r.w, q.x + q.w), y2 = Math.min(r.y + r.h, q.y + q.h);
        const cx = r.w > 0 && (x1 > r.x + 1 || x2 < r.x + r.w - 1), cy = r.h > 0 && (y1 > r.y + 1 || y2 < r.y + r.h - 1);
        const list = isFlick(a) ? a : isFlick(a.parent) ? a.parent : null;
        let side = r.side, cutBy = r.cutBy, cut = r.cut;
        if (list) {
            const ax = axesOf(list);
            if ((cx && !ax.includes("h")) || (cy && !ax.includes("v"))) side = typeOf(list);
        } else if (r.w * r.h > 0 && (cx || cy) && (x2 - x1) * (y2 - y1) < r.w * r.h - 1) {
            cutBy = typeOf(a);
            cut = (cx || cut.includes("x") ? "x" : "") + (cy || cut.includes("y") ? "y" : "");
        }
        r = { x: x1, y: y1, w: Math.max(0, x2 - x1), h: Math.max(0, y2 - y1), side, cutBy, cut };
    }
    return r;
}

/** Where a text's glyphs are (its alignment taken into account; a text
 * field's kept inside it, as it scrolls its text). */
function glyphs(t, T) {
    const w = isInput(t) ? Math.min(t.contentWidth, t.width) : t.contentWidth;
    const h = isInput(t) ? Math.min(t.contentHeight, t.height) : t.contentHeight;
    let x = 0, y = 0;
    if (t.horizontalAlignment === T.AlignRight) x = t.width - w; else if (t.horizontalAlignment === T.AlignHCenter) x = (t.width - w) / 2;
    if (t.verticalAlignment === T.AlignBottom) y = t.height - h; else if (t.verticalAlignment === T.AlignVCenter) y = (t.height - h) / 2;
    return mapRect(t, x, y, w, h);
}

/** Whether an allow rule `r` covers finding `f` (see the header). */
function allows(r, f) {
    const say = x => x ? x.type + " in " + x.in + " " + x.text : "";
    if (r.kind && !(r.kind instanceof RegExp ? r.kind.test(f.kind) : r.kind === f.kind)) return false;
    if (r.a && !r.a.test(say(f.a))) return false;
    if (r.b && !(f.b && r.b.test(say(f.b)))) return false;
    if (r.cut && f.cut !== r.cut) return false;
    return !r.test || r.test(f);
}

/** A small thing on a picture's corner: a presence or count badge on an
 * avatar or icon. At most 20 px, the picture at least 1.4 times as wide, and
 * all of it that's over the picture inside one of the picture's corner squares,
 * so an icon sliding over an avatar's side isn't one. The squares are 40 % of
 * the picture's side, or 50 % on an icon of 24 px or more: Teams' own Chat
 * counter badge (fui-CounterBadge, 16x16) sits at the 24 px icon's x+14, y-4
 * and covers 10x12 of it (the shell agent, live on Teams, 2026-12-15). A
 * counter's pill, a fill at most 20 tall and 32 wide (it widens with digits),
 * counts too: OST's hub tile's covers 12x4 of its icon's corner.
 * Not a parity check: it allows a badge anywhere in that corner band. OST's own
 * Activity badge sits at x+16, y-2 (2 px off Teams') and its two-digit counts
 * spread further into the icon (2026-12-15; the shell agent's fix follows
 * v0.6.0). So an allowed "Activity 25" here doesn't mean OST matches Teams. */
export function badgeOnCorner(f) {
    if (!f.b) return false;
    // (sizes in the app's own pixels: the finding's rectangles are in window pixels, which an app
    // zoom scales by f.zoom)
    const z = f.zoom || 1;
    const small = f.a.w <= 20 * z && f.a.h <= 20 * z ? f.a : f.b.w <= 20 * z && f.b.h <= 20 * z ? f.b : null;
    const pill = !small && f.kind === "picture covered" && f.b.h <= 20 * z && f.b.w <= 32 * z ? f.b : null;
    const badge = small || pill;
    if (!badge) return false;
    const big = badge === f.a ? f.b : f.a;
    if (!pill && big.w < badge.w * 1.4) return false;
    const over = clipTo(badge, big);
    if (over.w <= 0 || over.h <= 0) return false;
    const s = Math.min(big.w, big.h);
    const side = (s >= 24 * z ? 0.5 : 0.4) * s;
    return [[big.x, big.y], [big.x + big.w - side, big.y], [big.x, big.y + big.h - side], [big.x + big.w - side, big.y + big.h - side]]
        .some(([x, y]) => over.x >= x - 1 && over.y >= y - 1 && over.x + over.w <= x + side + 1 && over.y + over.h <= y + side + 1);
}

/** The scan's intended overlaps (OverlapScan.qml passes them). */
export const ALLOW = Object.freeze([
    { kind: /^(picture over picture|text over picture|picture covered)$/, test: badgeOnCorner,
      reason: "a presence or count badge on an avatar's or icon's corner, as Teams draws them" },
    // (The Calendar agent, TASK-0787: Teams cuts a short event tile's one line
    // at its right edge, full height; a cut at its foot is still a defect.)
    // Only event content: one line (at most 17 px tall, the tiles' and month
    // items' 16 px lines) inside the grid's list; a toolbar label, a day
    // header or a dialog's text cut at its side is still a defect.
    { kind: "text cut off", a: /in CalendarView/, cut: "x", test: f => f.inList && f.a.h <= 17 * (f.zoom || 1),
      reason: "a short calendar tile (or a month item, TASK-0753) cuts its one line at its right edge, as Teams does" },
    // (Codex review, #533: the live-meeting avatar rosters overlap each
    // avatar with the next by 10 px, as Teams draws them.) Only between two
    // children of a row or column with negative spacing, and by no more than
    // that spacing along it: anything drawn further over its neighbour is
    // still reported.
    { kind: /^(layout items overlap|picture over picture|picture covered|text covered|text over picture)$/, test: deliberateStack,
      reason: "a row with negative spacing stacks its items on purpose (Teams' live-meeting avatar rosters)" },
]);

/** An overlap no deeper than a negative-spacing row's (or column's) own
 * spacing, between two of its children (`stack`, see stackOf). */
export function deliberateStack(f) {
    const depth = f.stack && f.stack.px !== undefined ? f.stack.px : f.stack && -f.stack.spacing;
    return !!f.stack && !!f.overlap && f.overlap[f.stack.axis === "x" ? "w" : "h"] <= depth + 1;
}

/**
 * The findings under `root` (`windowWidth`: the window's content width).
 * Each is { kind, a, b?, ... } with a and b { type, text, in, x, y, w, h }.
 * `opts.inkOf(text item)`: its glyphs' rectangle in window coordinates
 * (from TextMetrics' tightBoundingRect; null for more than one line). With
 * it, texts that overlap by 2 x 2 px or more count, but for looseTouch.
 */
export function findOverlaps(root, windowWidth, T, limit = 80, opts = {}) {
    const order = [], paint = new Map(), layer = new Map();
    (function walk(it, lay) {
        if (!it || !it.visible || it.opacity < 0.02) return;
        // Children with a negative z are painted before their parent's own
        // content (an inline code box behind a message's text).
        const ch = Array.prototype.slice.call(it.children || []).map((c, i) => ({ c, i }))
            .sort((a, b) => (a.c.z - b.c.z) || (a.i - b.i));
        // (with opts.layers, each popup in an Overlay is a layer of its own,
        // and so is a flyout raised in the window: see raisedPanel)
        const sub = o => opts.layers && /^QQuickOverlay/.test(typeOf(it)) ? "popup:" + o.i : lay;
        if (opts.layers && raisedPanel(it)) lay = "raised:" + order.length;
        for (const o of ch) if (o.c.z < 0) walk(o.c, sub(o));
        paint.set(it, order.length);
        layer.set(it, lay);
        order.push(it);
        for (const o of ch) if (!(o.c.z < 0)) walk(o.c, sub(o));
    })(root, "main");
    const apart = (a, b) => layer.get(a) !== layer.get(b);
    const texts = [], pictures = [], fills = [];
    for (const it of order) {
        if (isText(it)) {
            const v = shown(it);
            if (v.w > 2 && v.h > 2) texts.push({ it, v, g: glyphs(it, T), ink: opts.inkOf ? opts.inkOf(it) : null });
        } else if (isPicture(it)) {
            const v = shown(it);
            if (v.w > 2 && v.h > 2) pictures.push({ it, r: v, box: mapRect(it, 0, 0, it.width, it.height) });
        } else if (isFill(it)) {
            const v = shown(it);
            if (v.w > 2 && v.h > 2) fills.push({ it, r: v });
        }
    }
    const out = [], allow = opts.allow || [];
    // (The text for the report only, never shown as HTML: its angle brackets
    // dropped rather than its tags parsed.)
    const name = (it, r) => ({ type: typeOf(it), text: String(it.text || "").replace(/[<>]/g, "").slice(0, 60), in: placeOf(it), x: round(r.x), y: round(r.y), w: round(r.w), h: round(r.h) });
    const add = (kind, a, ar, b, br, more) => {
        const st = b && opts.allow ? stackOf(a, b) : null;
        // (with the allowances: how many window pixels one of the item's own makes, as an app
        // zoom scales them, so size limits stay in the app's pixels)
        const zm = opts.allow ? mapRect(a, 0, 0, 100, 100).w / 100 : 1;
        const f = Object.assign({ kind, a: name(a, ar) }, b ? { b: name(b, br) } : {}, more || {}, st ? { stack: st } : {},
            opts.allow && Math.abs(zm - 1) > 0.01 ? { zoom: round(zm) } : {});
        const why = allow.find(r => allows(r, f));
        if (why) { if (opts.allowed) opts.allowed.push(Object.assign(f, { reason: why.reason })); return }
        if (out.length < limit) out.push(f);
    };
    const winH = opts.windowHeight;
    for (let m = 0; m < texts.length; m++) {
        const A = texts[m], ink = clipTo(A.g, A.v);
        if (ink.w >= 1 && ink.h >= 1) {
            for (let n = m + 1; n < texts.length; n++) {
                const B = texts[n];
                if (isAncestor(A.it, B.it) || isAncestor(B.it, A.it) || apart(A.it, B.it)) continue;
                const bInk = clipTo(B.g, B.v);
                const o = opts.inkOf ? (looseTouch(ink, bInk, A.ink, B.ink) ? null : meets(ink, bInk, 2)) : cross(ink, bInk);
                if (o) add("text over text", A.it, ink, B.it, bInk, { overlap: o });
            }
            for (const P of pictures) {
                if (isAncestor(P.it, A.it) || isAncestor(A.it, P.it) || apart(P.it, A.it)) continue;
                const o = cross(ink, P.r);
                if (o) add("text over picture", A.it, ink, P.it, P.r, { overlap: o });
            }
            for (const F of fills) {
                if (paint.get(F.it) < paint.get(A.it) || isAncestor(F.it, A.it) || apart(F.it, A.it)) continue;
                const o = cross(ink, F.r);
                if (o) add("text covered", A.it, ink, F.it, F.r, { overlap: o });
            }
        }
        const t = A.it;
        const noWrap = t.wrapMode === undefined || t.wrapMode === T.NoWrap;
        if (!isInput(t) && t.elide === T.ElideNone && ((noWrap && t.contentWidth > t.width + 1.5) || t.contentHeight > t.height + 2.5))
            add("text overflows its box", t, A.g, null, null, { content: [round(t.contentWidth), round(t.contentHeight)], box: [round(t.width), round(t.height)] });
        if (A.v.side && A.v.h > 2) add("text runs past the side of a list", t, A.g, null, null, { shownW: round(A.v.w) });
        // (what's on show: glyphs a list scrolls out of view aren't past the window)
        else if (ink.w > 0 && (ink.x + ink.w > windowWidth + 1 || ink.x < -1 || (winH && (ink.y + ink.h > winH + 1 || ink.y < -1))))
            add("text runs past the window", t, A.g, null, null, { window: winH ? [windowWidth, winH] : windowWidth });
        if (opts.cuts) {
            // the glyphs, not the box, cut by a clipping parent that isn't a list
            const vg = shown(t, A.g);
            if (vg.cutBy && vg.w * vg.h < A.g.w * A.g.h - 2)
                add("text cut off", t, A.g, null, null, { by: vg.cutBy, cut: vg.cut, shown: [round(vg.w), round(vg.h)], inList: inList(t) });
        }
    }
    for (let m = 0; m < pictures.length; m++) {
        const P = pictures[m];
        for (let n = m + 1; n < pictures.length; n++) {
            const Q = pictures[n];
            if (isAncestor(P.it, Q.it) || isAncestor(Q.it, P.it) || apart(P.it, Q.it)) continue;
            const o = cross(P.r, Q.r);
            if (o) add("picture over picture", P.it, P.r, Q.it, Q.r, { overlap: o });
        }
        for (const F of fills) {
            if (paint.get(F.it) < paint.get(P.it) || isAncestor(F.it, P.it) || isAncestor(P.it, F.it) || apart(F.it, P.it)) continue;
            const o = cross(P.r, F.r);
            if (o) add("picture covered", P.it, P.r, F.it, F.r, { overlap: o });
        }
        if (opts.cuts && P.r.cutBy) add("picture cut off", P.it, P.box, null, null, { by: P.r.cutBy, cut: P.r.cut, shown: [round(P.r.w), round(P.r.h)] });
        // (what's on show, as for text: a list scrolling a picture out of view
        // hides that part, so it isn't past the window)
        if (winH && P.r.w > 0 && P.r.h > 0 && (P.r.x + P.r.w > windowWidth + 1 || P.r.x < -1 || P.r.y + P.r.h > winH + 1 || P.r.y < -1) && !P.r.side)
            add("picture runs past the window", P.it, P.box, null, null, { window: [windowWidth, winH] });
    }
    if (opts.layouts) {
        // children of a positioner or layout, drawn over each other
        const groups = new Map();
        for (const it of order) {
            if (!it.parent || !/^QQuick(Row|Column|Grid|Flow)$|Layout$/.test(typeOf(it.parent)) || !(it.width > 3 && it.height > 3)) continue;
            if (!groups.has(it.parent)) groups.set(it.parent, []);
            groups.get(it.parent).push({ it, r: mapRect(it, 0, 0, it.width, it.height) });
        }
        for (const kids of groups.values()) {
            for (let m = 0; m < kids.length; m++) for (let n = m + 1; n < kids.length; n++) {
                const o = cross(kids[m].r, kids[n].r);
                if (o) add("layout items overlap", kids[m].it, kids[m].r, kids[n].it, kids[n].r, { overlap: o, layout: typeOf(kids[m].it.parent) });
            }
        }
    }
    return out;
}
