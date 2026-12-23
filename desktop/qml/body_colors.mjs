// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// An event body's own text colours on a dark page (TASK-0829). A body's HTML
// may set its text colour inline: Teams' meeting template (the Join block an
// invitation carries) writes #242424 and the like, which can't be read on
// the Dark body card (#292929) or High contrast's black. In those themes a
// read-only body's text colour that doesn't stand out enough from the card
// (under 4.5:1, WCAG's AA for text) is dropped, so that text takes the
// page's own text colour; a colour that reads keeps its own. Light themes
// keep every colour. Tested by desktop/tests/body_colors.test.mjs.

const NAMED = {
    black: "#000000", white: "#ffffff", gray: "#808080", grey: "#808080", silver: "#c0c0c0",
    maroon: "#800000", red: "#ff0000", purple: "#800080", green: "#008000", navy: "#000080",
    blue: "#0000ff", teal: "#008080", olive: "#808000", darkgray: "#a9a9a9", darkgrey: "#a9a9a9",
    dimgray: "#696969", dimgrey: "#696969", darkblue: "#00008b", darkred: "#8b0000", darkgreen: "#006400",
};

/// A CSS colour's red, green and blue (0-255), or null when it isn't one
/// this reads (#rgb, #rrggbb, rgb()/rgba(), a few names).
export function parseColor(value) {
    const v = String(value || "").replace(/!important/i, "").trim().toLowerCase();
    const hex = NAMED[v] || v;
    let m = /^#([0-9a-f]{3})$/.exec(hex);
    if (m) return [...m[1]].map(c => parseInt(c + c, 16));
    m = /^#([0-9a-f]{6})$/.exec(hex);
    if (m) return [0, 2, 4].map(i => parseInt(m[1].slice(i, i + 2), 16));
    m = /^rgba?\(\s*(\d{1,3})\s*,\s*(\d{1,3})\s*,\s*(\d{1,3})\s*(?:,\s*[\d.]+\s*)?\)$/.exec(v);
    if (m) return [m[1], m[2], m[3]].map(n => Math.min(255, Number(n)));
    return null;
}

function luminance(rgb) {
    const [r, g, b] = rgb.map(c => {
        const s = c / 255;
        return s <= 0.03928 ? s / 12.92 : Math.pow((s + 0.055) / 1.055, 2.4);
    });
    return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

/// WCAG's contrast ratio of two colours (1 to 21).
export function contrast(a, b) {
    const la = luminance(a), lb = luminance(b);
    return (Math.max(la, lb) + 0.05) / (Math.min(la, lb) + 0.05);
}

const MIN_CONTRAST = 4.5;

function readable(value, card) {
    const rgb = parseColor(value);
    return !rgb || contrast(rgb, card) >= MIN_CONTRAST;
}

function keepStyle(style, card) {
    return style
        .split(";")
        .filter(d => {
            const m = /^\s*color\s*:\s*(.*)$/i.exec(d);
            return !m || readable(m[1], card);
        })
        .join(";");
}

/// The body `html` with the text colours that can't be read on `cardColor`
/// (a "#rrggbb" card) dropped: `color` in style attributes, and font tags'
/// color attribute. Backgrounds and other properties stay as written.
export function readableOn(html, cardColor) {
    const card = parseColor(cardColor);
    if (!card) return String(html || "");
    return String(html || "")
        .replace(/(\sstyle\s*=\s*)(?:"([^"]*)"|'([^']*)')/gi, (all, head, dq, sq) =>
            dq !== undefined ? head + "\"" + keepStyle(dq, card) + "\"" : head + "'" + keepStyle(sq, card) + "'")
        .replace(/(<font\b[^>]*?)\s+color\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s>]+))/gi, (all, head, dq, sq, bare) =>
            readable(dq !== undefined ? dq : sq !== undefined ? sq : bare, card) ? all : head);
}
