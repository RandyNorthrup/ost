// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// A send that can't write to its conversation says why, and its box keeps
// what was typed: a channel window's new post, files for a chat's Shared
// tab and Discover's reply. A reply nobody typed (a card's button, a
// suggested action) says it in a toast. (A chat's window: tst_compose_send.qml; a thread's reply:
// tst_compose_box_refusal.qml.) The tests run the views' own functions
// (their source, taken from the files) against stand-ins. `node --test
// desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const qml = name => readFileSync(new URL("../qml/" + name, import.meta.url), "utf8");
const CHANNEL = "19:c@thread.tacv2", LEGACY = "19:old@thread.skype";

// ChannelWindow's Send, with what its backend answers.
function channelPost(says, clip) {
    const src = qml("ChannelWindow.qml");
    const at = src.indexOf("        onSubmit: {\n");
    const run = new Function("compose", "win", "Backends", src.slice(src.indexOf("{", at) + 1, src.indexOf("\n        }\n", at)));
    const calls = [], rec = name => (...a) => { calls.push([name, ...a]); return says; };
    const compose = { videoClip: clip, quote: { preview: "q" }, text: "my post", banner: "", fields: "{}",
        postFields() { return "{\"subject\":\"s\"}"; }, mediaInUse() { return []; }, formattedText() { return `<p>${this.text}</p>`; },
        plainText() { return this.text; }, clear() { this.text = ""; }, resetPost() { this.fields = ""; }, showBanner(t) { this.banner = t; } };
    const win = { channelId: LEGACY, posting: true };
    run(compose, win, { chat: { setNextPost: rec("setNextPost"), sendChannelPost: rec("sendChannelPost"), sendChannelClipPost: rec("sendChannelClipPost") } });
    return { compose, win, calls };
}

test("a channel window's post whose send says no stays in its box", () => {
    const clip = { id: "c1", url: "https://x/c1", duration: 3, width: 6, height: 3 };
    for (const c of [null, clip]) {
        const { compose, win, calls } = channelPost("This wasn't sent.", c);
        assert.deepEqual([compose.text, compose.videoClip, compose.fields, compose.quote, win.posting, compose.banner],
            ["my post", c, "{}", { preview: "q" }, true, "This wasn't sent."]);
        // (Its post fields go with no later post.)
        assert.deepEqual(calls.at(-1), ["setNextPost", ""]);
    }
    for (const c of [null, clip]) {
        const { compose, win } = channelPost("", c);
        assert.deepEqual([compose.text, compose.videoClip, compose.quote, win.posting, compose.banner], ["", null, null, false, ""]);
    }
});

test("files for a chat's Shared tab that can't go say why and stay picked", () => {
    const src = qml("ChatSharedTab.qml");
    const run = name => {
        const at = src.indexOf(`    function ${name}(`);
        assert.ok(at >= 0, `${name} not found`);
        return src.slice(src.indexOf("{", at) + 1, src.indexOf("\n    }\n", at));
    };
    for (const [says, want, left] of [["This wasn't sent.", ["send", "toast"], 1], ["", ["send", "again"], 0]]) {
        const did = [], again = { restart: () => did.push("again") };
        const attach = { pending: [{ file: {} }], lines() { return this.pending.map(c => "cloud:" + JSON.stringify(c.file)); }, clear() { this.pending = []; } };
        const root = { chatId: CHANNEL, chatApi: { sendChatWindowFiles: () => { did.push("send"); return says; } }, toast: () => did.push("toast") };
        root.upload = new Function("root", "again", "lines", "chat", run("upload")).bind(null, root, again);
        new Function("root", "attach", "again", run("sendPicked"))(root, attach, again);
        assert.deepEqual(did, want);
        assert.equal(attach.pending.length, left);
    }
});

test("Discover's reply that can't go says why and stays in its box", () => {
    const src = qml("DiscoverView.qml");
    const at = src.indexOf("                            function submit() {\n");
    assert.ok(at >= 0, "submit not found");
    const body = src.slice(src.indexOf("{", at) + 1, src.indexOf("\n                            }\n", at));
    const run = new Function("box", "card", "Backends", "replyHoverArea", `with (box) {${body}}`);
    for (const [says, text, open, toasts] of [["This wasn't sent.", "my reply", true, [["This wasn't sent.", "error"]]], ["", "", false, []]]) {
        const shown = [], sent = [];
        const box = { text: "my reply", get length() { return this.text.length; }, getText(from, to) { return this.text.slice(from, to); } };
        const card = { th: { esc: t => t }, item: { channel_id: LEGACY, post_id: "17" }, quote: null, replying: true };
        const chat = { setNextUrlPreview() {}, setNextAppCard() {}, setNextLoop() {}, sendRefusal: () => "", sendThreadReply: (...a) => { sent.push(a); return says; } };
        run(box, card, { chat, core: { showToast: (...a) => shown.push(a) } }, { forceActiveFocus() {} });
        assert.deepEqual(sent, [[LEGACY, "17", "<p>my reply</p>", "[]", "", false]]);
        assert.deepEqual([box.text, card.replying, shown], [text, open, toasts]);
    }
});

test("a card's button and a suggested action whose reply can't go say why", () => {
    const cards = qml("BotCardActions.qml"), main = qml("Main.qml");
    const part = (src, head) => {
        const at = src.indexOf(head);
        assert.ok(at >= 0, `${head} not found`);
        return src.slice(src.indexOf("{\n", at) + 1, src.indexOf("\n    }\n", at));
    };
    for (const [says, want] of [["This wasn't sent.", [["This wasn't sent.", "error"]]], ["", []]]) {
        const sent = [], shown = [];
        const chat = { composeTooLarge: () => false, setNextUrlPreview() {}, setNextAppCard() {}, setNextLoop() {}, sendThreadReply: (...a) => { sent.push(a); return says; } };
        const app = { showToast: (...a) => shown.push(a) };
        const root = { threadId: LEGACY, chatApi: chat, appApi: app, send: () => assert.fail("not a chat's message") };
        new Function("root", "threadId", "Body", "text", "postId", "m", part(cards, "    function imBack("))(root, LEGACY, { imBackHtml: t => `<p>${t}</p>` }, "yes", "17", null);
        assert.deepEqual([sent, shown], [[[LEGACY, "17", "<p>yes</p>", "[]", "", false]], want]);
        sent.length = shown.length = 0;
        new Function("chatBackend", "backend", "channel", "root", "html", part(main, "    function replyInThread("))(chat, app, LEGACY, "17", "<p>yes</p>");
        assert.deepEqual([sent, shown], [[[LEGACY, "17", "<p>yes</p>", "[]", "", false]], want]);
    }
    // Main sends a thread's reply through that one function only.
    assert.equal(main.split("chatBackend.sendThreadReply(").length, 2);
});
