// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Teams' meeting stage rules (desktop/qml/meeting_stage.mjs, TASK-0601),
// as read from Teams' calling bundles (build 26304).
// `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import * as S from "../qml/meeting_stage.mjs";

test("gallery size: limit, recommended and selected as Teams works them out", () => {
    // A desktop that shows 49 (Teams' decode limits) and no server cap.
    assert.deepEqual(S.gallerySize({ deviceLimit: 49 }), { limit: 49, recommended: 16, selected: 16, overLimit: false });
    // A stored 49 stays.
    assert.deepEqual(S.gallerySize({ deviceLimit: 49, stored: 49 }).selected, 49);
    // A device that can show 9: recommended 9; a stored 16 is kept and
    // over the limit (Teams' "You might not see everyone's video").
    assert.deepEqual(S.gallerySize({ deviceLimit: 9 }), { limit: 9, recommended: 9, selected: 9, overLimit: false });
    assert.deepEqual(S.gallerySize({ deviceLimit: 9, stored: 16 }), { limit: 9, recommended: 9, selected: 16, overLimit: true });
    // Popped out, the selection comes down to the limit.
    assert.equal(S.gallerySize({ deviceLimit: 9, stored: 16, poppedOut: true }).selected, 9);
    // A limit between sizes rounds down; under the smallest, the smallest.
    assert.equal(S.gallerySize({ deviceLimit: 12 }).limit, 9);
    assert.equal(S.gallerySize({ deviceLimit: 2 }).limit, 4);
    assert.equal(S.gallerySize({ maxStreams: 20, deviceLimit: 49 }).limit, 16);
    // An unknown stored value falls back to the recommended.
    assert.equal(S.gallerySize({ deviceLimit: 49, stored: 7 }).selected, 16);
});

test("a speaker off the page takes the first non-speaking tile's place", () => {
    const ids = ["me", "a", "b", "c", "d", "e"];
    // Page of 4: me, a, b, c; e speaks.
    const o = S.stageOrder({ ids, fixed: ["me"], speakers: ["e"], pageSize: 4 });
    assert.deepEqual(o, ["me", "e", "b", "c", "d", "a"]);
    // Next, d speaks while e still is in the history: d replaces b (the
    // first tile not speaking); e keeps its place.
    const o2 = S.stageOrder({ prev: o, ids, fixed: ["me"], speakers: ["d", "e"], pageSize: 4 });
    assert.deepEqual(o2, ["me", "e", "d", "c", "b", "a"]);
    // A speaker already on the page moves nothing.
    assert.deepEqual(S.stageOrder({ prev: o2, ids, fixed: ["me"], speakers: ["c", "d", "e"], pageSize: 4 }), o2);
});

test("with every tile speaking, the least recent speaker below them makes room", () => {
    const ids = ["a", "b", "c", "d"];
    const prev = ["a", "b", "c", "d"];
    // a, b, c are on the page, all in the history (c the least recent); d
    // speaks now.
    assert.deepEqual(S.stageOrder({ prev, ids, speakers: ["d", "a", "b", "c"], pageSize: 3 }), ["a", "b", "d", "c"]);
    // A speaker ranking below everyone on the page stays off it.
    assert.deepEqual(S.stageOrder({ prev, ids, speakers: ["a", "b", "c", "d"], pageSize: 3 }), prev);
});

test("no swapping while pinned or spotlighted, off the first page, or when everyone fits", () => {
    const ids = ["a", "b", "c", "d"];
    assert.deepEqual(S.stageOrder({ ids, speakers: ["d"], pageSize: 2, frozen: true }), ids);
    assert.deepEqual(S.stageOrder({ ids, speakers: ["d"], pageSize: 2, firstPage: false }), ids);
    assert.deepEqual(S.stageOrder({ ids, speakers: ["d"], pageSize: 4 }), ids);
});

test("fixed tiles keep their places and newcomers join at the end", () => {
    const o = S.stageOrder({ prev: ["b", "me", "a"], ids: ["me", "a", "b", "c"], fixed: ["me"], pageSize: 9 });
    assert.deepEqual(o, ["me", "b", "a", "c"]);
    // Someone who left drops out.
    assert.deepEqual(S.stageOrder({ prev: o, ids: ["me", "a", "c"], fixed: ["me"], pageSize: 9 }), ["me", "a", "c"]);
});

test("raised hands are promoted by Teams' slot table", () => {
    assert.equal(S.handSlots(2), 0);
    assert.equal(S.handSlots(3), 1);
    assert.equal(S.handSlots(6), 2);
    assert.equal(S.handSlots(11), 3);
    assert.equal(S.handSlots(26), 4);
    // Nine visible tiles: two hands go after the top seven speakers.
    const sp = ["s1", "s2", "s3", "s4", "s5", "s6", "s7", "s8"];
    assert.deepEqual(S.promotedSpeakers({ speakers: sp, hands: ["h1", "h2", "h3"], visible: 9 }),
        ["s1", "s2", "s3", "s4", "s5", "s6", "s7", "h1", "h2", "s8"]);
    // A raised hand already fixed on the stage uses a promotion up.
    assert.deepEqual(S.promotedSpeakers({ speakers: ["s1"], hands: ["me", "h1"], visible: 4, fixed: ["me"] }), ["s1"]);
    // No hands: the speakers as they are.
    assert.deepEqual(S.promotedSpeakers({ speakers: sp, visible: 9 }), sp);
    // Then the swap brings a promoted hand onto the page.
    const ids = ["a", "b", "c", "d", "h"];
    const promoted = S.promotedSpeakers({ speakers: [], hands: ["h"], visible: 4 });
    assert.deepEqual(S.stageOrder({ ids, speakers: promoted, pageSize: 4 }), ["h", "b", "c", "d", "a"]);
});

