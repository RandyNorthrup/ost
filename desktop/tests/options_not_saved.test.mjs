// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import test from "node:test";
import assert from "node:assert/strict";
import * as O from "../qml/options_not_saved.mjs";

test("a failed options save is told in the call window only while it is visible", () => {
    assert.equal(O.place({ visible: true }), "call");
    assert.equal(O.place({ visible: false }), "main");
    assert.equal(O.place(null), "main");
    assert.equal(O.place(undefined), "main");
});
