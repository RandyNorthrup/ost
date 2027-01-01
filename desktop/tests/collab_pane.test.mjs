// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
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

test("Main.qml history, split unread mention counts and hub activity use isChannelId", () => {
    const main = readFileSync(new URL("../qml/Main.qml", import.meta.url), "utf8");
    const nav = main.slice(main.indexOf("function navPlace(e)"), main.indexOf("function navPlace(e)") + 600);
    assert.ok(nav.includes("if (window.isChannelId(e.chatId))"), "navPlace must classify listed legacy channels");
    const unread = main.slice(main.indexOf("unreadChats:"), main.indexOf("unreadChats:") + 450);
    assert.ok(unread.includes("!window.isChannelId(m.thread_id || \"\")"), "unreadChats must exclude listed legacy channels");
    assert.ok(unread.includes("window.isChannelId(m.thread_id || \"\")"), "unreadTeams must include listed legacy channels");
    const hub = main.slice(main.indexOf("id: hubPublisher"), main.indexOf("id: hubPublisher") + 900);
    assert.ok(hub.includes("channel: window.isChannelId(a.thread_id || \"\")"), "hubPublisher activity must classify listed legacy channels");
});
