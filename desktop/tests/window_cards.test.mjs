// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Settings > General's window cards by ECS flags, as Teams 26334's General
// page picks them (desktop/qml/window_cards.mjs, TASK-0675):
// `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFlags, windowCards, flagValue, windowPopout, windowSave } from "../qml/window_cards.mjs";

const ecs = (o) => (area, key) => (o[area + "." + key] === undefined ? "" : JSON.stringify(o[area + "." + key]));

test("unset flags take Teams 26334's prod defaults: only Starting chats, and they're named", () => {
    const f = readFlags(ecs({}));
    assert.deepEqual(f.values, { consolidated: false, content: false, pages: false, chats: true, composeByPolicy: false });
    assert.deepEqual(f.unset, ["consolidated", "content", "pages", "chats", "composeByPolicy"]);
    assert.deepEqual(windowCards(f), { consolidated: false, rows: ["chats"] });
});

test("the consolidated card with its rows by their flags", () => {
    const f = readFlags(ecs({ "core.enableConsolidatedWindowModeSetting": true, "core.enableWindowModeLayout": true }));
    assert.deepEqual(windowCards(f), { consolidated: true, rows: ["content", "chats"] });
    assert.deepEqual(f.unset, ["pages", "chats", "composeByPolicy"]);
    const all = readFlags(ecs({ "core.enableConsolidatedWindowModeSetting": true, "core.enableWindowModeLayout": true, "core.enableFCMWindowModeSetting": true }));
    assert.deepEqual(windowCards(all), { consolidated: true, rows: ["content", "pages", "chats"] });
});

test("without the consolidated flag a card each, in Teams' order", () => {
    const f = readFlags(ecs({ "core.enableWindowModeLayout": true, "core.enableFCMWindowModeSetting": true, "chat.enableNewChatPopOut": false }));
    assert.deepEqual(windowCards(f), { consolidated: false, rows: ["content", "pages"] });
    assert.deepEqual(f.unset, ["consolidated", "composeByPolicy"]);
});

test("Starting chats goes when chat is off by policy (enableComposeDisabledBasedOnPolicy), and stays when unknown", () => {
    const off = readFlags(ecs({ "messaging.enableComposeDisabledBasedOnPolicy": true, "messaging.allowUserChat": false }));
    assert.equal(off.chatPolicy, "Disabled");
    assert.deepEqual(windowCards(off).rows, []);
    assert.deepEqual(windowCards(readFlags(ecs({ "messaging.enableComposeDisabledBasedOnPolicy": true }))).rows, ["chats"]);
    assert.deepEqual(windowCards(readFlags(ecs({ "messaging.allowUserChat": false }))).rows, ["chats"]);
    // A consolidated card with no row is none.
    const none = readFlags(ecs({ "core.enableConsolidatedWindowModeSetting": true, "chat.enableNewChatPopOut": false }));
    assert.deepEqual(windowCards(none), { consolidated: false, rows: [] });
});

test("ECS answers read as Teams reads them", () => {
    assert.equal(flagValue(""), null);
    assert.equal(flagValue("true"), true);
    assert.equal(flagValue("false"), false);
    assert.equal(flagValue('"true"'), true);
    assert.equal(flagValue("1"), true);
    assert.equal(flagValue("0"), false);
});

test("each window choice's store: read and saved where Teams keeps it", () => {
    const local = { openContentIn: "" };
    const get = (n) => local[n] ?? "";
    assert.equal(windowPopout("content", get, {}), false);
    assert.equal(windowPopout("pages", get, {}), false);
    assert.equal(windowPopout("chats", get, {}), false);
    assert.deepEqual(windowSave("content", true), ["setSetting", "openContentIn", "popout"]);
    assert.deepEqual(windowSave("content", false), ["setSetting", "openContentIn", "main"]);
    assert.deepEqual(windowSave("pages", true), ["changeSetting", "prop", "userPersonalSettings", '{"messagingSettings":{"shouldOpenFCMInNewWindow":true}}']);
    assert.deepEqual(windowSave("chats", false), ["changeSetting", "prop", "userPersonalSettings", '{"messagingSettings":{"alwaysPopOutNewChat":false}}']);
    local.openContentIn = "popout";
    const props = { userPersonalSettings: { messagingSettings: { shouldOpenFCMInNewWindow: true, alwaysPopOutNewChat: "true" } } };
    assert.equal(windowPopout("content", get, props), true);
    assert.equal(windowPopout("pages", get, props), true);
    // (Only a real true: Teams' own check.)
    assert.equal(windowPopout("chats", get, props), false);
});
