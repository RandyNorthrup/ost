// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Every QML Text/Label that shows non-literal text says how to render it, and
// rich text only where it was reviewed (desktop/tests/qml_text_format.mjs,
// TASK-0459, security review H-05: a typed "<img src=...>" in a message must
// never load). `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { mkdtempSync, writeFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { lintDir, isLiteral, describe, bindingId } from "./qml_text_format.mjs";

test("the app's QML: no Text guesses its format, every rich binding was reviewed", () => {
    const { findings, stale } = lintDir(new URL("../qml", import.meta.url).pathname);
    assert.deepEqual(findings.map(describe), []);
    assert.deepEqual(stale, []);
});

// Lints a folder made of the given files.
function lint(files, allow = new Map()) {
    const dir = mkdtempSync(join(tmpdir(), "qml-text-format-"));
    try {
        for (const [name, src] of Object.entries(files)) writeFileSync(join(dir, name), src);
        return lintDir(dir, allow);
    } finally {
        rmSync(dir, { recursive: true, force: true });
    }
}

test("a Text bound to a model field without textFormat is a finding", () => {
    const { findings } = lint({
        "A.qml": `import QtQuick
Item {
    Text { text: model.preview }
    Label {
        // a comment with text: in it
        text: chat.name || ""
    }
}
`,
    });
    assert.deepEqual(findings.map((f) => [f.line, f.kind]), [[3, "no-format"], [6, "no-format"]]);
});

test("literals, translations and PlainText pass", () => {
    const { findings } = lint({
        "A.qml": `import QtQuick
Item {
    Text { text: "Hello" }
    Text { text: qsTr("Hello") }
    Text { text: busy ? qsTr("Loading...") : qsTr("Done") }
    Text { text: qsTr("a") + " · " + qsTr("b") } // a comment: "x" + y
    Text { textFormat: Text.PlainText; text: model.preview }
    Text {
        text: model.preview
        textFormat: Text.PlainText
    }
}
`,
    });
    assert.deepEqual(findings, []);
});

test("a rich format with non-literal text needs an allowlist entry", () => {
    const src = `import QtQuick
Item {
    Text { textFormat: Text.StyledText; text: "<b>" + theme.esc(name) + "</b>" }
    Text { textFormat: Text.RichText; text: "<i>" + qsTr("Fixed") + "</i>" }
}
`;
    const { findings } = lint({ "A.qml": src });
    assert.equal(findings.length, 1);
    assert.equal(findings[0].kind, "rich-unlisted");
    assert.equal(findings[0].line, 3);
    const key = bindingId("A.qml", findings[0].text);
    assert.equal(key, "A.qml#" + findings[0].id);
    const allowed = lint({ "A.qml": src }, new Map([[key, {}]]));
    assert.deepEqual(allowed.findings, []);
    assert.deepEqual(allowed.stale, []);
    // An entry whose binding is gone is reported.
    const gone = lint({ "A.qml": "import QtQuick\nItem {}\n" }, new Map([[key, {}]]));
    assert.deepEqual(gone.stale, [key]);
});

test("a Text whose text a wrapper forwards by alias needs a textFormat (Q25)", () => {
    const { findings } = lint({
        "A.qml": `import QtQuick
Item {
    component Row: Item {
        property alias text: inner.text
        Text { id: inner; font.pixelSize: 12 }
    }
    component Safe: Item {
        property alias text: plain.text
        Text { id: plain; textFormat: Text.PlainText }
    }
    component Field: Item {
        property alias text: edit.text
        TextEdit { id: edit }
    }
    Row { text: model.location }
}
`,
    });
    assert.deepEqual(findings.map((f) => [f.line, f.text]), [[5, "alias of inner.text"]]);
});

test("components built on Text: their own textFormat covers their instances", () => {
    const { findings } = lint({
        "Plain.qml": "import QtQuick\nText {\n    textFormat: Text.PlainText\n}\n",
        "Bare.qml": "import QtQuick\nText {\n    font.pixelSize: 12\n}\n",
        "A.qml": `import QtQuick
Item {
    component Caption: Text { textFormat: Text.PlainText }
    component Heading: Text { font.bold: true }
    Plain { text: model.name }
    Bare { text: model.name }
    Caption { text: model.name }
    Heading { text: model.name }
}
`,
    });
    assert.deepEqual(findings.map((f) => f.line), [6, 8]);
});

test("TextEdit is plain unless told otherwise, so only its rich formats count", () => {
    const { findings } = lint({
        "A.qml": `import QtQuick
Item {
    TextEdit { text: model.text }
    TextEdit { textFormat: TextEdit.RichText; text: model.html }
}
`,
    });
    assert.deepEqual(findings.map((f) => [f.line, f.kind]), [[4, "rich-unlisted"]]);
});

test("strings, regex literals and nested objects don't confuse the parser", () => {
    const { findings } = lint({
        "A.qml": `import QtQuick
Item {
    property string a: "Text { text: x }"
    function f(s) { return s.replace(/[{}"]/g, "") }
    Rectangle {
        Text {
            id: t
            text: f(model.x)
                + " (" + model.y + ")"
            Text { text: "inner" }
        }
    }
}
`,
    });
    assert.deepEqual(findings.map((f) => [f.line, f.kind]), [[8, "no-format"]]);
});

test("isLiteral: only string literals and their translations", () => {
    assert.ok(isLiteral('"x"'));
    assert.ok(isLiteral("qsTr('a \\'b\\'')"));
    assert.ok(isLiteral('qsTr("x", "ctx")'));
    assert.ok(isLiteral('a.b && c ? qsTr("x") : (d ? "y" : "z")'));
    assert.ok(isLiteral("42"));
    assert.ok(!isLiteral("name"));
    assert.ok(!isLiteral('qsTr("Hi %1").arg(name)'));
    assert.ok(!isLiteral('cond ? qsTr("x") : name'));
    assert.ok(!isLiteral('"<b>" + name + "</b>"'));
    assert.ok(!isLiteral('{ return "x" }'));
});
