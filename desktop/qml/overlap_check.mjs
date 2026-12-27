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
//    (these two, and "picture over picture", not where an opaque fill painted
//    between the two hides the lower one over all of where they cross: what's
//    drawn on a flyout or a hover bar isn't over the message under it, which
//    is "text covered" by that fill, TASK-1197)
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
//    over its whole box), and so is a flyout named in FLYOUT_LAYERS on an
//    opaque FluentSurface; pairs across layers aren't compared (a menu or a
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

/** An item's type and the nearest named type above it (the report's "type in place"). */
export function nameOf(it) { return { type: typeOf(it), in: placeOf(it) } }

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
    return Array.prototype.slice.call(it.children || []).some(c => isFill(c) && covers(c, it.width, it.height));
}
const covers = (c, w, h) => c.visible !== false && Math.abs(c.x) <= 1 && Math.abs(c.y) <= 1 && c.width >= w - 2 && c.height >= h - 2;
/** A flyout floating over the content: raised (z > 0, placed freely) on an elevated background, an
 * item over all of it holding a shadow and an opaque fill over its whole box (FluentSurface), as the
 * participants flyout over the messages (the 2026-12-17 re-sweep). Laid over a list by design, as
 * a menu is: not a "surface over a list". (Still compared with what's under it otherwise: the hover
 * bar over a message's text is "text covered".) */
function elevatedFlyout(it) {
    if (!((it.z || 0) > 0) || !it.parent || /^QQuick(Row|Column|Grid|Flow)$|Layout$/.test(typeOf(it.parent))) return false;
    return Array.prototype.slice.call(it.children || []).some(c => covers(c, it.width, it.height)
        && Array.prototype.slice.call(c.children || []).some(g => /Shadow/.test(typeOf(g)))
        && Array.prototype.slice.call(c.children || []).some(g => isFill(g) && covers(g, c.width, c.height)));
}
/** Flyouts opened in the window rather than in a Popup that are MEANT to cover what's under them,
 * by objectName: with an opaque FluentSurface (elevatedFlyout, its fill at 0.99 or more) each is a
 * layer of its own, as raisedPanel's, so what it covers isn't "text covered" (TASK-1197: noise
 * that hides real findings). Checks inside it and against the window's edges stay. The hover bar isn't here: it can sit on text someone needs. */
export const FLYOUT_LAYERS = [
    { objectName: "participantsFlyout", reason: "Conversation.qml's participants flyout, as Teams' People flyout (TASK-1197)" },
];
function namedFlyout(it) {
    if (!FLYOUT_LAYERS.some(f => f.objectName === it.objectName) || !elevatedFlyout(it)) return false;
    const op = c => isFill(c) && c.color.a * chainOpacity(c) >= 0.99 && covers(c, it.width, it.height);
    return Array.prototype.slice.call(it.children || []).some(c => Array.prototype.slice.call(c.children || []).some(op));
}
// ---- How opaque a surface is (opts.opacity, Randy 2026-12-16: translucent menus, hover bars and
// sticky bars over a chat or Settings page read as overlaps) ----

/** A Rectangle, or a QML type built on one (a Foo.qml whose root is a Rectangle keeps its own
 * name, so it's known by its properties). */
const isRectLike = it => typeOf(it) === "QQuickRectangle"
    || (it.color !== undefined && it.radius !== undefined && "border" in it && it.gradient !== undefined);
/** How a Rectangle's border is read (opts.borderOf). Reading QML's `border` makes the rectangle's
 * pen, and from then on Qt draws the rectangle as opaque (0,0,0,0), a black box, whenever its colour
 * goes fully transparent (QTBUG-137166; TASK-0877: the scan's own reads turned the hover card's
 * hovered row black once the pointer left it). The scan passes a reader that doesn't make the pen
 * (OverlapScan.qml: WindowTool.rectBorder, null when the rectangle has none); without one (the
 * unit tests' plain objects) the property is read. Never read `border` directly here. */
