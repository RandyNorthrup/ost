// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import { test } from "node:test";
import assert from "node:assert/strict";
import { parts } from "../qml/post_body.mjs";

const adaptive = {
    content_type: "application/vnd.microsoft.card.adaptive",
    content: { type: "AdaptiveCard", body: [{ type: "TextBlock", text: "Build completed" }] },
};
const connector = {
    content_type: "application/vnd.microsoft.teams.card.o365connector",
    content: { title: "Workflow requested" },
};
const unsupported = { content_type: "unknown", content: {} };

for (const [kind, card] of [
    ["adaptive", adaptive],
    ["connector", connector],
    ["hero", { content_type: "application/vnd.microsoft.card.hero", content: { title: "Result" } }],
    ["thumbnail", { content_type: "application/vnd.microsoft.card.thumbnail", content: { title: "Result" } }],
    ["list", { content_type: "application/vnd.microsoft.teams.card.list", content: { items: [] } }],
]) {
    test(`a ${kind} attachment replaces the card-only preview`, () => {
        assert.deepEqual(parts({ text: "Sent a card", cards: [card] }), [{ card, kind, index: 0 }]);
    });
}

test("card actions retain attachment indices after inline content and skipped cards", () => {
    const picture = { local_path: "picture.png" };
    const fluid = { content_type: "application/vnd.microsoft.card.fluidEmbedCard", content: { componentUrl: "loop" } };
    assert.deepEqual(parts({
        html: "<p>Build update</p>", images: [picture], flow: [{ pic: 0 }, { html: "Results" }],
        cards: [unsupported, connector, fluid, adaptive],
    }), [
        { html: "<p>Build update</p>", plain: "" }, { pic: picture, index: 0 }, { html: "Results" },
        { card: connector, kind: "connector", index: 1 }, { fluid: "loop" },
        { card: adaptive, kind: "adaptive", index: 3 },
    ]);
});

test("unsupported or empty cards keep their preview, and deleted posts keep their tombstone", () => {
    assert.deepEqual(parts({ text: "Sent a card", cards: [unsupported, { ...adaptive, content: null }] }), [
        { html: "", plain: "Sent a card" },
    ]);
    assert.deepEqual(parts({ deleted: true, cards: [adaptive] }), [{ deleted: true }]);
    assert.deepEqual(parts(null), []);
});
