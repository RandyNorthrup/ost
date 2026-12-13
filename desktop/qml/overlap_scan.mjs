// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// Overlap and clipping analysis for the test harness's overlap scan (OverlapScan.qml takes a
// snapshot of a window's live item tree; this finds what a person would see as broken layout).
// Node's tests: desktop/tests/overlap_scan.test.mjs.
//
// A snapshot is { window: {w, h}, nodes: [node] } in paint order (parents before children,
// siblings by z). A node:
//   i      its index; p: its parent's index (-1 for the root)
//   type   the QML type name (ChatRow, Text, Rectangle, ...); name: objectName; path: types from the root
//   kind   "text" | "image" | "input" | "rect" | "graphic" | "mouse" | "item"
//   x y w h      the item's rectangle in window coordinates
//   px py pw ph  what it paints (text: the laid-out text; image: the painted picture), window coords
//   op     effective opacity; vis: effectively visible
//   clip   the effective clip from clipping ancestors (see clipWith) or null: {x, y, w, h, free, by},
//          free: the edges ("l", "r", "t", "b") a scroll viewport imposes along the way it scrolls
//          (cutting there is by design), by: {l, r, t, b} the index of the ancestor imposing each edge
//   clipBy the nearest clipping ancestor's index (-1 none); scroll: the ways the enclosing scroll
//          viewports scroll ("v", "h", "vh"; "" outside any; also the fallback when clip has no free)
//   ownClip: the item clips itself
//   layer  "main", or "popup:<n>" for each popup/overlay (pairs across layers are intended)
//   layout the parent arranges its children (Row, Column, Grid, Flow, *Layout)
//   fill   (rect) paints a fill or border
//   text   (text) the first characters; elide: elides; wrap: wraps; truncated; lines: line count;
//          fpx: the font's pixel size (the line box minus its leading is where glyphs are drawn)
//
// Findings: { kind, severity: "error" | "warn" | "info", a, b?, rect, detail }.

/** Default tolerances (window pixels). */
export const DEFAULTS = Object.freeze({
    tol: 1, // intersections thinner than this (either side) are anti-aliasing, not overlap
    minOpacity: 0.05,
    lineThickness: 3, // rects this thin are lines (dividers, underlines, carets)
    reportElided: false,
    reportOffscreen: true,
});

const CONTENT = new Set(["text", "image", "input", "graphic"]);

export function intersect(a, b) {
    if (!a || !b) return null;
    const x = Math.max(a.x, b.x), y = Math.max(a.y, b.y);
    const r = Math.min(a.x + a.w, b.x + b.w), btm = Math.min(a.y + a.h, b.y + b.h);
    return r > x && btm > y ? { x, y, w: r - x, h: btm - y } : null;
}

/** The edges a scroll viewport cuts by design: a vertical one ("v") its top and foot ("tb"), a
 * horizontal one ("h") its sides ("lr"). */
export function axisEdges(axes) {
    return (axes && axes.includes("v") ? "tb" : "") + (axes && axes.includes("h") ? "lr" : "");
}

/** The clip inside a clipping item at rect (window coordinates), given the clip outside it (or
 * null). Each edge keeps the tighter bound and where it came from: free edges are those a scroll
 * viewport imposes along its scroll axes (free: the item's own, from axisEdges), by the index of
 * the item imposing each edge. A tie keeps the outer edge. null when nothing is left visible. */
export function clipWith(outer, rect, free, by) {
    const own = { l: rect.x, t: rect.y, r: rect.x + rect.w, b: rect.y + rect.h };
    const out = outer ? { l: outer.x, t: outer.y, r: outer.x + outer.w, b: outer.y + outer.h } : null;
    const res = { free: "", by: {} };
    for (const e of ["l", "r", "t", "b"]) {
        const low = e === "l" || e === "t"; // for the left and top edges the larger bound is tighter
        if (!out || (low ? own[e] > out[e] : own[e] < out[e])) {
            res[e] = own[e]; res.by[e] = by;
            if ((free || "").includes(e)) res.free += e;
        } else {
            res[e] = out[e]; res.by[e] = outer.by && outer.by[e] !== undefined ? outer.by[e] : -1;
            if (typeof outer.free === "string" && outer.free.includes(e)) res.free += e;
        }
    }
    if (res.r <= res.l || res.b <= res.t) return null;
    return { x: res.l, y: res.t, w: res.r - res.l, h: res.b - res.t, free: res.free, by: res.by };
}

export function contains(outer, inner, tol = 0) {
    return inner.x >= outer.x - tol && inner.y >= outer.y - tol
        && inner.x + inner.w <= outer.x + outer.w + tol && inner.y + inner.h <= outer.y + outer.h + tol;
}

