// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// A read-only event body's own colours in Dark and High contrast, as Teams
// adapts a received body (TASK-0829; Teams' calendar body container,
// adjustAccToTheme). A body's HTML may set colours inline: Teams' meeting
// template writes #242424 text, and a body can set its own white paper
// (`background-color:#ffffff;color:#000000`). Teams goes through every
// element, parents first:
// - Dark: the element's text colour (its own, or the one it inherits) that
//   reads under 4.5:1 on #333333 has its lightness moved to the light end,
//   its hue kept; then its own background that reads under 4.5:1 with that
//   text has its lightness moved away from the text's. Text and background
//   are adapted together, so a white paper with black text becomes a dark
//   paper with light text, and its children's text stands on it.
// - High contrast: every element black, its text and border white; a link
//   and what is in it yellow.
// Light keeps every colour. Tested by desktop/tests/body_colors.test.mjs.

const NAMED = {
    black: "#000000", white: "#ffffff", gray: "#808080", grey: "#808080", silver: "#c0c0c0",
    maroon: "#800000", red: "#ff0000", purple: "#800080", green: "#008000", navy: "#000080",
    blue: "#0000ff", teal: "#008080", olive: "#808000", darkgray: "#a9a9a9", darkgrey: "#a9a9a9",
    dimgray: "#696969", dimgrey: "#696969", darkblue: "#00008b", darkred: "#8b0000", darkgreen: "#006400",
    yellow: "#ffff00", orange: "#ffa500", lightgray: "#d3d3d3", lightgrey: "#d3d3d3", whitesmoke: "#f5f5f5",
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

// CIE Lab (D65), as the colour library Teams uses converts.
const XN = 0.95047, YN = 1, ZN = 1.08883, T0 = 4 / 29, T1 = 6 / 29, T2 = 3 * T1 * T1, T3 = T1 * T1 * T1;
const toLinear = c => { c /= 255; return c <= 0.04045 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4); };
const fromLinear = c => 255 * (c <= 0.00304 ? 12.92 * c : 1.055 * Math.pow(c, 1 / 2.4) - 0.055);
const f = t => t > T3 ? Math.cbrt(t) : t / T2 + T0;
const fInv = t => t > T1 ? t * t * t : T2 * (t - T0);

export function toLab(rgb) {
    const [r, g, b] = rgb.map(toLinear);
    const x = f((0.4124564 * r + 0.3575761 * g + 0.1804375 * b) / XN);
    const y = f((0.2126729 * r + 0.7151522 * g + 0.0721750 * b) / YN);
    const z = f((0.0193339 * r + 0.1191920 * g + 0.9503041 * b) / ZN);
    return [Math.max(0, 116 * y - 16), 500 * (x - y), 200 * (y - z)];
}

export function fromLab(lab) {
    const fy = (lab[0] + 16) / 116, fx = fy + lab[1] / 500, fz = fy - lab[2] / 200;
    const x = XN * fInv(fx), y = YN * fInv(fy), z = ZN * fInv(fz);
    return [3.2404542 * x - 1.5371385 * y - 0.4985314 * z,
            -0.9692660 * x + 1.8760108 * y + 0.0415560 * z,
            0.0556434 * x - 0.2040259 * y + 1.0572252 * z].map(c => Math.round(Math.min(255, Math.max(0, fromLinear(c)))));
}

const MIN_CONTRAST = 4.5;
const DARK_BASE = [0x33, 0x33, 0x33];

/// Teams' lightness move: `rgb`'s lightness mapped above the dark base's,
/// then to the far side of the middle from `against` (dark when `against`
/// is light, light when it's dark), its hue kept.
export function adapt(rgb, against) {
    const base = toLab(DARK_BASE)[0], lab = toLab(rgb), ref = toLab(against)[0];
    const lo = 50, hi = 50 + base, mid = (hi + lo) / 2;
    let l = lab[0] * ((100 - base) / 100) + base;
    if (ref > mid) {
        l = Math.min(l, 2 * mid - l);
        l = (l - base) * (lo - base) / (mid - base) + base;
    } else {
        l = Math.max(l, 2 * mid - l);
        l = 100 - (100 - l) * (100 - hi) / (100 - mid);
    }
    return fromLab([l, lab[1], lab[2]]);
}

const hex = rgb => "#" + rgb.map(c => c.toString(16).padStart(2, "0")).join("");

// Elements that hold no text of their own (nothing to adapt) or aren't drawn.
const SKIP = new Set(["html", "head", "meta", "title", "style", "script", "link", "base", "br", "wbr"]);
const VOID = new Set(["br", "wbr", "img", "hr", "meta", "link", "input", "col", "area", "base", "source", "embed", "param", "track"]);

