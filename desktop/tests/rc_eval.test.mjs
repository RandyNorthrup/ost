// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// The harness's remote-control js command makes its object from rc_eval.mjs's source and runs
// it once (TASK-0916; desktop/tests/tst_rc_eval.qml runs the object). This keeps HarnessTimers.qml
// on that path: no binding of the expression, one run(), the object destroyed unless the
// expression makes something (TASK-1370).
// `node --test desktop/tests/*.test.mjs`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { source, result, makes } from "../qml/rc_eval.mjs";

test("the js command's object runs the expression once, when it's made, never as a binding", () => {
    const qml = source("(a = 1, a)");
    assert.match(qml, /Component\.onCompleted: \{ try \{ objectName = 'ok:' \+ JSON\.stringify\(\(\(a = 1, a\)\)\) \}/);
    assert.doesNotMatch(qml, /objectName:/);
    assert.deepEqual(result("ok:{\"a\":1}"), { error: false, text: "{\"a\":1}" });
    assert.deepEqual(result("error:ReferenceError: x"), { error: true, text: "ReferenceError: x" });
});

test("the object stays only for an expression that makes something", () => {
    assert.equal(makes("(() => { const v = Qt.createQmlObject('import QtQuick; Item {}', window); return !!v })()"), true);
    assert.equal(makes("Qt.createComponent('PlansPage.qml').createObject(window)"), true);
    assert.equal(makes("plansComponent.createObject(window)"), true);
    assert.equal(makes("window.width"), false);
    assert.equal(makes("banners.add({ id: 'm', title: 'create' })"), false);
});

test("HarnessTimers.qml makes it from that source, reads its result and destroys it, unless it made something", () => {
    const t = readFileSync(new URL("../qml/HarnessTimers.qml", import.meta.url), "utf8");
    assert.match(t, /import "rc_eval\.mjs" as RcEval/);
    assert.match(t, /const o = Qt\.createQmlObject\(RcEval\.source\(arg\), harness, "rc-js"\)\s*\n\s*const r = RcEval\.result\(o\.objectName\)\s*\n\s*if \(!RcEval\.makes\(arg\)\) o\.destroy\(\)/);
    assert.doesNotMatch(t, /objectName: JSON\.stringify\(/);
});
