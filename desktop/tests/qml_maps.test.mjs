// A QML map written in place must not start as an object literal
// (TASK-0518), with Node's own test runner: `node --test desktop/tests/`.
//
// qmlcachegen compiles a `property var x: ({})` initializer to a
// QVariantMap, and Qt 6.10 hands that to JavaScript as a
// VariantAssociationObject: every read copies the map and every write
// writes it all back. Conversation's message rows, kept that way, crashed
// OST in QV4::Object::insertMember. Maps written in place start as
// `Object.create(null)` (or are a `Map`, as the rows are now: keys that
// come and go by the hundred crashed V4 in a plain object too).
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";

const DIR = new URL("../qml/", import.meta.url);

// `x[k] = v`, `obj.x[k] = v` or `delete (obj.)x[k]`, x a property name.
function writtenInPlace(source, name) {
    const esc = name.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
    const index = "\\[(?:[^\\[\\]\\n]|\\[[^\\]\\n]*\\])+\\]";
    const write = new RegExp(`(^|[^\\w$])(\\w+\\.)?${esc}${index}\\s*=(?!=)`, "m");
    const del = new RegExp(`delete\\s+(\\w+\\.)?${esc}\\[`, "m");
    return write.test(source) || del.test(source);
}

// CallWindow.qml is being reworked by the call work in flight (its
// tileBackgrounds and barItems still start as `({})`): it follows once that
// lands.
const LATER = new Set(["CallWindow.qml"]);

test("maps written in place don't start as an object literal", () => {
    const bad = [];
    for (const file of readdirSync(DIR).filter((f) => f.endsWith(".qml") && !LATER.has(f))) {
        const source = readFileSync(new URL(file, DIR), "utf8");
        for (const m of source.matchAll(/property var (\w+): *\(\{\}\)/g)) {
            // A function's own variable of the same name isn't the property.
            const shadowed = new RegExp(`(?<!property\\s)(const|let|var)\\s+${m[1]}\\b`).test(source);
            if (!shadowed && writtenInPlace(source, m[1])) bad.push(`${file}: ${m[1]}`);
        }
    }
    assert.deepEqual(bad, [], "start these with Object.create(null)");
});

test("the check finds the pattern", () => {
    assert.ok(writtenInPlace("rowStore[k] = v", "rowStore"));
    assert.ok(writtenInPlace("root.rowStore[keys[i]] = next[i]", "rowStore"));
    assert.ok(writtenInPlace("delete root.rowStore[k]", "rowStore"));
    assert.ok(!writtenInPlace("if (rowStore[k] === v) x = 1", "rowStore"));
    assert.ok(!writtenInPlace("rowStore = Object.assign({}, rowStore)", "rowStore"));
});
