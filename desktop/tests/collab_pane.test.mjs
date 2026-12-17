// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import { test } from "node:test";
import assert from "node:assert/strict";
import { isChannelConversation, paneForConversation } from "../qml/collab_pane.mjs";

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
