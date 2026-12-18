// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import { test } from "node:test";
import assert from "node:assert/strict";
import { cardView, freshOverride, imBackHtml, inputsFor, keptInputs, parts, replyChain, sourceKey, withInputs } from "../qml/post_body.mjs";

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

test("an action's data goes back to the bot as it came", () => {
    // A ShowCard's inputs get their answers back; an Action.Submit's or an
    // Action.Execute's data, even one holding a card with the same ids, is
    // left alone (it's what the bot gets).
    const inner = { type: "AdaptiveCard", body: [{ type: "Input.Text", id: "name", value: "" }] };
    const content = {
        type: "AdaptiveCard",
        body: [{ type: "Input.Text", id: "name", value: "" }],
        actions: [
            { type: "Action.ShowCard", card: { type: "AdaptiveCard", body: [{ type: "Input.Text", id: "note", value: "" }] } },
            { type: "Action.Submit", data: { template: inner, name: "kept" } },
            { type: "Action.Execute", verb: "go", data: { card: inner } },
        ],
        selectAction: { type: "Action.Submit", data: { type: "Input.Text", id: "name", value: "kept" } },
    };
    const out = withInputs(content, { name: "Ada", note: "hi" });
    assert.equal(out.body[0].value, "Ada");
    assert.equal(out.actions[0].card.body[0].value, "hi");
    assert.deepEqual(out.actions[1].data, { template: inner, name: "kept" });
    assert.equal(out.actions[1].data.template.body[0].value, "");
    assert.equal(out.actions[2].data.card.body[0].value, "");
    assert.equal(out.selectAction.data.value, "kept");
});

test("a channel post card's imBack mentions its bot", () => {
    assert.equal(imBackHtml("Yes", { mri: "28:bot", app: "81fe", name: "Polly" }),
        '<p><a href="mention-bot:28:bot|81fe">Polly</a>&nbsp;Yes</p>');
    // Without its app id: a plain mention.
    assert.equal(imBackHtml("Yes", { mri: "28:bot", name: "Polly" }), '<p><a href="mention:28:bot">Polly</a>&nbsp;Yes</p>');
    // Text and name escaped, new lines kept.
    assert.equal(imBackHtml("a<b\nc", { mri: "28:bot", app: "x", name: "P&Q" }),
        '<p><a href="mention-bot:28:bot|x">P&amp;Q</a>&nbsp;a&lt;b<br>c</p>');
    // A person's card, or none known: no mention.
    assert.equal(imBackHtml("Yes", { mri: "8:orgid:someone", name: "Someone" }), "<p>Yes</p>");
    assert.equal(imBackHtml("Yes", null), "<p>Yes</p>");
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

// The post-card state rule, one test per row of #496's table: what a post
// card shows and which answers come back.
const ask = { type: "AdaptiveCard", body: [{ type: "Input.Text", id: "why" }], actions: [{ type: "Action.Execute", title: "Send" }] };
const thanks = { type: "AdaptiveCard", body: [{ type: "TextBlock", text: "Thanks" }, { type: "Input.Text", id: "why" }] };
const copy = x => JSON.parse(JSON.stringify(x));

test("row 1, redraw: the answers and any replacement come back", () => {
    const kept = keptInputs({ why: "late" }, ask);
    let v = cardView(copy(ask), undefined, undefined, kept);
    assert.deepEqual(v.values, { why: "late" });
    assert.equal(v.content.body[0].value, "late");
    // with the bot's replacement shown before the redraw
    const k2 = keptInputs({ why: "on it" }, thanks);
    v = cardView(copy(ask), thanks, sourceKey(ask), k2);
    assert.equal(v.source, thanks);
    assert.deepEqual(v.values, { why: "on it" });
});

test("row 2, the bot edits the original on the server: its edit shows, answers and replacement gone", () => {
    const edited = { type: "AdaptiveCard", body: [{ type: "TextBlock", text: "Closed" }, { type: "Input.Text", id: "why", value: "" }] };
    const v = cardView(edited, thanks, sourceKey(ask), keptInputs({ why: "late" }, ask));
    assert.equal(v.source, edited);
    assert.equal(v.values, null);
    assert.equal(v.content.body[1].value, "");
});

test("row 3, a bot replacement (Execute or refresh): the replacement, from its own defaults", () => {
    // answers typed on the original don't carry over
    let v = cardView(ask, thanks, sourceKey(ask), keptInputs({ why: "late" }, ask));
    assert.equal(v.source, thanks);
    assert.equal(v.values, null);
    // a replacement of a replacement: still noted against the original
    const again = { type: "AdaptiveCard", body: [{ type: "TextBlock", text: "Done" }] };
    v = cardView(ask, again, sourceKey(ask), keptInputs({ why: "on it" }, thanks));
    assert.equal(v.source, again);
    assert.equal(v.values, null);
});

test("row 4, an invoke error: the card stays as it was, answers kept", () => {
    // (onCardInvokeDone shows the footer only: no replacement, nothing cleared)
    let v = cardView(ask, undefined, sourceKey(ask), keptInputs({ why: "late" }, ask));
    assert.equal(v.source, ask);
    assert.deepEqual(v.values, { why: "late" });
    // on a replacement: the replacement stays too
    v = cardView(ask, thanks, sourceKey(ask), keptInputs({ why: "on it" }, thanks));
    assert.equal(v.source, thanks);
    assert.deepEqual(v.values, { why: "on it" });
});

test("row 5, the message deleted: no card, nothing restored", () => {
    const deleted = { id: "1", deleted: true, cards: [{ content_type: "application/vnd.microsoft.card.adaptive", content: ask }] };
    assert.deepEqual(parts(deleted), [{ deleted: true }]);
});

test("row 6, the message's card replaced by another card: the new card, from its own defaults", () => {
    // another Adaptive Card at that place: as an edit
    const other = { type: "AdaptiveCard", body: [{ type: "Input.Text", id: "why", placeholder: "Reason" }] };
    const v = cardView(other, thanks, sourceKey(ask), keptInputs({ why: "late" }, ask));
    assert.equal(v.source, other);
    assert.equal(v.values, null);
    // another kind of card: drawn as that kind, no inputs to restore
    const hero = { id: "1", cards: [{ content_type: "application/vnd.microsoft.card.hero", content: { title: "Hi" } }] };
    assert.equal(parts(hero)[0].kind, "hero");
});
