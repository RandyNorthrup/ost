// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Teams' meeting stage rules (TASK-0601), read from Teams' own calling
// bundles (build 26304: the modern stage layout 813237 and 2998, gallery
// size 296162, bar sizing 78251/795066/254305, the bar strategies 108874)
// and docs/spec/call-and-meeting-window.md §8.2. Pure functions, so the
// call window binds to them and `node --test desktop/tests/` checks them.

// ---- Gallery size (296162 useMixedGridGallerySize) ----

/// Teams' mixedGridSizes.sizes and defaultSize.
export const GALLERY_SIZES = [4, 9, 16, 49];
export const DEFAULT_GALLERY_SIZE = 16;
/// The stream cap when the server sets none (303772 fg).
export const MAX_STREAMS_FALLBACK = 49;

/// Teams' `l(n, sizes)`: n itself if it is a size, else the largest size
/// under it, else the smallest.
export function nearestSize(n, sizes = GALLERY_SIZES) {
    if (!sizes || sizes.length === 0 || sizes.indexOf(n) >= 0) return n;
    const under = sizes.filter(s => s < n);
    return under.length ? under[under.length - 1] : sizes[0];
}

/// The gallery's sizes: `limit` (what the device can show: the stream
/// cap, then the device's own video limit for where the gallery is),
/// `recommended` (the limit, at most the default size), `selected` (the
/// stored choice, else the recommended; a popped-out window keeps it
/// within the limit) and `overLimit` (Teams' "You might not see everyone's
/// video" alert: in Gallery when the selection is over the limit).
export function gallerySize({ maxStreams, deviceLimit, stored, poppedOut } = {}) {
    const cap = maxStreams || MAX_STREAMS_FALLBACK;
    const limit = nearestSize(deviceLimit ? Math.min(deviceLimit, cap) : cap);
    const recommended = nearestSize(Math.min(limit, DEFAULT_GALLERY_SIZE));
    let selected = GALLERY_SIZES.indexOf(stored) >= 0 ? stored : recommended;
    if (poppedOut) selected = selected < limit ? selected : limit;
    return { limit, recommended, selected, overLimit: limit < selected };
}

/// The Gallery size submenu's sizes over the limit: disabled when popped
/// out ("Unavailable when content is popped out"), else shown with Teams'
/// warning ("Your device might not be able to show this many videos").
export function sizeOverLimit(size, limit) {
    return size > limit;
}

// ---- Who shows where: the active speaker swap (813237 class ft) ----

/// A stage's order after Teams' rebuild. `prev`: the order shown so far
/// (ids); `ids`: who belongs there now, in Teams' join order; `fixed`: ids
/// that keep their places (your tile in the gallery, a screen share,
/// pinned and spotlighted people: shouldPreserveItemOrder); `speakers`:
/// the dominant speaker history, most recent first (with raised hands
/// promoted, see promotedSpeakers); `pageSize`: how many show on a page;
/// `firstPage`: the first page is showing (Teams swaps only there);
/// `frozen`: someone is pinned or spotlighted (no swapping then).
///
/// Everyone keeps their place; newcomers go at the end. Then each speaker
/// off the page, most recent first, takes the place of the first tile on
/// the page that isn't a speaker (and isn't fixed), else of the least
/// recent speaker on the page that ranks below them; the tile they
/// replace takes their old place.
export function stageOrder({ prev = [], ids = [], fixed = [], speakers = [], pageSize = 0, firstPage = true, frozen = false } = {}) {
    const present = new Set(ids);
    const order = prev.filter(id => present.has(id));
    const placed = new Set(order);
    for (const id of ids) if (!placed.has(id)) { order.push(id); placed.add(id) }
    // Fixed tiles go where their own order puts them (Teams places them
    // among the fixed ones by order, ahead of the rest).
    const fixedSet = new Set(fixed.filter(id => present.has(id)))
    if (fixedSet.size) {
        const fixedInOrder = ids.filter(id => fixedSet.has(id));
        const rest = order.filter(id => !fixedSet.has(id));
        order.splice(0, order.length, ...fixedInOrder, ...rest);
    }
    if (frozen || !firstPage || pageSize <= 0 || order.length <= pageSize) return order;
    const rank = new Map();
    speakers.forEach((id, i) => { if (!rank.has(id)) rank.set(id, i) });
    for (const sp of speakers) {
        const at = order.indexOf(sp);
        if (at < pageSize || fixedSet.has(sp)) continue;
        let to = -1;
        for (let i = 0; i < pageSize; i++)
            if (!fixedSet.has(order[i]) && !rank.has(order[i])) { to = i; break }
        if (to < 0) {
            const mine = rank.get(sp);
            let worst = -1;
            for (let i = 0; i < pageSize; i++) {
                const r = rank.get(order[i]);
                if (!fixedSet.has(order[i]) && r !== undefined && r > mine && r > worst) { worst = r; to = i }
            }
        }
        if (to < 0) continue;
        order[at] = order[to];
        order[to] = sp;
    }
    return order;
}