const round = r => r && { x: Math.round(r.x * 10) / 10, y: Math.round(r.y * 10) / 10, w: Math.round(r.w * 10) / 10, h: Math.round(r.h * 10) / 10 };

/** What the node paints, in window coordinates. For text, the band its glyphs occupy: each line
 * box less its leading (half above, half below), so tightly stacked labels don't "overlap". */
export function painted(n) {
    if (n.pw === undefined || n.pw === null) return { x: n.x, y: n.y, w: n.w, h: n.h };
    if (n.kind === "text" && n.fpx > 0 && n.lines > 0) {
        const lineBox = n.ph / n.lines, inset = Math.max(0, (lineBox - n.fpx * 1.2) / 2);
        return { x: n.px, y: n.py + inset, w: n.pw, h: Math.max(0, n.ph - 2 * inset) };
    }
    return { x: n.px, y: n.py, w: n.pw, h: n.ph };
}

/** The part of what the node paints that can be seen (after clipping and the window's edge). */
export function seen(n, win) {
    let r = painted(n);
    if (n.ownClip) r = intersect(r, { x: n.x, y: n.y, w: n.w, h: n.h });
    if (r && n.clip) r = intersect(r, n.clip);
    if (r && win) r = intersect(r, { x: 0, y: 0, w: win.w, h: win.h });
    return r;
}

/** A short, stable description for reports and the allowlist. */
export function describe(n) {
    const bits = [n.path || n.type];
    if (n.name) bits.push("#" + n.name);
    if (n.kind === "text" && n.text) bits.push(JSON.stringify(n.text.slice(0, 40)));
    return bits.join(" ");
}

function isAncestor(nodes, a, d) {
    for (let p = nodes[d].p; p >= 0; p = nodes[p].p) if (p === a) return true;
    return false;
}

function shows(n, o) {
    return n.vis && n.op >= o.minOpacity && n.w > 0 && n.h > 0;
}

/** Allowlist entries: { kind, a, b?, cut?, reason } where a/b are regular expressions (strings)
 * matched against describe(node); b is optional for single-item findings; cut ("x" or "y")
 * limits a clipped entry to cuts on that axis only. Order-insensitive for pairs. */
export function allowed(finding, allow, nodes) {
    const da = describe(nodes[finding.a]), db = finding.b === undefined ? "" : describe(nodes[finding.b]);
    for (const e of allow || []) {
        if (e.kind && e.kind !== finding.kind && e.kind !== "*") continue;
        if (e.cut && e.cut !== finding.cut) continue;
        const ra = new RegExp(e.a), rb = e.b ? new RegExp(e.b) : null;
        if (finding.b === undefined) { if (ra.test(da)) return e.reason || "allowlisted"; continue; }
        if (!rb) { if (ra.test(da) || ra.test(db)) return e.reason || "allowlisted"; continue; }
        if ((ra.test(da) && rb.test(db)) || (ra.test(db) && rb.test(da))) return e.reason || "allowlisted";
    }
    return "";
}

/** Candidate pairs whose rectangles may intersect, through a coarse grid. */
function pairs(items, rectOf, cell = 64) {
    const grid = new Map(), out = [], seenPair = new Set();
    items.forEach((n, k) => {
        const r = rectOf(n);
        if (!r) return;
        const x0 = Math.floor(r.x / cell), x1 = Math.floor((r.x + r.w) / cell);
        const y0 = Math.floor(r.y / cell), y1 = Math.floor((r.y + r.h) / cell);
        for (let gx = x0; gx <= x1; gx++) for (let gy = y0; gy <= y1; gy++) {
            const key = gx + "," + gy;
            const list = grid.get(key);
            if (list) {
                for (const j of list) {
                    const id = j < k ? j + ":" + k : k + ":" + j;
                    if (!seenPair.has(id)) { seenPair.add(id); out.push([j, k]); }
                }
                list.push(k);
            } else grid.set(key, [k]);
        }
    });
    return out;
}

/** A count badge: a small filled pill (Teams' unread/count badge, at most 48x22) or the text in one. */
function badgeOf(nodes, n) {
    const small = r => r.kind === "rect" && r.fill && r.w <= 48 && r.h <= 22;
    if (small(n)) return n;
    if (n.kind === "text" && n.p >= 0 && small(nodes[n.p])) return nodes[n.p];
    return null;
}

