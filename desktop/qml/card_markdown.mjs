// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// What Teams' cards (Adaptive Card TextBlocks, Office 365 connector cards)
// read in their Markdown that a simple pattern doesn't, shared by
// AdaptiveCard.qml and ConnectorCard.qml (TASK-0813, issue #611): link
// text holding brackets, as a GitHub app's "[sample[bot]](url)", and
// backslash escapes ("\_", "\[") of ASCII punctuation, as CommonMark; and
// how an Adaptive Card's ColumnSet shares its width when its columns don't
// fit. Teams desktop 26334: card Markdown through react-markdown (477354
// `processMarkdown` -> `rC`), columns as flex items (739952 `adjustSize`);
// docs/spec/message-types.md. desktop/tests/card_markdown.test.mjs.

// An escaped character waits as a private-use stand-in (U+F000 + its
// code), so no other Markdown rule reads it.
const STAND_IN = 0xF000;
const STAND_INS = /[-]/g;
const ESCAPED = /\\([!-/:-@[-`{-~])/g;

/// Each backslash-escaped ASCII punctuation character as a stand-in that
/// the other Markdown rules don't see (stand-ins already in the text are
/// dropped first, so text can't fake one).
export function protectEscapes(s) {
    return String(s === undefined || s === null ? "" : s)
        .replace(STAND_INS, "")
        .replace(ESCAPED, (m, c) => String.fromCharCode(STAND_IN + c.charCodeAt(0)));
}

/// The escaped characters back, each through `wrap` (theme.esc, once the
/// text is HTML).
export function restoreEscapes(s, wrap) {
    return String(s).replace(STAND_INS, ch => {
        const c = String.fromCharCode(ch.charCodeAt(0) - STAND_IN);
        return wrap ? wrap(c) : c;
    });
}

// The longest link destination read (a URL longer than this stays text):
// keeps the scan linear in the text.
const MAX_URL = 4096;

// The index of the ")" that ends the destination opened at `paren`, or -1:
// no white space in it, parentheses balanced.
function closingParen(s, paren) {
    let depth = 0;
    const stop = Math.min(s.length, paren + MAX_URL);
    for (let j = paren; j < stop; j++) {
        const c = s[j];
        if (/\s/.test(c)) return -1;
        if (c === "(") depth++;
        else if (c === ")" && --depth === 0) return j;
    }
    return -1;
}

/// Each Markdown link "[text](url)" written as fn(text, url, raw): the
/// text may hold balanced brackets, the url balanced parentheses and no
/// white space. Brackets that hold a link of their own aren't one (the
/// inner link is). Run on protectEscapes' output: escaped brackets don't
/// count. `url` comes with its escapes restored; `text` keeps them for the
/// caller's other rules. One pass pairs the brackets (a blank line ends
/// the open ones), so any text is read in linear time.
export function replaceLinks(s, fn) {
    const pairs = [];
    const open = [];
    for (let j = 0; j < s.length; j++) {
        const c = s[j];
        if (c === "[") open.push(j);
        else if (c === "]" && open.length) pairs.push({ open: open.pop(), close: j });
        else if (c === "\n" && s[j + 1] === "\n") open.length = 0;
    }
    // The candidates: brackets with text, followed by a destination.
    const links = [];
    for (const p of pairs) {
        if (p.close === p.open + 1 || s[p.close + 1] !== "(") continue;
        const end = closingParen(s, p.close + 1);
        if (end > p.close + 2) links.push({ open: p.open, close: p.close, end: end, inner: false });
    }
    links.sort((x, y) => x.open - y.open);
    // A candidate inside another's text makes that one plain brackets
    // (and every one around it): a stack of the candidates still open.
    const around = [];
    const settle = () => { const done = around.pop(); if (done.inner && around.length && around[around.length - 1].close > done.open) around[around.length - 1].inner = true; };
    for (const l of links) {
        while (around.length && around[around.length - 1].close < l.open) settle();
        if (around.length) around[around.length - 1].inner = true;
        around.push(l);
    }
    while (around.length) settle();
    let out = "";
    let i = 0;
    for (const l of links) {
        if (l.inner || l.open < i) continue;
        out += s.slice(i, l.open) + fn(s.slice(l.open + 1, l.close), restoreEscapes(s.slice(l.close + 2, l.end)), s.slice(l.open, l.end + 1));
        i = l.end + 1;
    }
    return out + s.slice(i);
}

/// The text one line of card Markdown shows (for its natural width): links
/// as their text, without the ** / __ / * / _ marks, escapes as the
/// character.
export function plainText(s) {
    const t = replaceLinks(protectEscapes(s), text => text)
        .replace(/\*\*([^*]+)\*\*/g, "$1")
        .replace(/__([^_]+)__/g, "$1")
        .replace(/(^|[^\w*])\*([^*\n]+)\*(?!\*)/g, "$1$2")
        .replace(/(^|[^\w])_([^_\n]+)_(?!\w)/g, "$1$2");
    return restoreEscapes(t);
}

/// An Adaptive Card ColumnSet's column widths. `specs` are the columns'
/// "width"s ("auto", "stretch", "<n>px", a weight, or undefined for
/// stretch), `natural` the auto columns' content widths (by index),
/// `inner` the set's width and `gaps` the spacing between columns.
///
/// When they fit, a px column is its width, an auto one its content, and
/// stretch and weighted ones share what is left by weight. When they don't
/// (the auto columns' content and 50 for each stretch or weighted column,
/// Adaptive Cards' flex basis, more than there is), the renderer's flex
/// layout shrinks the auto and stretch columns by their size ("0 1 auto",
/// "1 1 50px"; min-width 0), and px columns keep theirs ("0 0 auto"): no
/// column runs past the card. A fixed-size image keeps its size in a column
/// shrunk under it and hangs into the gap after it, as Teams' (26304,
/// measured: a 36 px avatar in a 23.27 px column); AdaptiveCard.qml clips it
/// there, at the next column's edge (columnClip).
export function columnWidths(specs, natural, inner, gaps) {
    const kinds = specs.map((spec, i) => {
        const w = spec === undefined || spec === null ? "stretch" : String(spec).toLowerCase();
        if (/px$/.test(w)) return { px: parseFloat(w) || 0 };
        if (w === "auto") return { auto: Math.max(0, Number(natural[i]) || 0) };
        return { wt: w === "stretch" ? 1 : (parseFloat(w) || 1) };
    });
    let px = 0, auto = 0, weights = 0, flexible = 0;
    for (const k of kinds) {
        if (k.px !== undefined) px += k.px;
        else if (k.auto !== undefined) auto += k.auto;
        else { weights += k.wt; flexible++; }
    }
    const room = inner - gaps - px;
    if (auto + 50 * flexible <= room) {
        const rest = Math.max(0, room - auto);
        return kinds.map(k => k.px !== undefined ? k.px : k.auto !== undefined ? k.auto : rest * k.wt / Math.max(weights, 1));
    }
    const basis = auto + 50 * flexible;
    const keep = basis > 0 ? Math.max(0, room) / basis : 0;
    return kinds.map(k => k.px !== undefined ? k.px : (k.auto !== undefined ? k.auto : 50) * keep);
}

/// How far a column's content may draw: its width and the gap after it (the
/// last column, to the set's edge), so a fixed-size image hangs into the gap
/// as in Teams but never over the next column's content, however far the
/// column shrinks.
export function columnClip(widths, gapsAfter, index) {
    return Math.max(0, (Number(widths[index]) || 0) + (Number(gapsAfter[index]) || 0));
}

// One piece of a line of card HTML: a tag, an entity or a character.
const PIECE = /<[^>]*>|&[#a-zA-Z0-9]{1,10};|[\uD800-\uDBFF][\uDC00-\uDFFF]|[\s\S]/g;
const VOID = /^<(br|img|hr)\b/i;

// The pieces in order (QML's JavaScript has no String.prototype.matchAll).
function pieces(html) {
    const out = [];
    const re = new RegExp(PIECE.source, "g");
    const s = String(html);
    let m;
    while ((m = re.exec(s)) !== null) out.push(m[0]);
    return out;
}

/// The characters a line of card HTML shows (an entity is one).
export function visibleLength(html) {
    let n = 0;
    for (const p of pieces(html)) if (p[0] !== "<" || p.length === 1) n++;
    return n;
}

/// One line of card HTML cut to its first `count` characters, then an
/// ellipsis inside the elements still open there (so it takes a link's
/// colour, as Teams' text-overflow: ellipsis does), which are then closed.
/// For a TextBlock without wrap: Qt elides no rich text (TASK-0813).
export function truncateHtml(html, count) {
    let out = "", seen = 0;
    const open = [];
    for (const p of pieces(html)) {
        if (p[0] === "<" && p.length > 1) {
            if (seen >= count) break;
            out += p;
            const t = /^<(\/)?([a-zA-Z][a-zA-Z0-9]*)/.exec(p);
            if (t && !VOID.test(p) && !p.endsWith("/>")) {
                if (t[1]) { const at = open.lastIndexOf(t[2].toLowerCase()); if (at >= 0) open.splice(at, 1); }
                else open.push(t[2].toLowerCase());
            }
            continue;
        }
        if (seen >= count) break;
        out += p;
        seen++;
    }
    return out + "\u2026" + open.reverse().map(t => "</" + t + ">").join("");
}