// ---- Raised hands promoted into view (813237 vi, In) ----

/// How many raised hands Teams promotes for this many visible tiles.
export function handSlots(visible) {
    for (const [min, slots] of [[26, 4], [11, 3], [6, 2], [3, 1]])
        if (visible >= min) return slots;
    return 0;
}

/// The speaker list with raised hands promoted (Teams' lean layouts:
/// Gallery, Speaker, Videos first). `visible`: tiles shown on the stage
/// that don't keep fixed places; `hands`: raised hands in raise order;
/// `fixed`: ids that keep their places (a fixed raised hand uses up a
/// promotion). The top speakers keep all but the promoted places, then
/// come the first raised hands, then the other speakers.
export function promotedSpeakers({ speakers = [], hands = [], visible = 0, fixed = [] } = {}) {
    if (!hands.length) return speakers;
    const fixedSet = new Set(fixed);
    const free = hands.filter(id => !fixedSet.has(id));
    const used = hands.length - free.length;
    const slots = handSlots(visible) - used;
    if (slots <= 0) return speakers;
    const out = [];
    const seen = new Set();
    for (const id of speakers.slice(0, visible - slots).concat(free.slice(0, slots), speakers))
        if (!seen.has(id)) { seen.add(id); out.push(id) }
    return out;
}

// ---- Side and top bars (calling-app ki, 795066 y, 254305 t, 108874) ----

/// Teams' stage breakpoints for a stage `w` x `h` (calling-app ki: vm, I0,
/// fc).
export function breakpoints(w, h) {
    const minWidth = w > 2100 ? 2100 : w > 1052 ? 1052 : w > 400 ? 400 : 100;
    const relWidth = w > 1635 ? 1635 : w > 1200 ? 1200 : w > 800 ? 800 : w > 500 ? 500 : 300;
    const relHeight = h > 920 ? 920 : h > 670 ? 670 : h > 400 ? 400 : h > 250 ? 250 : h > 200 ? 200 : 150;
    return { minWidth, relWidth, relHeight };
}

/// The side bar's width in a stage `w` x `h` (795066
/// calculateWidthBasedOnModernStageBreakpointsInPx); `pinned`: the
/// centre holds pinned or spotlighted people.
export function sideBarWidth(w, h, pinned = false) {
    const { minWidth: p, relWidth: I, relHeight: A } = breakpoints(w, h);
    if (A < 200 && pinned) return 70;
    if (A === 200) return pinned ? 90 : 120;
    if (p === 2100 && I === 1635) return 327;
    if (I > 800 && p > 400 && !((A === 250 && pinned) || A < 200)) return 240;
    if (A === 250 && pinned && I >= 500) return 120;
    if ((A <= 250 && I < 500) || I < 500 || A < 200) return 100;
    return 160;
}

/// The top bar's height in a stage `w` x `h` (254305
/// calculateHeightBasedOnModernStageBreakpointsInPx).
export function topBarHeight(w, h) {
    const { minWidth: u, relHeight: o } = breakpoints(w, h);
    if (u === 2100 && o === 920) return 184;
    if (o > 400 && u > 400) return 134;
    if (o > 250 && u > 100) return 90;
    return 70;
}

