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

// The index of the "]" that closes the "[" at `open`, or -1 (brackets
// nest; a blank line ends the search, as it ends a paragraph).
function closingBracket(s, open) {
    let depth = 0;
    for (let j = open; j < s.length; j++) {
        const c = s[j];
        if (c === "[") depth++;
        else if (c === "]" && --depth === 0) return j;
        else if (c === "\n" && s[j + 1] === "\n") return -1;
    }
    return -1;
}

// The index of the ")" that ends the destination opened at `paren`, or -1:
// no white space in it, parentheses balanced.
function closingParen(s, paren) {
    let depth = 0;
    for (let j = paren; j < s.length; j++) {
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
/// caller's other rules.
export function replaceLinks(s, fn) {
    let out = "";
    let i = 0;
    for (;;) {
        const open = s.indexOf("[", i);
        if (open < 0) break;
        const close = closingBracket(s, open);
        const end = close > 0 && s[close + 1] === "(" ? closingParen(s, close + 1) : -1;
        const text = end > 0 ? s.slice(open + 1, close) : "";
        const url = end > 0 ? s.slice(close + 2, end) : "";
        if (!text || !url || hasLink(text)) {
            out += s.slice(i, open + 1);
            i = open + 1;
            continue;
        }
        out += s.slice(i, open) + fn(text, restoreEscapes(url), s.slice(open, end + 1));
        i = end + 1;
    }
    return out + s.slice(i);
}

function hasLink(s) {
    let found = false;
    replaceLinks(s, () => { found = true; return ""; });
    return found;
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
/// column runs past the card.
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
