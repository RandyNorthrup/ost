// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import { test } from "node:test";
import assert from "node:assert/strict";
import { isChannelConversation, isChannelIn, paneForConversation } from "../qml/collab_pane.mjs";

test("a listed legacy channel opens in Teams, not Chats", () => {
    assert.equal(paneForConversation("19:listed@thread.skype", true), "teams");
    assert.equal(isChannelConversation("19:listed@thread.skype", true), true);
    assert.equal(isChannelConversation("19:unknown@thread.skype", false), false);
    assert.equal(paneForConversation("19:unknown@thread.skype", false), "chats");
});

test("modern channels still open in Teams and ordinary chats stay in Chats", () => {
    assert.equal(paneForConversation("19:channel@thread.tacv2", false), "teams");
    assert.equal(paneForConversation("19:chat@thread.v2", false), "chats");
    assert.equal(paneForConversation("19:chat@thread.v2", true), "chats");
});

test("the teams list tells a legacy channel from a group chat", () => {
    const teams = JSON.stringify([{ channels: [{ id: "19:listed@thread.skype" }] }]);
    assert.equal(isChannelIn("19:listed@thread.skype", teams), true);
    assert.equal(isChannelIn("19:group@thread.skype", teams), false);
    assert.equal(isChannelIn("19:modern@thread.tacv2", ""), true);
    assert.equal(isChannelIn("19:chat@thread.v2", teams), false);
    assert.equal(isChannelIn("19:listed@thread.skype", "not json"), false);
});
