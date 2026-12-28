// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// A chat's own window as Main.qml opens and closes it (TASK-1112): the
// chat's unsent message goes into it and back (WindowBoxes, whose own rules
// are in tst_chat_draft_one_box.qml), and a draft left in a closed window
// opens that window from Drafts. The tests run Main.qml's own code (taken
// from the file) against a stand-in window. `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import * as DraftKeys from "../qml/draft_keys.mjs";

const MAIN = readFileSync(new URL("../qml/Main.qml", import.meta.url), "utf8");
const CHAT = "19:a_b@unq.gbl.spaces";

// The code between `head` (with its opening brace) and the line `end`.
function block(head, end) {
    const at = MAIN.indexOf(head);
    assert.ok(at >= 0, `${head} not found`);
    return MAIN.slice(at + head.length, MAIN.indexOf(end, at));
}
const OPEN = block("    function openChatWindow(chatId, name, photoId, presence, attendance) {", "\n    }\n");
const DRAFT = block("        onOpenDraft: (id, name) => {", "\n        }\n");

// Main.qml's window: what it did, in order.
function mainWindow() {
    const did = [];
    const signals = () => {
        const on = [];
        return { connect: f => on.push(f), emit: () => on.forEach(f => f()) };
    };
    const w = { chatWindows: {} };
    const made = {
        createObject: (_, p) => {
            did.push(["made", p.chatId]);
            const v = { conversation: { of: p.chatId } };
            for (const s of ["startCall", "startVideoCall", "shareScreen", "reportConcern", "closing", "leaving"]) v[s] = signals();
            for (const f of ["show", "raise", "requestActivate", "showAttendance", "destroy"]) v[f] = () => did.push([f]);
            return v;
        }
    };
    const boxes = {
        opening: chat => (did.push(["opening", chat]), { files: ["/tmp/a"] }),
        opened: (view, box) => did.push(["opened", view.of, box]),
        closing: view => did.push(["closing", view.of])
    };
    const open = new Function("window", "chatWindowComponent", "windowBoxes", "chatId", "name", "photoId", "presence", "attendance", OPEN);
    w.openChatWindow = (...a) => open(w, made, boxes, ...a);
    return { w, did };
}

test("the chat's message goes into its window as that opens, and back as it closes", () => {
    const { w, did } = mainWindow();
    const view = w.openChatWindow(CHAT, "Ay", "", "", false);
    assert.deepEqual(did, [["opening", CHAT], ["made", CHAT], ["opened", CHAT, { files: ["/tmp/a"] }], ["show"]]);
    did.length = 0;
    // Open already: brought forward, and what is in it stays.
    assert.equal(w.openChatWindow(CHAT, "Ay", "", "", false), view);
    assert.deepEqual(did, [["raise"], ["requestActivate"]]);
    did.length = 0;
    view.leaving.emit();
    view.closing.emit();
    assert.deepEqual(did, [["closing", CHAT], ["destroy"]]);
    assert.deepEqual(w.chatWindows, {});
});

test("a report's window, whose box isn't shown, takes no message", () => {
    const { w, did } = mainWindow();
    w.openChatWindow(CHAT, "Ay", "", "", true);
    assert.deepEqual(did, [["made", CHAT], ["opened", CHAT, null], ["show"]]);
});

test("a draft left in a chat's own window opens that window, any other its chat", () => {
    const run = id => {
        const did = [];
        const list = { draftsOpen: true };
        const w = { openChatWindow: (...a) => did.push(["window", ...a]), openTeamsLink: l => did.push(["link", l]) };
        const store = { byId: { [CHAT]: { peerMri: "8:orgid:a", presence: "Busy" } } };
        const backends = { chat: { selectChat: (...a) => did.push(["chat", ...a]) } };
        new Function("window", "chatList", "chatStore", "Backends", "DraftKeys", "id", "name", DRAFT)(w, list, store, backends, DraftKeys, id, "Ay");
        return [did, list.draftsOpen];
    };
    assert.deepEqual(run(DraftKeys.windowKey(CHAT)), [[["window", CHAT, "Ay", "8:orgid:a", "Busy"]], true]);
    assert.deepEqual(run(DraftKeys.windowKey("19:c@thread.v2")), [[["window", "19:c@thread.v2", "Ay", "", ""]], true]);
    assert.deepEqual(run(CHAT), [[["chat", CHAT, "Ay"]], false]);
    const reply = "19:ch@thread.tacv2;messageid=1797900000001";
    assert.deepEqual(run(reply), [[["link", DraftKeys.openLink(reply)]], false]);
});

test("the chat list marks a chat whose draft is in its own window", () => {
    // (Main's list and the Chat app window's.)
    const APP = readFileSync(new URL("../qml/CoreAppWindow.qml", import.meta.url), "utf8");
    for (const src of [MAIN, APP]) {
        const ids = /draftIds: \((.*?)\.draftsJson \?.*?\)(\.map\(.*\))\n/.exec(src);
        assert.ok(ids, "draftIds not found");
        const list = new Function("rows", `return rows${ids[2]}`);
        assert.deepEqual(list([{ id: DraftKeys.windowKey(CHAT), chat: CHAT, window: true }, { id: CHAT }]), [CHAT, CHAT]);
    }
});
