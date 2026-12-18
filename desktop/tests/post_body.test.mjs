// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import { test } from "node:test";
import assert from "node:assert/strict";
import { freshOverride, inputsFor, keptInputs, parts, replyChain, sourceKey, withInputs } from "../qml/post_body.mjs";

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

test("a card drawn again shows what was filled in on it", () => {
    const content = {
        type: "AdaptiveCard",
        body: [
            { type: "Input.Text", id: "name", value: "" },
            { type: "Container", items: [{ type: "Input.Toggle", id: "ok", valueOn: "yes" }] },
            { type: "Input.ChoiceSet", id: "pick", choices: [] },
            { type: "TextBlock", id: "name", text: "not an input" },
        ],
    };
    const out = withInputs(content, { name: "Ada", ok: "yes", pick: "a,b" });
    assert.equal(out.body[0].value, "Ada");
    assert.equal(out.body[1].items[0].value, "yes");
    assert.equal(out.body[2].value, "a,b");
    assert.equal(out.body[3].value, undefined);
    // The card's own content is left as it was.
    assert.equal(content.body[0].value, "");
    // Nothing filled in: the same content.
    assert.equal(withInputs(content, {}), content);
    assert.equal(withInputs(content, undefined), content);
});

test("a post's card invokes in its reply chain", () => {
    assert.equal(replyChain("19:c@thread.tacv2", "1700000000123"), "19:c@thread.tacv2;messageid=1700000000123");
    // A chat's card, or no post: its own conversation.
    assert.equal(replyChain("19:c@thread.tacv2", ""), "19:c@thread.tacv2");
    assert.equal(replyChain("19:c@thread.tacv2", undefined), "19:c@thread.tacv2");
    // Only a post's id, and never a second messageid.
    assert.equal(replyChain("19:c@thread.tacv2", "1;x"), "19:c@thread.tacv2");
    assert.equal(replyChain("19:c@thread.tacv2;messageid=1", "2"), "19:c@thread.tacv2;messageid=1");
});

test("filled-in values come back only on the same card", () => {
    const card = { type: "AdaptiveCard", body: [{ type: "Input.Text", id: "name" }] };
    const kept = keptInputs({ name: "Ada" }, card);
    // A redraw of the same card (a new but equal object): the values.
    assert.deepEqual(inputsFor(kept, JSON.parse(JSON.stringify(card))), { name: "Ada" });
    // The bot edited the card on the server: none.
    const edited = { type: "AdaptiveCard", body: [{ type: "Input.Text", id: "name", value: "Grace" }] };
    assert.equal(inputsFor(kept, edited), null);
    assert.equal(inputsFor(undefined, card), null);
});

test("a bot's replacement card stands until the bot edits the card it replaced", () => {
    const card = { type: "AdaptiveCard", body: [{ type: "TextBlock", text: "Approve?" }] };
    const replaced = { type: "AdaptiveCard", body: [{ type: "TextBlock", text: "Approved" }] };
    const source = sourceKey(card);
    // The message redrawn, its card the same: the replacement.
    assert.equal(freshOverride(replaced, source, JSON.parse(JSON.stringify(card))), replaced);
    // The bot edited its message on the server: the edit, not the old replacement.
    const edited = { type: "AdaptiveCard", body: [{ type: "TextBlock", text: "Expired" }] };
    assert.equal(freshOverride(replaced, source, edited), null);
    // No replacement, or no source noted: none.
    assert.equal(freshOverride(undefined, source, card), null);
    assert.equal(freshOverride(replaced, undefined, card), null);
});