test("side bar widths from Teams' stage buckets", () => {
    // winpc's 856 x 537 window (the stage about 850 x 480): 160.
    assert.equal(S.sideBarWidth(850, 480), 160);
    // A 1266 x 673 window's stage: 240.
    assert.equal(S.sideBarWidth(1260, 576), 240);
    // Large screens: 327.
    assert.equal(S.sideBarWidth(2200, 1000), 327);
    // Short stages.
    assert.equal(S.sideBarWidth(1260, 210), 120);
    assert.equal(S.sideBarWidth(1260, 210, true), 90);
    assert.equal(S.sideBarWidth(1260, 180, true), 70);
    assert.equal(S.sideBarWidth(1260, 180), 100);
    assert.equal(S.sideBarWidth(450, 480), 100);
    assert.equal(S.sideBarWidth(1260, 300, true), 120);
});

test("top bar heights from Teams' stage buckets", () => {
    assert.equal(S.topBarHeight(1260, 576), 90);
    assert.equal(S.topBarHeight(1260, 700), 134);
    assert.equal(S.topBarHeight(2200, 1000), 184);
    assert.equal(S.topBarHeight(1260, 240), 70);
});

test("side bar: one 16:9 column if all fit, else two 4:3 columns", () => {
    // 160 wide: always one column (no room for two).
    assert.deepEqual(S.sideBarGrid(160, 576, 10), { cols: 1, ratio: [16, 9], pageSize: 6, tileW: 160, tileH: 90 });
    // 240 wide, 576 tall: four 16:9 fit (135 each); three people fit.
    assert.equal(S.sideBarGrid(240, 576, 3).cols, 1);
    // Five don't: two columns of 4:3 (120 x 90), six rows.
    assert.deepEqual(S.sideBarGrid(240, 576, 5), { cols: 2, ratio: [4, 3], pageSize: 5, tileW: 120, tileH: 90 });
    assert.equal(S.sideBarGrid(240, 576, 20).pageSize, 12);
});

test("top bar: the shape that fits the most across", () => {
    // 90 tall, 1260 wide: 16:9 fits 7, 4:3 fits 10, 1:1 fits 14.
    assert.deepEqual(S.topBarGrid(1260, 90, 20), { ratio: [1, 1], pageSize: 14, tileW: 90, tileH: 90 });
    // Few people: a tie goes to 16:9.
    assert.deepEqual(S.topBarGrid(1260, 90, 3).ratio, [16, 9]);
    // Narrower than one tile: one tile, shrunk to the width.
    const narrow = S.topBarGrid(314, 350, 5);
    assert.equal(narrow.pageSize, 1);
    assert.ok(narrow.tileW <= 314);
});

test("pages", () => {
    assert.deepEqual(S.pages(10, 4, 5), { pageCount: 3, page: 2 });
    assert.deepEqual(S.pageItems([1, 2, 3, 4, 5, 6, 7, 8, 9, 10], 4, 2), [7, 8, 9, 10]);
    assert.deepEqual(S.pageItems([1, 2, 3, 4, 5], 4, 0), [1, 2, 3, 4]);
    assert.ok(S.autoTop(400, 600));
    assert.ok(!S.autoTop(600, 400));
});

test("tile reactions take Teams' size for the tile", () => {
    assert.equal(S.tileReactionSize(160, 90), 42);
    assert.equal(S.tileReactionSize(240, 135), 56);
    assert.equal(S.tileReactionSize(450, 253), 84);
    assert.equal(S.tileReactionSize(640, 360), 112);
    assert.equal(S.tileReactionSize(1200, 675), 140);
    assert.equal(S.tileReactionSize(1500, 800), 168);
    assert.equal(S.tileReactionSize(1800, 900), 224);
    // The visual refresh: nearest to 70% of the shorter side.
    assert.equal(S.tileReactionSize(450, 253, true), 168);
    assert.equal(S.tileReactionSize(160, 90, true), 56);
});

test("reaction pictures carry the skin tone where Teams has one", () => {
    assert.equal(S.reactionSprite("like", 2, 64), "https://statics.teams.cdn.office.net/evergreen-assets/skype/v2/yesV4-3D_s3/64a.png");
    assert.equal(S.reactionSprite("heart", 2, 84), "https://statics.teams.cdn.office.net/evergreen-assets/skype/v2/heartV4-3D/84a.png");
    assert.equal(S.reactionSprite("applause", 0, 168), "https://statics.teams.cdn.office.net/evergreen-assets/skype/v2/clapV4-3D/168a.png");
    assert.equal(S.reactionSprite("nope", 0, 64), "");
});

test("floating reactions: sizes, shapes and the 25-step pattern", () => {
    assert.equal(S.overlaySize(1227), 56);
    assert.equal(S.overlaySize(1228), 74);
    assert.deepEqual(S.floatShape(2), { scale: 1, travel: 0.95, opacity: 1 });
    assert.equal(S.floatShape(4, () => 0.99).scale, 0.9);
    assert.equal(S.floatShape(9, () => 0.99).scale, 0.8);
    assert.equal(S.floatLeft(0, 1000), 500);
    assert.equal(S.floatLeft(1, 1000), 650);
    assert.equal(S.floatLeft(2, 1000), 350);
    assert.equal(S.floatLeft(5, 1000), 950);
    assert.equal(S.floatLeft(25, 1000), 500);
});

test("the audio bar's +N slot", () => {
    assert.equal(S.overflowHidden(8, 8), 0);
    assert.equal(S.overflowHidden(9, 8), 2);
    assert.equal(S.overflowHidden(5, 3), 3);
    assert.equal(S.overflowHidden(3, 0), 0);
});
