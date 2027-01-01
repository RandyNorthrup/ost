// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// A notification's conversation in a window of its own (Settings ▸ General ▸
// Opening content: New window): a channel in a channel's window, not in a
// chat's, which can't load it nor send to it. The tests run Main.qml's own
// functions (their source, taken from the file) against a stand-in window.
// `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import * as CollabPane from "../qml/collab_pane.mjs";

const MAIN = readFileSync(new URL("../qml/Main.qml", import.meta.url), "utf8");

// `name`'s body in `src`, one line or more.
function body(src, name) {
    const at = src.indexOf(`    function ${name}(`);
    assert.ok(at >= 0, `${name} not found`);
    const open = src.indexOf("{", at) + 1;
    const line = src.indexOf("\n", at);
    return src[line - 1] === "}" ? src.slice(open, line - 1) : src.slice(open, src.indexOf("\n    }\n", at));
}

// Main.qml's window with its teams list's channels (`listed`), and what it
// opened.
function mainWindow(listed) {
    const did = [];
    const w = {};
    const chatList = { channelById: id => (listed.includes(id) ? { channel: { id } } : null) };
    const chatBackend = { selectChat: (id, name) => did.push(["main", id, name]) };
    w.openChannelWindow = id => (listed.includes(id) ? (did.push(["channel", id]), { id }) : null);
    w.openChatWindow = (id, name) => (did.push(["chat", id, name]), { id });
    for (const f of ["showChatView", "show", "raise", "requestActivate"]) w[f] = () => did.push([f]);
    const names = ["window", "chatList", "chatBackend", "CollabPane", "openChannelWindow", "openChatWindow", "isChannelId"];
    const make = (args, name) => new Function(...names, ...args, body(MAIN, name))
        .bind(null, w, chatList, chatBackend, CollabPane, w.openChannelWindow, w.openChatWindow, id => w.isChannelId(id));
    w.isChannelId = make(["id"], "isChannelId");
    w.openConversationWindow = make(["id", "name"], "openConversationWindow");
    // The backend asks for the window of a notification's conversation.
    const asked = /function onOpenChatWindowRequested\(id, name\) \{(.*?)\} \}\n/.exec(MAIN);
    assert.ok(asked, "onOpenChatWindowRequested not found");
    if (MAIN.includes("    function openNotifiedInWindow(")) w.openNotifiedInWindow = make(["thread", "name"], "openNotifiedInWindow");
    return { notified: new Function("window", "id", "name", asked[1]).bind(null, w), did };
}

const CHANNEL = "19:c@thread.tacv2", LEGACY = "19:old@thread.skype", GROUP = "19:group@thread.skype", CHAT = "19:g@thread.v2";

test("a channel's notification opens the channel's window, a chat's the chat's", () => {
    for (const [id, want] of [[CHANNEL, "channel"], [LEGACY, "channel"], [GROUP, "chat"], [CHAT, "chat"]]) {
        const { notified, did } = mainWindow([CHANNEL, LEGACY]);
        notified(id, "Name");
        assert.deepEqual(did.map(d => d[0]), [want], id);
        assert.equal(did[0][1], id);
    }
});

test("a channel whose team isn't listed yet shows in the main window", () => {
    const { notified, did } = mainWindow([]);
    notified(CHANNEL, "Team > General");
    assert.deepEqual(did, [["showChatView"], ["main", CHANNEL, "Team > General"], ["show"], ["raise"], ["requestActivate"]]);
});

test("a thread that names its post opens its channel", () => {
    for (const listed of [[CHANNEL], []]) {
        const { notified, did } = mainWindow(listed);
        notified(CHANNEL + ";messageid=1797900000001", "Name");
        assert.deepEqual(did.find(d => d.length > 1).slice(0, 2), [listed.length ? "channel" : "main", CHANNEL]);
        assert.ok(!did.some(d => d[0] === "chat"));
    }
});

test("the call window's chat in a window of its own is a channel's for a channel", () => {
    assert.ok(MAIN.includes("onPopoutChat: (id, name) => window.openConversationWindow(id, name)"));
});