/// Tile shapes Teams' bars use (544727): 16:9, 4:3, 1:1, with their least
/// areas.
export const BAR_RATIOS = [
    { w: 16, h: 9, minArea: 14000 },
    { w: 4, h: 3, minArea: 11500 },
    { w: 1, h: 1, minArea: 10000 },
];

/// The side bar (108874 sh): one column of 16:9 tiles when everyone fits
/// (or the bar is too narrow for two), else two columns of 4:3. Returns
/// {cols, ratio: [w, h], pageSize, tileW, tileH} for `count` people in a
/// bar `w` x `h`.
export function sideBarGrid(w, h, count) {
    const oneColTiles = Math.floor(h / (w * 9 / 16));
    const spare = w - 16 * 10;
    let cols, ratio, pageSize;
    if (spare / w * 100 < 10 || spare <= 0 || count <= oneColTiles) {
        cols = 1; ratio = [16, 9];
        pageSize = Math.floor(h / (w * 9 / 16)) || 1;
    } else {
        cols = 2; ratio = [4, 3];
        pageSize = Math.floor(h / (w / 2 * 3 / 4)) * 2 || 2;
    }
    pageSize = Math.min(pageSize, Math.max(count, 0));
    const tileW = w / cols;
    return { cols, ratio, pageSize, tileW, tileH: tileW * ratio[1] / ratio[0] };
}

/// The top bar (108874 Fl): the shape that fits the most tiles across a
/// bar `w` x `h` (ties go to the larger least area, so 16:9 first).
/// Returns {ratio: [w, h], pageSize, tileW, tileH}.
export function topBarGrid(w, h, count) {
    let best = { ratio: [16, 9], pageSize: 0, minArea: 0 };
    for (const r of BAR_RATIOS) {
        const n = Math.min(Math.floor(w / (h * r.w / r.h)), count);
        if (n > best.pageSize || (n === best.pageSize && r.minArea > best.minArea))
            best = { ratio: [r.w, r.h], pageSize: n, minArea: r.minArea };
    }
    // A bar narrower than one tile still shows one, shrunk to fit.
    const tileW = Math.min(h * best.ratio[0] / best.ratio[1], Math.max(w, 0));
    return { ratio: best.ratio, pageSize: count > 0 ? Math.max(1, best.pageSize) : 0, tileW, tileH: tileW * best.ratio[1] / best.ratio[0] };
}

/// Gallery at top by itself (enableDynamicNarrowMode): the centre is
/// portrait.
export function autoTop(centreW, centreH) {
    return centreH > centreW;
}

// ---- Pages ----

/// Teams' page count and the page in range.
export function pages(count, pageSize, page) {
    const pageCount = pageSize > 0 ? Math.max(1, Math.ceil(count / pageSize)) : 1;
    return { pageCount, page: Math.max(0, Math.min(page, pageCount - 1)) };
}

/// The ids on page `page` (0-based): Teams fills the last page from the
/// end (calling-app: a short last page shows the last pageSize items).
export function pageItems(order, pageSize, page) {
    if (pageSize <= 0) return order.slice();
    const start = page * pageSize;
    return start + pageSize > order.length ? order.slice(Math.max(0, order.length - pageSize)) : order.slice(start, start + pageSize);
}

/// The area of the largest 16:9 box in `w` x `h` (544727 e: how much room
/// shared content gets).
export function contentArea(w, h) {
    if (w <= 0 || h <= 0) return 0;
    return w / h > 16 / 9 ? h * 16 / 9 * h : w * w * 9 / 16;
}

// ---- Reactions (TASK-0604; 926327 tile reactions, 776505 overlay) ----

/// Teams' tile reaction sizes, by name.
export const REACTION_SIZES = { "extra-small": 42, small: 56, medium: 84, large: 112, "extra-large": 140, "meeting-jumbo": 168, "meeting-giant": 224 };
/// How long a reaction stays on its sender's tile (meetingReactionLifetimeInMs).
export const REACTION_LIFETIME_MS = 4250;