let borderOf = it => it.border;
const hasOutline = it => { const b = borderOf(it); return !!b && b.width > 0 && !!b.color && b.color.a > 0.02; };
/** The opacity an item is painted with: its own times each of its ancestors'. */
function chainOpacity(it) {
    let o = 1;
    for (let p = it; p; p = p.parent) o *= p.opacity === undefined ? 1 : p.opacity;
    return o;
}
/** A Rectangle's gradient as { stops: [{ p, a }] by position, horizontal }, or null (none, or a
 * preset: a number). */
function stopsOf(it) {
    let g;
    try { g = it.gradient } catch (e) { return null }
    if (!g || typeof g !== "object" || !g.stops || !g.stops.length) return null;
    const stops = Array.prototype.slice.call(g.stops).map(s => ({ p: s.position, a: s.color ? s.color.a : 1 })).sort((a, b) => a.p - b.p);
    // (Gradient.Horizontal is Qt.Horizontal, 1; Vertical, the default, 2)
    return { stops, horizontal: g.orientation === 1 };
}
/** The most alpha a Rectangle's colour (or gradient) has anywhere. */
function peakAlpha(it) {
    const g = stopsOf(it);
    return g ? Math.max(...g.stops.map(s => s.a)) : it.color ? it.color.a : 0;
}
/** How opaque a fill paints over `r` (window coordinates): its colour's alpha, a gradient's least
 * over r's span along it, times the opacity it's painted with (its own and its ancestors'). */
function alphaOver(it, r) {
    const g = stopsOf(it);
    let a = it.color ? it.color.a : 0;
    if (g) {
        const box = mapRect(it, 0, 0, it.width, it.height);
        const o = g.horizontal ? box.x : box.y, len = g.horizontal ? box.w : box.h;
        const from = g.horizontal ? r.x : r.y, to = from + (g.horizontal ? r.w : r.h);
        const s = g.stops;
        const at = v => {
            const t = len > 0 ? Math.min(1, Math.max(0, (v - o) / len)) : 0;
            if (t <= s[0].p) return s[0].a;
            for (let i = 1; i < s.length; i++)
                if (t <= s[i].p) return s[i].p > s[i - 1].p ? s[i - 1].a + (s[i].a - s[i - 1].a) * (t - s[i - 1].p) / (s[i].p - s[i - 1].p) : s[i].a;
            return s[s.length - 1].a;
        };
        a = Math.min(at(from), at(to), ...s.filter(x => o + x.p * len > from && o + x.p * len < to).map(x => x.a));
    }
    return a * chainOpacity(it);
}
/** Items that paint nothing of their own (their children paint): what the walk passes through. */
const isHolder = it => /^QQuick(Item|MouseArea|Flickable|ListView|GridView|PathView|TableView|Row|Column|Grid|Flow|Loader|Repeater|FocusScope|PopupItem|Overlay|RootItem|ContentItem|DropArea|PinchArea|WindowContainer)$|Layout$/.test(typeOf(it))
    || !/^QQuick/.test(typeOf(it)) && !isRectLike(it) && !isPicture(it) && !isText(it);
/** Each painting item under `it` (`it` too): fills (rectangles with some alpha), texts, pictures and
 * anything else that draws (a Canvas, a Shape, an effect), with its shown rectangle. */
function paintersOf(it, out = []) {
    if (!it || !it.visible || it.opacity < 0.02) return out;
    const paints = isRectLike(it) ? peakAlpha(it) > 0.02 || hasOutline(it) : !isHolder(it);
    if (paints && it.width > 0 && it.height > 0) {
        const v = shown(it);
        if (v.w > 0 && v.h > 0) out.push({ it, r: v, fill: isRectLike(it) && peakAlpha(it) > 0.02 });
    }
    for (const c of Array.prototype.slice.call(it.children || [])) paintersOf(c, out);
    return out;
}
/** How opaque `fills` (painters, see paintersOf) are together at window point (x, y): 1 - the
 * product of what each one there lets through; 0 where none is. */
