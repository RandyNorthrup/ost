// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Reading attributes out of sanitized HTML in QML (Q25 audit, TASK-0581).
//
// A tag's attributes are read in order and matched by their whole name, so
// `data-src` or `data-href` (which html_safe keeps, up to 2000 characters,
// as Outlook's and Teams' own markers) can never stand in for `src` or
// `href`. A pattern such as /<img\b[^>]*\bsrc="([^"]*)"/ matches the last
// "src=" in the tag, `data-src=` included, and handed its value to Qt's
// rich text, which loads it. Tested by desktop/tests/html_attr.test.mjs.

/// The value of attribute `name` in one tag ("<img ...>", "<a ...>"),
/// as written (still entity-escaped), or null when the tag has none. Only
/// a name=value pair counts; names compare without case.
export function tagAttr(tag, name) {
    const s = String(tag || "")
    const want = String(name).toLowerCase()
    let i = 0
    if (s[i] === "<") {
        i++
        while (i < s.length && !/[\s>/]/.test(s[i])) i++
    }
    while (i < s.length) {
        while (i < s.length && /[\s/]/.test(s[i])) i++
        if (i >= s.length || s[i] === ">") return null
        const start = i
        while (i < s.length && !/[\s=>/]/.test(s[i])) i++
        const n = s.slice(start, i).toLowerCase()
        while (i < s.length && /\s/.test(s[i])) i++
        if (s[i] !== "=") {
            if (i === start) i++
            continue
        }
        i++
        while (i < s.length && /\s/.test(s[i])) i++
        let value
        if (s[i] === "\"" || s[i] === "'") {
            const q = s[i]
            const end = s.indexOf(q, i + 1)
            value = s.slice(i + 1, end < 0 ? s.length : end)
            i = end < 0 ? s.length : end + 1
        } else {
            const vs = i
            while (i < s.length && !/[\s>]/.test(s[i])) i++
            value = s.slice(vs, i)
        }
        if (n === want) return value
    }
    return null
}

/// Whether `src` is a picture kept inside the HTML itself as a raster
/// image (a data: address): the only icon a file link shows.
export function rasterDataImage(src) {
    return /^data:image\/(?:png|jpe?g|gif|webp|bmp);base64,[A-Za-z0-9+/=]+$/i.test(String(src || ""))
}

function unescapeHtml(s) {
    return String(s).replace(/&quot;/g, "\"").replace(/&lt;/g, "<").replace(/&gt;/g, ">").replace(/&amp;/g, "&")
}

/// The http(s) addresses of a message's links (its <a> tags' own href).
export function linkHrefs(html) {
    const out = []
    const re = /<a\b[^>]*>/gi
    const text = String(html || "")
    let m
    while ((m = re.exec(text)) !== null) {
        const h = tagAttr(m[0], "href")
        if (h !== null && /^https?:/i.test(h)) out.push(unescapeHtml(h))
    }
    return out
}

/// A file link as the meeting form's editor shows it (MeetingForm.qml): its
/// address, a 16 px icon when the link's picture is a raster data: image,
/// and its name on the chip colour `chip`.
export function fileLinkShown(a, chip) {
    const open = (/^<a\b[^>]*>/i.exec(a) || [""])[0]
    const href = tagAttr(open, "href") || ""
    const img = (/<img\b[^>]*>/i.exec(a) || [""])[0]
    const src = img ? tagAttr(img, "src") || "" : ""
    const icon = rasterDataImage(src) ? src : ""
    const name = a.replace(/^<a\b[^>]*>/i, "").replace(/<\/a>\s*$/i, "").replace(/<img\b[^>]*>/gi, "")
    return "<a href=\"" + href + "\" style=\"background-color:" + chip + "\">"
        + (icon ? "<img src=\"" + icon + "\" width=\"16\" height=\"16\" style=\"vertical-align: middle; font-size: 40px\" />" : "")
        + name + "</a>"
}

