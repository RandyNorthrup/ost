// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// SignIn.qml's navigation rule (desktop/qml/sign_in_nav.mjs, TASK-0464).
// `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { navigation } from "../qml/sign_in_nav.mjs";

const RETURN = "https://teams.cloud.microsoft/v2/authv2";
const isReturn = (u) => u.startsWith(RETURN);

function run(url, mainFrame) {
    const answered = [];
    const answer = (u) => {
        answered.push(u);
        return isReturn(u);
    };
    return { result: navigation(url, mainFrame, isReturn, answer), answered };
}

test("the page's own navigation to the return address answers the sign-in", () => {
    const { result, answered } = run(`${RETURN}#code=x&state=y`, true);
    assert.equal(result, "reject");
    assert.deepEqual(answered, [`${RETURN}#code=x&state=y`]);
});

test("a frame going to the return address is refused without answering", () => {
    const { result, answered } = run(`${RETURN}#code=forged&state=z`, false);
    assert.equal(result, "reject");
    assert.deepEqual(answered, []);
});

test("other https pages load in any frame; other schemes don't", () => {
    for (const main of [true, false]) {
        assert.equal(run("https://login.microsoftonline.com/common/oauth2", main).result, "load");
        assert.equal(run("about:blank", main).result, "load");
        assert.equal(run("http://login.microsoftonline.com/", main).result, "reject");
        assert.equal(run("javascript:alert(1)", main).result, "reject");
        assert.equal(run("data:text/html,x", main).result, "reject");
    }
    // Frames never reach the sign-in at all.
    assert.deepEqual(run("https://login.live.com/", false).answered, []);
});