function alphaAt(fills, x, y) {
    let through = 1;
    for (const f of fills)
        if (x >= f.r.x && x <= f.r.x + f.r.w && y >= f.r.y && y <= f.r.y + f.r.h) through *= 1 - Math.min(1, alphaOver(f.it, { x, y, w: 0, h: 0 }));
    return 1 - through;
}
/** A surface (a popup, a bar over a list, a sticky header): its box (what it paints spans, a shadow
 * or other effect around it aside; with no fill at all, its own box too), its background's least
 * opacity over a grid of points across the box (inset from its edges and rounded corners), its
 * fills, and `own`, what it paints over its background (texts, pictures, other drawing; a smaller
 * fill's box, edge: true) to set aside when its pixels are measured. Null when it paints nothing. */
function surfaceOf(it, T) {
    const ps = paintersOf(it);
    if (!ps.length) return null;
    // (its box: all it paints but a shadow or other effect around it)
    // (with no fill at all, its own box too: a bar without a background still spans its box)
    const fills = ps.filter(p => p.fill), from = ps.filter(p => !/Shadow|Effect|Blur|Glow/.test(typeOf(p.it)));
    if (!fills.length) from.push({ r: shown(it) });
    if (!from.length) return null;
    const x1 = Math.min(...from.map(p => p.r.x)), y1 = Math.min(...from.map(p => p.r.y));
    const box = { x: x1, y: y1, w: Math.max(...from.map(p => p.r.x + p.r.w)) - x1, h: Math.max(...from.map(p => p.r.y + p.r.h)) - y1 };
    const inX = Math.min(12, Math.max(2, box.w / 8)), inY = Math.min(12, Math.max(2, box.h / 8));
    let alpha = 1;
    for (let i = 0; i < 7; i++) for (let j = 0; j < 7; j++) {
        if ((i === 0 || i === 6) && (j === 0 || j === 6)) continue;
        alpha = Math.min(alpha, alphaAt(fills, box.x + inX + (box.w - 2 * inX) * i / 6, box.y + inY + (box.h - 2 * inY) * j / 6));
    }
    const own = [];
    for (const p of ps) {
        if (p.fill) { if (p.r.w < box.w - 3 || p.r.h < box.h - 3) own.push({ x: p.r.x, y: p.r.y, w: p.r.w, h: p.r.h, edge: true }) }
        // (a rectangle drawing only its border, an outline: its edges are its own, not its inside)
        else if (isRectLike(p.it)) own.push({ x: p.r.x, y: p.r.y, w: p.r.w, h: p.r.h, edge: true });
        else if (isText(p.it)) own.push(clipTo(glyphs(p.it, T), p.r));
        // (a shadow or other effect is drawn behind the background, not over it: not its content)
        else if (!/Shadow|Effect|Blur|Glow/.test(typeOf(p.it))) own.push({ x: p.r.x, y: p.r.y, w: p.r.w, h: p.r.h });
    }
    // (the corner radius of the fills that span it, so a pixel check keeps out of rounded corners)
    const radius = Math.max(0, ...fills.filter(p => p.r.w >= box.w - 3 && p.r.h >= box.h - 3).map(p => p.it.radius || 0));
    return { box, alpha, fills, own, radius, painters: ps };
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

/** The alpha of the black Teams dims the window with behind a dialog, by OST theme: Fluent v9's
 * colorBackgroundOverlay, blackAlpha[40] in Light and blackAlpha[50] in Dark and High contrast
 * (TASK-0806; desktop/tests/dialog_overlay.test.mjs). Read live on Teams 26334 (testpc2,
 * 2026-12-17, test-infra over CDP): fui-DialogSurface__backdrop rgba(0, 0, 0, 0.4) in Light, 0.5 in
 * Dark and 0.5 in High contrast; the dialog itself, the hover bar, menus, tooltips and the emoji
 * picker opaque in all three (rgb 255 / 41 / 0). */
export const SCRIM = Object.freeze({ light: 0.4, dark: 0.5, highContrast: 0.5 });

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
    // (The TASK-0852 agent, live on Teams 26334, 2026-12-17: Teams' message hover bar, an opaque
    // white 246 x 32 popover, also covers the header line above a message, its sender and time,
    // when the pointer moves up onto it.) Only that: the header line's text (at most 17 px tall)
    // in a conversation under a 246 x 32 surface; a bar of another size, or over the message text
    // itself or anything else, is still reported.
    { kind: "text covered", a: /in (Conversation|ChannelPosts)\b/, b: /in FluentSurface\b/, test: hoverBarOverHeader,
      reason: "the message hover bar over the header line above a message, as Teams' bar covers it (TASK-0852)" },
    // (Teams, measured on winpc 2026-11-22 for TASK-0515: a long message cut at 220 px fades its
    // text out with an 80 px gradient from clear to the bubble's colour, under the See more box.)
    // Only that fade: a vertical gradient from clear at its top to opaque at its foot, 80 px
    // tall, over its own message's text in a conversation.
    { kind: "translucent surface over text", a: /in (Conversation|ChannelPosts|ChatBubble)\b/, test: seeMoreFade,
      reason: "a cut long message's See more fade, as Teams fades it (TASK-0515)" },
    // (TASK-1219: 11 tab icons of the reaction picker, all whole in the window's picture.)
    { kind: "picture cut off", cut: "y", test: f => f.state === "top",
      reason: "a two-state icon (the reaction picker's category tabs) clipped to its top state on purpose" },
    // Only a scrim (a fill in the Overlay itself over nearly the whole window) at the alpha Teams
    // dims with in the scan's theme (SCRIM); any other see-through popup, or a scrim of another
    // alpha (or with no theme given), is still reported.
    { kind: /^translucent surface over (text|picture)$/, test: f => !!f.scrim && f.teamsScrim !== undefined && Math.abs(f.alpha - f.teamsScrim) <= 0.01,
      reason: "a modal dialog's dimming scrim at Teams' colorBackgroundOverlay for the theme" },
]);