function styleOf(attrs) {
    const m = /\sstyle\s*=\s*(?:"([^"]*)"|'([^']*)')/i.exec(attrs);
    return m ? (m[1] !== undefined ? m[1] : m[2]) : null;
}
function attrOf(attrs, name) {
    const m = new RegExp("\\s" + name + "\\s*=\\s*(?:\"([^\"]*)\"|'([^']*)'|([^\\s>]+))", "i").exec(attrs);
    return m ? (m[1] !== undefined ? m[1] : m[2] !== undefined ? m[2] : m[3]) : null;
}
function decl(style, names) {
    let v = null;
    for (const d of String(style || "").split(";")) {
        const m = /^\s*([a-z-]+)\s*:\s*(.*)$/i.exec(d);
        if (m && names.includes(m[1].toLowerCase())) v = m[2];
    }
    return v;
}
// The element's attributes with `props` set in its style (earlier
// declarations of them dropped) and the attributes in `attrs` replaced.
function rewrite(attrs, props, set) {
    let out = attrs;
    for (const [name, value] of Object.entries(set))
        if (attrOf(out, name) !== null)
            out = out.replace(new RegExp("(\\s" + name + "\\s*=\\s*)(?:\"[^\"]*\"|'[^']*'|[^\\s>/]+)", "i"), "$1\"" + value + "\"");
    const keys = Object.keys(props);
    const add = keys.map(k => k + ":" + props[k]).join(";");
    const st = styleOf(out);
    if (st === null) return out.replace(/\s*\/?$/, m => " style=\"" + add + "\"" + m);
    const kept = st.split(";").filter(d => {
        const m = /^\s*([a-z-]+)\s*:/i.exec(d);
        return d.trim() && !(m && keys.includes(m[1].toLowerCase()));
    });
    const q = /\sstyle\s*=\s*"/i.test(out) ? "\"" : "'";
    return out.replace(/(\sstyle\s*=\s*)(?:"[^"]*"|'[^']*')/i, (all, head) => head + q + kept.concat([add]).join(";") + q);
}

/// The body `html` with its colours adapted as Teams adapts a received
/// body: `mode` "dark" or "contrast" ("light" leaves it as written);
/// `pageText` the colour its text takes where it sets none.
export function adaptBody(html, mode, pageText) {
    html = String(html || "");
    if (mode !== "dark" && mode !== "contrast") return html;
    const root = parseColor(pageText) || [255, 255, 255];
    const stack = [{ name: "", text: root, link: false }];
    return html.replace(/<(\/?)([a-zA-Z][\w:-]*)((?:"[^"]*"|'[^']*'|[^'">])*)>/g, (all, close, tag, attrs) => {
        const name = tag.toLowerCase();
        if (close) {
            const i = stack.map(e => e.name).lastIndexOf(name);
            if (i > 0) stack.length = i;
            return all;
        }
        const parent = stack[stack.length - 1];
        const selfClosing = /\/\s*$/.test(attrs);
        let out = all;
        let text = parent.text, link = parent.link;
        if (!SKIP.has(name)) {
            const st = styleOf(attrs);
            if (mode === "contrast") {
                // A link, and what is in one, yellow; everything else white on black.
                link = name === "a" || parent.link;
                const fg = link ? "rgb(255, 255, 1)" : "#ffffff";
                const props = link ? { "background-color": "#000000", color: fg } : { "background-color": "#000000", "border-color": "#ffffff", color: fg };
                out = "<" + tag + rewrite(attrs, props, { color: link ? "#ffff01" : "#ffffff", bgcolor: "#000000" }) + ">";
                text = parseColor(fg);
            } else {
                const props = {}, set = {};
                const own = parseColor(decl(st, ["color"])) || parseColor(attrOf(attrs, "color"));
                text = own || parent.text;
                if (contrast(text, DARK_BASE) < MIN_CONTRAST) {
                    text = adapt(text, DARK_BASE);
                    props.color = hex(text); set.color = hex(text);
                }
                const bg = parseColor(decl(st, ["background-color", "background"])) || parseColor(attrOf(attrs, "bgcolor"));
                if (bg && contrast(bg, text) < MIN_CONTRAST) {
                    const nb = adapt(bg, text);
                    props["background-color"] = hex(nb); set.bgcolor = hex(nb);
                }
                if (Object.keys(props).length) out = "<" + tag + rewrite(attrs, props, set) + ">";
            }
        }
        if (!VOID.has(name) && !selfClosing) stack.push({ name, text, link });
        return out;
    });
}
