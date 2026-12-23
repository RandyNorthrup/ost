// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Drafts' keys (desktop/qml/draft_keys.mjs, TASK-1014): a channel reply's
// draft is listed under Channels and opens its post in its channel.
// `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { replyOf, inChannel, openLink } from "../qml/draft_keys.mjs";

const CHANNEL = "19:ch@thread.tacv2";
const REPLY = CHANNEL + ";messageid=1797900000001";

test("a reply's draft key is its channel and post; others aren't", () => {
    assert.deepEqual(replyOf(REPLY), { channel: CHANNEL, post: "1797900000001" });
    assert.equal(replyOf(CHANNEL), null);
    assert.equal(replyOf("19:a_b@unq.gbl.spaces"), null);
    assert.equal(replyOf(";messageid=1"), null);
    assert.equal(replyOf(CHANNEL + ";messageid="), null);
});

test("Drafts lists a reply's draft under Channels", () => {
    assert.equal(inChannel(REPLY), true);
    assert.equal(inChannel(CHANNEL), true);
    assert.equal(inChannel("19:a_b@unq.gbl.spaces"), false);
    assert.equal(inChannel("19:meeting_x@thread.v2"), false);
});

test("a reply's draft opens its post in its channel, a chat's as its chat", () => {
    assert.deepEqual(JSON.parse(openLink(REPLY)), { kind: "message", thread: CHANNEL, message: "1797900000001", parent: "1797900000001" });
    assert.equal(openLink(CHANNEL), "");
    assert.equal(openLink("19:a_b@unq.gbl.spaces"), "");
});

test("Drafts and Main go by them", () => {
    const drafts = readFileSync(new URL("../qml/DraftsView.qml", import.meta.url), "utf8");
    assert.ok(drafts.indexOf('(chip === "channels") === DraftKeys.inChannel(d.id)') > 0);
    const main = readFileSync(new URL("../qml/Main.qml", import.meta.url), "utf8");
    const open = main.slice(main.indexOf("onOpenDraft: (id, name) => {"));
    assert.ok(open.indexOf("const link = DraftKeys.openLink(id)") > 0);
    assert.ok(open.indexOf("if (link) window.openTeamsLink(link)") > 0);
    assert.ok(open.indexOf("else chatBackend.selectChat(id, name)") > 0);
    // The link opens the thread where its box keeps the reply's draft.
    const jump = main.slice(main.indexOf("function onMessagesJsonChanged()"));
    assert.ok(jump.indexOf("threadsPane.openThread(j.parent)") > 0);
});