const r2 = v => Math.round(v * 100) / 100;
const rnd = r => Object.assign({ x: round(r.x), y: round(r.y), w: round(r.w), h: round(r.h) }, r.edge ? { edge: true } : {});

/** The opacity rules (opts.opacity), over what findOverlaps walked:
 *  - "translucent surface over text" / "translucent surface over picture": a fill (a Rectangle's
 *    colour or gradient) painted after text or a picture it doesn't hold, in any layer (a popup's
 *    background over the chat too), less than opaque there: its colour's alpha (a gradient's least
 *    over the part that's over it) times its own opacity and each ancestor's (`alpha`, with `color`
 *    and `opacity`). One finding per fill: the largest thing under it, and how many (`under`). (With
 *    the option, "text covered" and "picture covered" are for fills that hide what's under them.) A
 *    modal popup's dimming scrim over the whole window carries `scrim`.
 *  - "surface without a background over text" / "... over picture": a popup, an item laid over a
 *    list (a later sibling of the list or of one of its ancestors: a header bar, a "new messages"
 *    pill, a fade) or an item in a list over its neighbours (a sticky section header) with no fill
 *    at all where text or a picture under it shows (not one an opaque fill between them hides).
 *  - "surface over a list": such an item laid over a list that has more to show than fits, opaque
 *    or not: what scrolls under it is cut off mid-line (a banner over a Settings page);
 *  - "text drawn past its list": a list that doesn't clip draws its rows past its own edge (as it
 *    overshoots) over what's beside it.
 * With opts.surfaces (an array) each such surface is listed for the pixel check
 * (tools/testinfra/overlap/bleed.py): `box`, `alpha` (its background's least opacity across it),
 * `own` (its own content, set aside) and `under` (the text and pictures under it). */