/** Built-in rule: a count badge over the corner of an icon (not its middle) is Teams' design. */
export function badgeOnIcon(nodes, a, b) {
    for (const [x, y] of [[a, b], [b, a]]) {
        const badge = badgeOf(nodes, x);
        if (!badge || (y.kind !== "image" && y.kind !== "graphic" && y.kind !== "text")) continue;
        const icon = painted(y);
        if (icon.w > 64 || icon.h > 64) continue;
        const cx = badge.x + badge.w / 2, cy = badge.y + badge.h / 2;
        const inMiddle = cx > icon.x + icon.w / 4 && cx < icon.x + icon.w * 3 / 4 && cy > icon.y + icon.h / 4 && cy < icon.y + icon.h * 3 / 4;
        if (!inMiddle) return "count badge over its icon's corner (Teams' badge)";
    }
    return "";
}

/** Analyse a snapshot. Returns { findings, allowed, counts }. */
export function analyze(snapshot, options = {}) {
    const o = Object.assign({}, DEFAULTS, options);
    const nodes = snapshot.nodes, win = snapshot.window;
    const findings = [], allowedFindings = [];
    const add = f => {
        const why = (f.b !== undefined && (f.kind === "overlap" || f.kind === "cover") && badgeOnIcon(nodes, nodes[f.a], nodes[f.b]))
            || allowed(f, o.allow, nodes);
        f.aDesc = describe(nodes[f.a]);
        if (f.b !== undefined) f.bDesc = describe(nodes[f.b]);
        f.rect = round(f.rect);
        if (why) allowedFindings.push(Object.assign({}, f, { reason: why })); else findings.push(f);
    };
    const live = nodes.filter(n => shows(n, o));

    // 1. text drawn outside its own box (no elide), or cut by its own clip
    for (const n of live) {
        if (n.kind !== "text") continue;
        const p = painted(n), box = { x: n.x, y: n.y, w: n.w, h: n.h };
        const overW = p.x + p.w - (box.x + box.w), overL = box.x - p.x;
        const overH = p.y + p.h - (box.y + box.h), overT = box.y - p.y;
        const over = Math.max(overW, overL, overH, overT);
        if (over > o.tol && !n.elide) {
            add({ kind: n.ownClip ? "text-clipped" : "text-overflow", severity: "error", a: n.i, rect: p,
                  detail: `text paints ${over.toFixed(1)} px outside its ${n.w.toFixed(0)}x${n.h.toFixed(0)} box` });
        }
        if (o.reportElided && n.truncated) add({ kind: "text-elided", severity: "info", a: n.i, rect: box, detail: "elided" });
    }

    // 2. content cut off by a clipping ancestor (a scroll viewport only along the ways it
    //    scrolls: a vertical list may cut a row at its top or foot, never at its sides);
    //    content partly outside the window
    for (const n of live) {
        if (!CONTENT.has(n.kind)) continue;
        const p = painted(n);
        const scroll = typeof n.scroll === "string" ? n.scroll : (n.scroll ? "vh" : "");
        if (n.clip) {
            const c = n.clip, v = intersect(p, c);
            // the edges cutting it, less those a scroll viewport imposes along its scroll axes (also
            // when a non-scrolling clip sits inside the viewport: each edge keeps its own source)
            const free = typeof c.free === "string" ? c.free : axisEdges(scroll);
            const over = { l: c.x - p.x, r: p.x + p.w - (c.x + c.w), t: c.y - p.y, b: p.y + p.h - (c.y + c.h) };
            const cuts = v ? ["l", "r", "t", "b"].filter(e => over[e] > o.tol && !free.includes(e)) : [];
            const cutX = cuts.includes("l") || cuts.includes("r"), cutY = cuts.includes("t") || cuts.includes("b");
            if (cutX || cutY) {
                const by = c.by && c.by[cuts[0]] !== undefined ? c.by[cuts[0]] : n.clipBy;
                add({ kind: "clipped", severity: "error", a: n.i, b: by >= 0 ? by : undefined, rect: p,
                      cut: (cutX ? "x" : "") + (cutY ? "y" : ""),
                      detail: `${(p.w * p.h - v.w * v.h).toFixed(0)} px² cut off ${cutX && cutY ? "on both axes" : cutX ? "at a side" : "at the top or foot"} by ${by >= 0 ? describe(nodes[by]) : "a clipping ancestor"}` });
            }
        }
        if (o.reportOffscreen && win && !scroll) {
            const v = intersect(p, { x: 0, y: 0, w: win.w, h: win.h });
            if (v && (v.w < p.w - o.tol || v.h < p.h - o.tol)) {
                add({ kind: "offscreen", severity: "warn", a: n.i, rect: p, detail: "partly outside the window" });
            }
        }
    }

    // 3. content over content (what a person sees as text running into text or an icon)
    const content = live.filter(n => CONTENT.has(n.kind)).map(n => ({ n, r: seen(n, win) })).filter(c => c.r);
    for (const [ja, jb] of pairs(content, c => c.r)) {
        const A = content[ja], B = content[jb];
        if (A.n.layer !== B.n.layer) continue;
        if (isAncestor(nodes, A.n.i, B.n.i) || isAncestor(nodes, B.n.i, A.n.i)) continue;
        const x = intersect(A.r, B.r);
        if (!x || x.w <= o.tol || x.h <= o.tol) continue;
        const [first, second] = A.n.i < B.n.i ? [A.n, B.n] : [B.n, A.n];
        add({ kind: "overlap", severity: "error", a: first.i, b: second.i, rect: x,
              detail: `${first.kind} and ${second.kind} overlap ${x.w.toFixed(1)}x${x.h.toFixed(1)} (the second is drawn on top)` });
    }

    // 4. a painted rectangle cutting across content (not its background: a background contains it)
    const rects = live.filter(n => n.kind === "rect" && n.fill).map(n => ({ n, r: seen(n, win) })).filter(c => c.r);
    const both = content.concat(rects);
    for (const [ja, jb] of pairs(both, c => c.r)) {
        const A = both[ja], B = both[jb];
        const [c, r] = A.n.kind === "rect" && B.n.kind !== "rect" ? [B, A] : B.n.kind === "rect" && A.n.kind !== "rect" ? [A, B] : [null, null];
        if (!c || c.n.layer !== r.n.layer) continue;
        if (isAncestor(nodes, c.n.i, r.n.i) || isAncestor(nodes, r.n.i, c.n.i)) continue;
        if (Math.min(r.r.w, r.r.h) <= o.lineThickness && r.n.i < c.n.i) continue; // a line drawn under content
        const x = intersect(c.r, r.r);
        if (!x || x.w <= o.tol || x.h <= o.tol) continue;
        if (contains(r.r, c.r, o.tol)) continue; // a background (or a panel fully over it)
        if (r.n.i < c.n.i && contains(c.r, r.r, o.tol)) continue; // a small mark drawn under content
        const above = r.n.i > c.n.i;
        add({ kind: "cover", severity: above ? "error" : "warn", a: c.n.i, b: r.n.i, rect: x,
              detail: above ? "a painted rectangle covers part of this" : "this runs over the edge of a painted rectangle" });
    }

    // 5. children of a layout or positioner that overlap
    const byParent = new Map();
    for (const n of live) if (n.layout && n.p >= 0) (byParent.get(n.p) || byParent.set(n.p, []).get(n.p)).push(n);
    for (const kids of byParent.values()) {
        for (let a = 0; a < kids.length; a++) for (let b = a + 1; b < kids.length; b++) {
            const x = intersect(kids[a], kids[b]);
            if (x && x.w > o.tol && x.h > o.tol) {
                add({ kind: "layout-overlap", severity: "error", a: kids[a].i, b: kids[b].i, rect: x,
                      detail: `siblings in ${describe(nodes[kids[a].p])} overlap ${x.w.toFixed(1)}x${x.h.toFixed(1)}` });
            }
        }
    }

    const counts = {};
    for (const f of findings) counts[f.kind] = (counts[f.kind] || 0) + 1;
    return { findings, allowed: allowedFindings, counts, nodes: nodes.length, live: live.length };
}