/// The meeting form's body parts Qt's rich text can't keep as Outlook wrote
/// them (MeetingForm.qml keepBodyParts): OneDrive file links (Outlook's
/// read-only link entity), the ids of links, and pictures kept as data:
/// addresses, which `sizeOf(src)` measures ([width, height] or null) to fit
/// them into 729 px. Returns {html, links, pictures, ids}.
export function keepBodyParts(html, chip, sizeOf) {
    const links = {}, pictures = {}, ids = {}
    // (As Outlook saves it, the delimiters carry the text's font and the
    // link sits in two spans: Teams on winpc, 2026-11-24. Its legacy
    // <font size> gives way to sizes inside it: innerFontSizesWin.)
    html = innerFontSizesWin(html).replace(/<span class="entityDelimiterBefore"[^>]*>[^<]*<\/span>\s*<span class="_Entity[^"]*"[^>]*>\s*(?:<span>\s*)+(<a\b[^>]*data-loopstyle="linkonly"[^>]*>[\s\S]*?<\/a>)\s*(?:<\/span>\s*)+<span class="entityDelimiterAfter"[^>]*>[^<]*<\/span>/g, (all, a) => {
        const href = tagAttr((/^<a\b[^>]*>/i.exec(a) || [""])[0], "href")
        if (href === null) return all
        links[unescapeHtml(href)] = all.replace(/\s+data-imagetype="[^"]*"/g, "")
        return "​" + fileLinkShown(a, chip) + "​"
    })
    // A link with an id (the Teams meeting block's) would come back from Qt
    // split after its first letter, the rest no longer a link: the editor
    // gets it without the id, which goes back on save.
    html = html.replace(/<a\b([^>]*)>/gi, (all, attrs) => {
        const tag = "<a" + attrs + ">"
        const h = tagAttr(tag, "href")
        const idAttr = tagAttr(tag, "id")
        const id = idAttr !== null ? idAttr : tagAttr(tag, "name")
        if (h === null || id === null) return all
        ids[unescapeHtml(h)] = id
        return "<a" + attrs.replace(/\s+(?:id|name)="[^"]*"/gi, "") + ">"
    })
    html = html.replace(/<img\b[^>]*>/gi, tag => {
        const src = tagAttr(tag, "src")
        if (src === null || !/^data:image\//i.test(src)) return tag
        pictures[src] = tag.replace(/\s+data-imagetype="[^"]*"/g, "")
        const width = tagAttr(tag, "width")
        if (width !== null && /^\d/.test(width)) return tag
        const size = sizeOf ? sizeOf(src) : null
        if (!size) return tag
        const k = Math.min(1, 729 / size[0])
        return tag.replace(/^<img\b/i, "<img width=\"" + Math.round(size[0] * k) + "\" height=\"" + Math.round(size[1] * k) + "\"")
    })
    return { html, links, pictures, ids }
}

/// A legacy `<font size>` over text that sets its own font-size (Outlook's
/// bodies: `<font size="2"><span style="font-size:11pt">`) loses its size
/// attribute: a browser lets the inner size win, Qt's rich text the outer
/// one, so Outlook's 11pt (14.67 px in Teams 26334) came out about 11 px
/// (TASK-0750). A <font> keeps its size when any of its text isn't inside
/// a sized element (a heading next to sized detail), or nothing is sized.
export function innerFontSizesWin(html) {
    const s = String(html || "")
    // Each <font> with its own closing tag (nested ones counted), so
    // the text checked runs to the matching </font>, not the first one.
    const tags = /<(\/?)font\b([^>]*)>/gi, opens = [], strip = new Set()
    let m
    while ((m = tags.exec(s)) !== null) {
        if (!m[1]) opens.push({ start: m.index, end: tags.lastIndex })
        else if (opens.length) {
            const o = opens.pop(), inner = s.slice(o.end, m.index)
            if (/font-size\s*:/i.test(inner) && allTextSized(inner)) strip.add(o.start)
        }
    }
    if (!strip.size) return s
    let out = "", last = 0
    tags.lastIndex = 0
    while ((m = tags.exec(s)) !== null) {
        if (m[1] || !strip.has(m.index)) continue
        out += s.slice(last, m.index) + "<font" + m[2].replace(/\s+size\s*=\s*(?:"[^"]*"|'[^']*'|[^\s>]+)/gi, "") + ">"
        last = tags.lastIndex
    }
    return out + s.slice(last)
}

/// Whether every bit of text in `inner` sits inside an element whose style
/// sets a font-size (walking its tags; void tags open nothing).
function allTextSized(inner) {
    const stack = [], tags = /<(\/?)([a-zA-Z][\w-]*)\b([^>]*)>/g
    let sized = 0, last = 0, m
    const bare = t => sized === 0 && /\S/.test(t.replace(/&nbsp;|&#160;|\u200b/gi, ""))
    while ((m = tags.exec(inner)) !== null) {
        if (bare(inner.slice(last, m.index))) return false
        last = tags.lastIndex
        const name = m[2].toLowerCase()
        if (/^(br|img|hr|wbr|input|col|area|source|meta|link)$/.test(name) || /\/\s*$/.test(m[3])) continue
        if (m[1]) {
            const i = stack.map(e => e.name).lastIndexOf(name)
            if (i >= 0) sized -= stack.splice(i).filter(e => e.sized).length
        } else {
            const s = /font-size\s*:/i.test(m[3])
            stack.push({ name: name, sized: s })
            if (s) sized++
        }
    }
    return !bare(inner.slice(last))
}