function opacityRules(order, paint, layer, texts, pictures, T, opts, add, name, windowWidth) {
    const area = r => r.w * r.h;
    const content = texts.map(A => ({ it: A.it, r: clipTo(A.g, A.v), text: true })).filter(c => c.r.w >= 1 && c.r.h >= 1)
        .concat(pictures.map(P => ({ it: P.it, r: P.r, text: false })));
    // what's painted before `it` and under r, not its own
    // (the rectangle test first: most pairs don't meet)
    const under = (it, r) => content.filter(C => cross(C.r, r) && paint.get(C.it) < paint.get(it) && !isAncestor(it, C.it) && !isAncestor(C.it, it));
    const seen = new Set(), list = opts.surfaces;
    // (`allowed`: the reason an allowance gave for what shows through it, so the pixel check
    // doesn't fail on a scrim or a fade Teams draws too)
    const note = (kind, X, s, us, allowed) => {
        if (!list || list.length >= 60 || seen.has(X) || !us.length) return;
        seen.add(X);
        list.push(Object.assign({ kind, a: name(X, s.box), alpha: r2(s.alpha), box: rnd(s.box), radius: round(s.radius), own: s.own.slice(0, 120).map(rnd),
                                  under: us.slice(0, 80).map(C => rnd(clipTo(C.r, s.box))) }, allowed ? { allowed } : {}));
    };
    // Opaque fills, so content they hide isn't counted as showing through a veil painted on top
    // of them (a popup's translucent scroll bar over its own opaque background).
    const opaque = [];
    for (const it of order)
        if (isRectLike(it) && it.width >= 4 && it.height >= 4 && !stopsOf(it) && it.color && it.color.a * chainOpacity(it) >= 0.99) {
            const v = shown(it);
            if (v.w > 2 && v.h > 2) opaque.push({ it, r: v });
        }
    const hidden = (C, F, part) => opaque.some(G => paint.get(G.it) > paint.get(C.it) && paint.get(G.it) < paint.get(F)
        && G.r.x <= part.x + 0.5 && G.r.y <= part.y + 0.5 && G.r.x + G.r.w >= part.x + part.w - 0.5 && G.r.y + G.r.h >= part.y + part.h - 0.5);
    // Translucent fills over content.
    for (const it of order) {
        if (!isRectLike(it) || it.width < 4 || it.height < 4 || peakAlpha(it) <= 0.02) continue;
        // (an opaque fill, gradient stops and all, lets nothing through: most of them)
        const g = stopsOf(it);
        if ((g ? Math.min(...g.stops.map(x => x.a)) : it.color ? it.color.a : 0) * chainOpacity(it) >= 0.99) continue;
        const r = shown(it);
        if (r.w <= 2 || r.h <= 2) continue;
        let worst = null, n = 0;
        const us = under(it, r);
        for (const C of us) {
            const o = cross(C.r, r), part = clipTo(C.r, r), a = alphaOver(it, part);
            if (a >= 0.99 || hidden(C, it, part)) continue;
            n++;
            if (!worst || area(o) > area(worst.o)) worst = { C, o, a };
        }
        if (!worst) continue;
        const scrim = !!it.parent && /^QQuickOverlay/.test(typeOf(it.parent)) && r.w * r.h >= 0.9 * windowWidth * (opts.windowHeight || r.h);
        // (what Teams dims with in this theme, when the scan says which: SCRIM)
        const want = scrim && opts.theme ? SCRIM[opts.theme] : undefined;
        const allowed = add("translucent surface over " + (worst.C.text ? "text" : "picture"), it, r, worst.C.it, worst.C.r,
            Object.assign({ overlap: worst.o, alpha: r2(worst.a), color: r2(peakAlpha(it)), opacity: r2(chainOpacity(it)), under: n },
                g ? { gradient: true, stops: g.stops.map(x => r2(x.a)), horizontal: g.horizontal } : {},
                scrim ? { scrim: true } : {}, want !== undefined ? { teamsScrim: want } : {}));
        const s = surfaceOf(it, T);
        if (s) note("fill", it, s, us, allowed);
    }
    // Surfaces: content under them where they have no fill at all.
    const bare = (kind, X) => {
        const s = surfaceOf(X, T);
        if (!s || s.box.w < 8 || s.box.h < 8) return;
        // (not what an opaque fill painted before the surface hides there: a list's section in a
        // popup has the popup's own background under it, not the window's content, TASK-1219)
        const us = under(X, s.box).filter(C => !hidden(C, X, clipTo(C.r, s.box)));
        note(kind, X, s, us);
        let worst = null, n = 0;
        for (const C of us) {
            const c = clipTo(C.r, s.box);
            // (its own text or picture over it is text over text, or over a picture)
            if (c.w < 1 || c.h < 1 || s.own.some(o => !o.edge && cross(o, c))) continue;
            const pts = [[0.5, 0.5], [0.2, 0.2], [0.8, 0.2], [0.2, 0.8], [0.8, 0.8]];
            if (Math.min(...pts.map(([u, v]) => alphaAt(s.fills, c.x + c.w * u, c.y + c.h * v))) >= 0.02) continue;
            n++;
            if (!worst || area(c) > area(worst.c)) worst = { C, c };
        }
        if (worst) add("surface without a background over " + (worst.C.text ? "text" : "picture"), X, s.box, worst.C.it, worst.C.r,
            { surface: kind, overlap: cross(worst.C.r, s.box), under: n });
    };
    for (const it of order) {
        if (typeOf(it) === "QQuickPopupItem" && it.parent && /^QQuickOverlay/.test(typeOf(it.parent))) bare("popup", it);
        else if (opts.layers && raisedPanel(it)) bare("raised", it);
    }
    for (const L of order) {
        if (!isFlick(L) || !L.contentItem) continue;
        const LR = shown(L);
        if (LR.w < 20 || LR.h < 20) continue;
        let last = paint.get(L);
        while (last + 1 < order.length && isAncestor(L, order[last + 1])) last++;
        // Laid over the list: a later sibling of the list or of one of its ancestors, in its layer;
        // a container about as big as the list (an overlay holding a pill) is looked into instead.
        const over = (X, depth) => {
            if (!paint.has(X) || layer.get(X) !== layer.get(L) || /^QQuickOverlay/.test(typeOf(X))) return;
            const xr = shown(X);
            if (!cross(xr, LR)) return;
            const s = surfaceOf(X, T);
            if (!s) return;
            // (all it paints raised in a layer of its own, a flyout over the messages: a popup in
            // all but name, laid over them by design)
            if (opts.layers && s.painters.every(p => layer.get(p.it) !== layer.get(L))) return;
            if (opts.layers && elevatedFlyout(X)) return;
            if (area(clipTo(s.box, LR)) <= 0.6 * area(LR) || depth >= 4) {
                bare("over-list", X);
                // Opaque or not, what scrolls under it is cut off mid-line (the field agent,
                // 2026-12-17: a bottom error banner over Settings' page): reported while the list
                // has more to show than fits, so its content passes under.
                const o = cross(s.box, LR);
                if (o && (L.contentHeight > L.height + 1 || L.contentWidth > L.width + 1))
                    add("surface over a list", X, clipTo(s.box, LR), L, LR, { list: typeOf(L), overlap: o, under: under(X, s.box).length });
            }
            else for (const c of Array.prototype.slice.call(X.children || [])) over(c, depth + 1);
        };
        for (let p = L, a = L.parent; a; p = a, a = a.parent)
            for (const X of Array.prototype.slice.call(a.children || [])) if (X !== p && paint.get(X) > last) over(X, 0);
        // In the list, over the rows before it (a sticky section header, a header kept on top).
        const kids = Array.prototype.slice.call(L.contentItem.children || []).filter(k => paint.has(k) && k.width > 3 && k.height > 3).map(k => ({ k, r: shown(k) }));
        for (const D of kids) if (kids.some(E => E !== D && paint.get(E.k) < paint.get(D.k) && cross(E.r, D.r))) bare("in-list", D.k);
        // A list that doesn't clip, drawing its rows past its edges over what's beside it.
        if (L.clip) continue;
        const ax = axesOf(L);
        for (const A of texts) {
            if (!isAncestor(L, A.it)) continue;
            const ink = clipTo(A.g, A.v), out = [];
            if (ax.includes("v")) {
                if (ink.y < LR.y - 3) out.push({ x: ink.x, y: ink.y, w: ink.w, h: Math.min(ink.h, LR.y - ink.y) });
                if (ink.y + ink.h > LR.y + LR.h + 3) { const y = Math.max(ink.y, LR.y + LR.h); out.push({ x: ink.x, y, w: ink.w, h: ink.y + ink.h - y }) }
            }
            if (ax.includes("h")) {
                if (ink.x < LR.x - 3) out.push({ x: ink.x, y: ink.y, w: Math.min(ink.w, LR.x - ink.x), h: ink.h });
                if (ink.x + ink.w > LR.x + LR.w + 3) { const x = Math.max(ink.x, LR.x + LR.w); out.push({ x, y: ink.y, w: ink.x + ink.w - x, h: ink.h }) }
            }
            if (!out.length) continue;
            const hit = order.find(B => paint.get(B) < paint.get(A.it) && !isAncestor(L, B) && B !== L && !isAncestor(B, L)
                && (isRectLike(B) ? peakAlpha(B) > 0.02 : isText(B) || isPicture(B)) && out.some(o => cross(o, shown(B))));
            if (hit) add("text drawn past its list", A.it, ink, hit, shown(hit), { list: typeOf(L), past: out.map(rnd) });
        }
    }
}

