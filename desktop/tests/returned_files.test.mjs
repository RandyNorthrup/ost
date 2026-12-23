// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// A message's files that couldn't go, back in its box
// (desktop/qml/returned_files.mjs, TASK-1014). `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { merge, lineFor, only } from "../qml/returned_files.mjs";

const empty = () => ({ files: [], uploaded: {}, reshared: {}, cloud: [] });
const counter = () => { let n = 0; return () => ++n };
const RECORD = { fileName: "report.docx", objectUrl: "https://contoso-my.sharepoint.com/personal/a/Documents/Microsoft Teams Chat Files/report.docx" };
const CLOUD = { name: "plan.xlsx", kind: "xlsx", object_url: "https://contoso.sharepoint.com/sites/x/plan.xlsx", item_id: "01AB" };

test("each kind of line comes back as the box holds it", () => {
    const lines = [
        "/home/u/notes.txt",
        "uploaded:" + JSON.stringify({ path: "/home/u/report.docx", record: RECORD, size: 120, mtime: 1797900000000000000 }),
        "reshare:" + JSON.stringify({ id: "older-1", path: "/home/u/photo.png" }),
        "cloud:" + JSON.stringify(CLOUD),
    ];
    const m = merge(empty(), lines, counter());
    assert.deepEqual(m.files, ["/home/u/notes.txt", "/home/u/report.docx", "/home/u/photo.png"]);
    assert.deepEqual(m.uploaded, { "/home/u/report.docx": { record: RECORD, size: 120, mtime: 1797900000000000000 } });
    assert.deepEqual(m.reshared, { "/home/u/photo.png": { id: "older-1", name: "photo.png" } });
    assert.equal(m.cloud.length, 1);
    assert.equal(m.cloud[0].key, CLOUD.object_url);
    assert.deepEqual(m.cloud[0].file, CLOUD);
    assert.equal(m.cloud[0].seq, 1);
});

test("the next Send sends an uploaded file's record with its size and time (no second upload)", () => {
    const up = { path: "/home/u/report.docx", record: RECORD, size: 120, mtime: 1797900000000000000 };
    const m = merge(empty(), ["uploaded:" + JSON.stringify(up)], counter());
    const line = lineFor("/home/u/report.docx", m.uploaded, m.reshared);
    assert.ok(line.startsWith("uploaded:"), line);
    // (The backend sends the record only if the file is still that size
    // and time: backend_chat_files_back_tests.rs.)
    assert.deepEqual(JSON.parse(line.slice("uploaded:".length)), up);
    // (A file never uploaded goes as its path, a reshared one as before.)
    assert.equal(lineFor("/home/u/new.txt", m.uploaded, m.reshared), "/home/u/new.txt");
    assert.equal(lineFor("/a.png", {}, { "/a.png": { id: "o", name: "a.png" } }), 'reshare:{"id":"o","path":"/a.png"}');
});

test("files come back after what the box holds now, none twice", () => {
    const box = { files: ["/home/u/typed-since.txt", "/home/u/notes.txt"], uploaded: {}, reshared: {}, cloud: [{ key: CLOUD.object_url }] };
    const m = merge(box, ["/home/u/notes.txt", "/home/u/other.txt", "cloud:" + JSON.stringify(CLOUD)], counter());
    assert.deepEqual(m.files, ["/home/u/typed-since.txt", "/home/u/notes.txt", "/home/u/other.txt"]);
    assert.equal(m.cloud.length, 0);
    // (The box's own state isn't changed in place.)
    assert.deepEqual(box.files, ["/home/u/typed-since.txt", "/home/u/notes.txt"]);
});

test("a broken line is left out, nothing else", () => {
    const m = merge(empty(), ["uploaded:{", "uploaded:" + JSON.stringify({ path: "/x" }), "reshare:[]", "cloud:{}", "/ok.txt"], counter());
    assert.deepEqual(m.files, ["/ok.txt"]);
    assert.deepEqual(m.uploaded, {});
    assert.deepEqual(m.cloud, []);
});

test("Conversation takes the files back, once, from either way they come", () => {
    const conv = readFileSync(new URL("../qml/Conversation.qml", import.meta.url), "utf8");
    // In the box showing the chat, after the box claimed the message.
    const handler = conv.slice(conv.indexOf("function onComposeReturned("), conv.indexOf("function onChatsJsonChanged("));
    assert.ok(handler.indexOf("if (!chatBackend.takeReturned(chatId, clipBack)) return") >= 0);
    assert.ok(handler.indexOf("if (!chatBackend.takeReturned(") < handler.indexOf("root.returnToBox(d)"));
    assert.ok(handler.indexOf("root.addReturnedFiles(d.files)") > 0);
    // Kept for the chat when no box showed it: taken as a box arrives.
    const arrive = conv.slice(conv.indexOf("function arriveBox("), conv.indexOf("function addReturnedFiles("));
    assert.ok(arrive.indexOf("chatBackend.takeReturnedFiles(chat)") > 0);
    // What the box sends goes through lineFor (uploaded files as records).
    assert.ok(conv.indexOf("pendingFiles.map(p => ReturnedFiles.lineFor(p, root.uploaded, root.reshared))") > 0);
});

test("a file taken out of the box takes its upload with it: added again, it's uploaded again", () => {
    const m = merge(empty(), ["uploaded:" + JSON.stringify({ path: "/home/u/report.docx", record: RECORD, size: 1, mtime: 2 })], counter());
    // Removed (onPendingFilesChanged keeps only the box's files' entries).
    const after = only(m.uploaded, []);
    assert.deepEqual(after, {});
    // Added again: its path, uploaded at Send.
    assert.equal(lineFor("/home/u/report.docx", after, {}), "/home/u/report.docx");
    // Another chat's box: the record stays with the chat it was kept for
    // (KeptBoxes: leaveBox keeps `uploaded` with that chat's files; the box
    // left empty keeps none).
    const conv = readFileSync(new URL("../qml/Conversation.qml", import.meta.url), "utf8");
    assert.ok(conv.indexOf("keptCopies: root.keptCopies, uploaded: root.uploaded }") > 0);
    assert.ok(conv.indexOf("uploaded = ReturnedFiles.only(uploaded, pendingFiles)") > 0);
    assert.ok(conv.indexOf("root.uploaded = k.uploaded || ({})") > 0);
});
