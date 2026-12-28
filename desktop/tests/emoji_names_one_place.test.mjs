// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// QML asks for a reaction's name in one place, EmojiNames.nameOf, which is
// asked again when Teams' names arrive (TASK-1385). A text that asks the
// backend itself keeps the bare id ("yes") for as long as it lives.

import { test } from "node:test";
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

const qml = join(import.meta.dirname, "..", "qml");
const files = readdirSync(qml).filter(f => f.endsWith(".qml"));
const asks = f => readFileSync(join(qml, f), "utf8").split("\n")
    .map((line, i) => [f + ":" + (i + 1), line])
    .filter(([, line]) => /\bemoticonName\s*\(/.test(line))
    .map(([at]) => at);

test("only EmojiNames.qml asks the backend for a reaction's name", () => {
    assert.ok(files.length > 100, "the QML files are found");
    assert.equal(asks("EmojiNames.qml").length, 1, "EmojiNames.nameOf asks it");
    assert.deepEqual(files.filter(f => f !== "EmojiNames.qml").flatMap(asks), [],
        "use EmojiNames.nameOf(key): a text is read again when the names arrive");
});