/** A See more fade (TASK-0515): vertical, clear at its top and opaque at its foot, 80 px tall. */
export function seeMoreFade(f) {
    const z = f.zoom || 1, s = f.stops || [];
    return !!f.gradient && !f.horizontal && s.length >= 2 && s[0] <= 0.01 && s[s.length - 1] >= 0.99 && Math.abs(f.a.h - 80 * z) <= 1 * z;
}

/** Teams' hover bar size (246 x 32, the TASK-0852 agent's read) over a message's header line. */
export function hoverBarOverHeader(f) {
    const z = f.zoom || 1;
    // (the header line's 12 px text is 16 tall; a message's own lines are 20)
    return !!f.b && Math.abs(f.b.w - 246 * z) <= 2 * z && Math.abs(f.b.h - 32 * z) <= 1 * z && f.a.h <= 17 * z;
}

/** Whether an image holds two states one over the other, each as tall as it's wide, with only the
 * top one on show: in a clipping item, at its top left, as wide and exactly twice as tall
 * (EmojiPanel.qml's CategoryIcon: Teams' 20 x 40 sprite in a 20 x 20 clip, TASK-1219). When an
 * item further out cuts that clip as well (a list's scroll aside), the icon on show isn't whole:
 * then it's no such icon. */
function topOfTwoStates(it) {
    const p = it.parent;
    if (!p || !p.clip || isFlick(p) || isFlick(p.parent) || shown(p).cutBy) return false;
    const a = mapRect(it, 0, 0, it.width, it.height), b = mapRect(p, 0, 0, p.width, p.height);
    const same = (x, y) => Math.abs(x - y) < 0.1;
    return same(a.x, b.x) && same(a.y, b.y) && same(a.w, b.w) && same(a.h, 2 * b.h) && same(a.h, 2 * a.w);
}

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
    const before = borderOf;
    if (opts && typeof opts.borderOf === "function") borderOf = opts.borderOf;
    try { return findOverlapsWith(root, windowWidth, T, limit, opts); } finally { borderOf = before; }
}
function findOverlapsWith(root, windowWidth, T, limit, opts) {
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
        if (opts.layers && (raisedPanel(it) || namedFlyout(it))) lay = "raised:" + order.length;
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
    // An opaque fill painted between two items, over all of where they cross, hides the lower one
    // there: what's painted on the fill isn't over it (TASK-1197: a message's text under the
    // participants flyout counted as text over its "People (2)" and its avatars, and a timestamp under
    // the hover bar as text over the bar's icons; a person sees the fill, not the message). What the
    // fill hides is still "text covered" / "picture covered" by it, reported on its own.
    const solid = fills.filter(F => !stopsOf(F.it) && F.it.color.a * chainOpacity(F.it) >= 0.99);
    const veiled = (a, ar, b, br) => {
        const lo = Math.min(paint.get(a), paint.get(b)), hi = Math.max(paint.get(a), paint.get(b)), part = clipTo(ar, br);
        return solid.some(G => paint.get(G.it) > lo && paint.get(G.it) < hi && G.r.x <= part.x + 0.5 && G.r.y <= part.y + 0.5
            && G.r.x + G.r.w >= part.x + part.w - 0.5 && G.r.y + G.r.h >= part.y + part.h - 0.5);
    };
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
        // (the allowance's reason when one covers it, so what the finding names can carry it)
        if (why) { if (opts.allowed) opts.allowed.push(Object.assign(f, { reason: why.reason })); return why.reason }
        if (out.length < limit) out.push(f);
        return "";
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
                if (o && !veiled(A.it, ink, B.it, bInk)) add("text over text", A.it, ink, B.it, bInk, { overlap: o });
            }
            for (const P of pictures) {
                if (isAncestor(P.it, A.it) || isAncestor(A.it, P.it) || apart(P.it, A.it)) continue;
                const o = cross(ink, P.r);
                if (o && !veiled(A.it, ink, P.it, P.r)) add("text over picture", A.it, ink, P.it, P.r, { overlap: o });
            }
            for (const F of fills) {
                if (paint.get(F.it) < paint.get(A.it) || isAncestor(F.it, A.it) || apart(F.it, A.it)) continue;
                const o = cross(ink, F.r);
                // (with opts.opacity a fill that lets it through is a translucent surface, below)
                if (o && !(opts.opacity && alphaOver(F.it, clipTo(ink, F.r)) < 0.99)) add("text covered", A.it, ink, F.it, F.r, { overlap: o });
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
            if (o && !veiled(P.it, P.r, Q.it, Q.r)) add("picture over picture", P.it, P.r, Q.it, Q.r, { overlap: o });
        }
        for (const F of fills) {
            if (paint.get(F.it) < paint.get(P.it) || isAncestor(F.it, P.it) || isAncestor(P.it, F.it) || apart(F.it, P.it)) continue;
            const o = cross(P.r, F.r);
            if (o && !(opts.opacity && alphaOver(F.it, clipTo(P.r, F.r)) < 0.99)) add("picture covered", P.it, P.r, F.it, F.r, { overlap: o });
        }
        if (opts.cuts && P.r.cutBy) add("picture cut off", P.it, P.box, null, null, Object.assign({ by: P.r.cutBy, cut: P.r.cut, shown: [round(P.r.w), round(P.r.h)] }, topOfTwoStates(P.it) ? { state: "top" } : {}));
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
    if (opts.opacity) opacityRules(order, paint, layer, texts, pictures, T, opts, add, name, windowWidth);
    return out;
}