/// The reaction's size on a tile `w` x `h`: by the tile's height
/// (reactionSizeContainerBreakpoints), or, with Teams' stage visual
/// refresh, the size nearest 70% of the tile's shorter side (at most 224).
export function tileReactionSize(w, h, visualRefresh = false) {
    if (visualRefresh) {
        const want = Math.min(0.7 * Math.min(w, h), 224);
        let best = 42;
        for (const s of Object.values(REACTION_SIZES)) if (Math.abs(s - want) < Math.abs(best - want)) best = s;
        return best;
    }
    return h < 100 ? 42 : h < 150 ? 56 : h < 280 ? 84 : h < 410 ? 112 : h < 715 ? 140 : h < 875 ? 168 : 224;
}

/// The skin-tone reactions (402023 ML).
export const SKIN_TONE_REACTIONS = ["like", "applause", "okay", "wave", "handshake", "luck"];
/// Teams' reaction pictures on its CDN (834756 Ge): V4 3D sprites of
/// `REACTION_FRAMES` frames at 24 fps, `{size}a.png`, a skin tone as
/// `_s{tone + 1}`.
export const REACTION_ASSETS = { like: "yes", heart: "heart", applause: "clap", laugh: "laugh", surprised: "surprised" };
export const REACTION_FRAMES = 102;
export function reactionSprite(name, tone, size) {
    const a = REACTION_ASSETS[name];
    if (!a) return "";
    const t = tone > 0 && SKIN_TONE_REACTIONS.indexOf(name) >= 0 ? `_s${Math.min(tone, 5) + 1}` : "";
    return `https://statics.teams.cdn.office.net/evergreen-assets/skype/v2/${a}V4-3D${t}/${size}a.png`;
}

/// The floating overlay's emoji size (overlay width ≥ 1228: 74).
export function overlaySize(width) {
    return width >= 1228 ? 74 : 56;
}
/// The floating overlay's timing (776505): 2.133 s, rising on
/// cubic-bezier(0, 0.83, 0.19, 1.09); opacity peaks at 31.2% and holds
/// to 67.2%.
export const FLOAT_MS = 2133;
export const FLOAT_BEZIER = [0, 0.83, 0.19, 1.09];
export const FLOAT_FADE_IN = 0.312;
export const FLOAT_FADE_OUT = 0.672;
/// The shapes a floating reaction takes (508367): with fewer than three
/// floating, full size to 95% of the height; else at random among these.
const FLOAT_SHAPES = [
    { scale: 1, travel: 0.95, opacity: 1 },
    { scale: 0.9, travel: 0.7 * 0.95, opacity: 0.9 },
    { scale: 0.8, travel: 0.4 * 0.95, opacity: 0.8 },
];
export function floatShape(active, rand = Math.random) {
    const i = active < 3 ? 0 : active < 5 ? Math.floor(rand() * 2) : Math.floor(rand() * 3);
    return FLOAT_SHAPES[Math.min(i, 2)];
}
/// The 25-step left offset pattern around the centre (464777).
const FLOAT_STEPS = [0, 0.3, 0.3, 0.6, 0.6, 0.9, 0.9, 0.75, 0.75, 0.375, 0.525, 0.15, 0.225, 0.075, 0.075, 0.225, 0.15, 0.45, 0.375, 0.675, 0.675, 0.825, 0.825, 0.525, 0.45];
export const FLOAT_PATTERN = 25;
/// The left edge of the `index`th floating reaction in an overlay whose
/// usable width (its width less the emoji's) is `room`.
export function floatLeft(index, room) {
    const half = room / 2;
    const i = index % FLOAT_PATTERN;
    if (i === 0) return half;
    const dir = (i % 2) * 2 - 1;
    return half + dir * FLOAT_STEPS[i] * half;
}
/// How many may float at once (the overlay's primary capacity).
export const FLOAT_CAPACITY = 50;

/// Teams' audio bar overflow (254305 calculateVisibleAndHiddenItemCount):
/// with `count` people and room for `slots`, how many the "+N" slot hides
/// (0 when everyone fits; the slot itself takes one place, and a "+1" is
/// never shown).
export function overflowHidden(count, slots) {
    if (slots <= 0 || count <= slots) return 0;
    return count - (slots - 1);
}
