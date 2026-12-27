// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// A send that can't write to its conversation says why, and its box keeps
// what was typed: a channel window's new post, and files for a chat's Shared
// tab. (A chat's window: tst_compose_send.qml; a thread's reply:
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
        const attach = { busy: false, picked: ["cloud:{}"], get hasFiles() { return this.picked.length > 0; }, lines() { return this.picked; }, clear() { this.picked = []; } };
        const root = { chatId: CHANNEL, chatApi: { sendChatWindowFiles: () => { did.push("send"); return says; } }, toast: () => did.push("toast") };
        root.upload = new Function("root", "again", "lines", run("upload")).bind(null, root, again);
        new Function("root", "attach", "again", run("sendPicked"))(root, attach, again);
        assert.deepEqual(did, want);
        assert.equal(attach.picked.length, left);
    }
});
