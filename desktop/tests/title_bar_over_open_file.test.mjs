// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// What Main.qml does so that the search suggestions show over an open file,
// a picture or a call that failed, and what they open can be seen
// (TASK-1244); tst_title_bar_over_open_file.qml tests the title bar itself.
// `node --test desktop/tests/title_bar_over_open_file.test.mjs`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const read = name => readFileSync(new URL("../qml/" + name, import.meta.url), "utf8");
const MAIN = read("Main.qml");
/// The object with this id in Main.qml: its lines up to the next object.
function object(id) {
    const m = new RegExp(`\\n    (\\w+) \\{\\n        id: ${id}\\n([\\s\\S]*?)\\n    \\}\\n`).exec(MAIN);
    assert.ok(m, id);
    return m[2];
}
const z = body => Number(/^ {8}z: (\d+)$/m.exec(body)?.[1]);

test("the title bar's z is its own, over what covers the views while it suggests", () => {
    assert.doesNotMatch(object("titleBar"), /^ {8}z:/m);
    const own = /^ {4}z: suggestions\.visible \? (\d+) : (\d+)$/m.exec(read("TitleBar.qml"));
    assert.ok(own);
    for (const id of ["fileViewer", "imageLightbox", "callFailedPane"]) {
        const over = z(object(id));
        assert.ok(Number(own[1]) > over && over > Number(own[2]), `${id}: z ${over}`);
    }
});

test("what is opened from the box closes all three, and so does Office showing a file", () => {
    assert.match(MAIN, /\n {4}function uncover\(\) \{ fileViewer\.close\(\); imageLightbox\.close\(\); callFailedPane\.visible = false \}\n/);
    assert.match(object("titleBar"), /^ {8}onOpening: window\.uncover\(\)$/m);
    const office = /function onAppHostReply\(id, json\) \{\n([\s\S]*?)\n {8}\}\n/.exec(MAIN);
    assert.ok(office);
    // (After the error's return: a file that didn't open closes nothing.)
    assert.match(office[1], /if \(r\.error\) \{[^\n]*return \}\n\s*window\.uncover\(\)\n/);
});