/** Teams-parity allowlist: intended overlaps, each with its reason. */
export const ALLOW = [
    { kind: "overlap", a: "Presence|presence", b: "Avatar|avatar|Image", reason: "presence badge over the avatar's corner (Teams draws it there)" },
    { kind: "cover", a: "Avatar|avatar|Image", b: "Presence|presence", reason: "presence badge ring over the avatar's corner" },
    { kind: "overlap", a: "UnreadBadge|unreadBadge|CountBadge|countBadge", reason: "count badge over its icon's corner (Teams' badge)" },
    { kind: "cover", a: ".*", b: "UnreadBadge|unreadBadge|CountBadge|countBadge|#badge", reason: "count badge over its icon's corner" },
    { kind: "cover", a: ".*", b: "FocusRing|focusRing|#focusRing", reason: "keyboard focus ring drawn around the focused control" },
    { kind: "overlap", a: "BusyIndicator|Spinner", reason: "a spinner over content while it loads" },
    { kind: "cover", a: ".*", b: "Tooltip|ToolTip", reason: "tooltips float over content" },
    { kind: "clipped", cut: "x", a: "Rectangle/Item/Row/Text", b: "CalendarView/.*Rectangle/Item$",
      reason: "a short calendar tile's one line (subject, location, organizer) is cut at the tile's right edge, not elided, as Teams 26334 and Outlook draw it" },
];
