// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// desktop/qml/popup_press.mjs: which drags leave a press alone, and that none
// is left so (TASK-1288). tst_popup_press.qml has it with Qt's own presses.
import assert from "node:assert/strict";
import { beforeEach, test } from "node:test";

let later = [];
globalThis.Qt = { callLater: f => { if (!later.includes(f)) later.push(f); } };
const turn = () => { const run = later; later = []; for (const f of run) f(); };
let copy = 0, press;
// (A module of its own for each test: it keeps the drags it knows.)
beforeEach(async () => { later = []; press = await import(`../qml/popup_press.mjs?${++copy}`); });

const ALL = 7;
const item = (parent = null) => ({ parent });
const drag = parent => { const d = { parent, acceptedDevices: ALL }; assert.equal(press.enrol(d), true); return d; };

test("a press in a popup is left alone by every drag outside it, for one turn", () => {
    const popup = item(), inside = drag(item(item(popup))), page = drag(item()), loose = drag(null);
    press.press(popup);
    assert.deepEqual([inside, page, loose].map(d => d.acceptedDevices), [ALL, 0, 0]);
    turn();
    assert.deepEqual([inside, page, loose].map(d => d.acceptedDevices), [ALL, ALL, ALL]);
});

test("each gets back the devices it had", () => {
    const page = drag(item());
    page.acceptedDevices = 3;
    press.press(item());
    turn();
    assert.equal(page.acceptedDevices, 3);
});

test("a popup beneath the pressed one, told as well, changes nothing", () => {
    const upper = item(), lower = item(), up = drag(item(upper)), low = drag(item(lower)), page = drag(item());
    press.press(upper);
    press.press(lower);
    assert.deepEqual([up, low, page].map(d => d.acceptedDevices), [ALL, 0, 0]);
    turn();
    assert.deepEqual([up, low, page].map(d => d.acceptedDevices), [ALL, ALL, ALL]);
});

test("two presses in one turn, after the app was busy, are each their popup's", () => {
    const one = item(), two = item(), first = drag(item(one)), second = drag(item(two)), page = drag(item());
    press.press(one);
    press.release();
    // (Qt asks the drags of the next press before it tells the popup.)
    assert.deepEqual([first, second, page].map(d => d.acceptedDevices), [ALL, ALL, ALL]);
    press.press(two);
    assert.deepEqual([first, second, page].map(d => d.acceptedDevices), [0, ALL, 0]);
    turn();
    assert.deepEqual([first, second, page].map(d => d.acceptedDevices), [ALL, ALL, ALL]);
});

test("one that can't be told doesn't leave the others held", () => {
    const page = drag(item());
    Object.defineProperty(drag(item()), "acceptedDevices", { get: () => ALL, set: () => { throw new TypeError("gone"); } });
    for (let i = 0; i < 2; i++) {
        assert.throws(() => press.press(item()), TypeError);
        assert.equal(page.acceptedDevices, 0);
        turn();
        assert.equal(page.acceptedDevices, ALL);
    }
});

test("a drag destroyed in the press, or long ago, is left out and in the end forgotten", () => {
    const page = drag(item()), mid = drag(item());
    press.press(item());
    mid.parent = undefined;
    turn();
    assert.deepEqual([page.acceptedDevices, mid.acceptedDevices], [ALL, 0]);
    let asked = 0;
    for (let i = 0; i < 1000; i++) {
        const d = drag(item());
        Object.defineProperty(d, "parent", { get: () => { asked++; return undefined; } });
        turn();
    }
    asked = 0;
    press.press(item());
    assert.ok(asked <= 201, `${asked} of 1000 still known`);
    assert.equal(page.acceptedDevices, 0);
});

test("a background is a popup's only when the popup says so", () => {
    const card = item(item()), popup = item(), back = item(popup);
    popup.background = back;
    assert.equal(press.popupOf(back), popup);
    assert.equal(press.popupOf(card), null);
    assert.equal(press.popupOf(null), null);
    assert.deepEqual([true, false].map(visible => press.shows(Object.assign(back, { visible }))), [true, false]);
    assert.equal(press.shows(Object.assign(card, { visible: true })), false);
});
