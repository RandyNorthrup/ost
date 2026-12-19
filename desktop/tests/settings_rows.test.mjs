// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Settings ▸ Notifications and activity's dropdown rows (desktop/qml/
// settings_rows.mjs, TASK-0670), checked against Teams desktop
// 26334.1703.5459.7547 on testpc2 (2026-12-19, CDP): cards 594 wide in a
// 984 wide window and 1070 wide at 1600. `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import * as R from "../qml/settings_rows.mjs";

const near = (a, b, tol, what) => assert.ok(Math.abs(a - b) <= tol, `${what}: ${a} vs Teams' ${b}`);

test("the rows stack in a page area narrower than 768 and sit beside their labels from it", () => {
    // Teams' sweep: an area 767 wide stacked, 768 put the dropdowns beside.
    assert.equal(R.STACK_BELOW, 768);
    assert.equal(R.rowsStacked(767), true);
    assert.equal(R.rowsStacked(768), false);
    // Its two reads: a 984 wide window (pages list 280, area 636) stacks, 1600 (list 420, area 1112) doesn't.
    assert.equal(R.rowsStacked(984 - 68 - 280), true);
    assert.equal(R.rowsStacked(1600 - 68 - 420), false);
    // At a 1280 wide window the list goes from 320 to 380 and the area from 891 to 832: still beside.
    assert.equal(R.rowsStacked(1280 - 68 - 380), false);
    // No width yet (the view not laid out): stacked, the layout that fits anywhere.
    assert.equal(R.rowsStacked(NaN), true);
});

test("Dismiss notifications after goes beside its label from a page area 834 wide", () => {
    assert.equal(R.timeBeside(833), false);
    assert.equal(R.timeBeside(834), true);
    // So between 768 and 833 the other rows are beside and this one isn't (Teams at a 1280 window, area 832).
    assert.equal(R.rowsStacked(832), false);
    assert.equal(R.timeBeside(832), false);
    assert.equal(R.timeBeside(NaN), false);
});

test("a card row's stacked dropdown runs from under its title to 9 in from the card's edge", () => {
    // Chat message notifications at 984: the title at 62, the dropdown 61 to 953 in a 594 card (524 wide).
    const d = R.cardRowDrop(594, 61.7);
    near(d.x, 61, 0.7, "x");
    near(d.width, 524, 0.7, "width");
    near(d.x + d.width, 594 - 9, 0.01, "end");
    // It never goes negative in a card too narrow for it.
    assert.equal(R.cardRowDrop(40, 61.7).width, 0);
});

test("rows in a card's body end their stacked dropdowns 10 in from the card's edge", () => {
    // @Mentions rows: label and dropdown 64 in (57 + 6.6 in OST), 520 wide; meeting chat and Calendar 57 in, 527.
    near(R.bodyRowDropWidth(594, 57, 6.6), 520, 0.5, "@Mentions");
    near(R.bodyRowDropWidth(594, 57, 0), 527, 0.01, "meeting chat");
});

test("a stacked row grows by the label's line and the 6 px gap", () => {
    // Teams: card rows 64 -> 90, rows in a card 70 -> 96.
    assert.equal(R.STACK_EXTRA, 26);
    assert.equal(R.DROP_GAP, 6);
});

test("Sound's two columns: half the row each, the dropdown at most its own width and 45 in from the edge", () => {
    // 984: the row 532 wide, columns 234, the dropdown 683 - 368 = 315 into the card and 234 wide.
    const n = R.soundColumns(594, 248.7);
    near(n.labelWidth, 234, 0.01, "label column at 594");
    near(n.dropWidth, 234, 0.01, "dropdown at 594");
    near(n.dropX, 315, 0.01, "dropdown x at 594");
    // The label column (81 to 315: the row at 49, the checkbox's 32) ends where the dropdown starts.
    near(n.labelEnd, 315, 0.01, "label column's end at 594");
    // 1600: columns 472, the dropdown capped (Teams 250 with its 1 px border, OST's 248.7), ending at 1025.
    const w = R.soundColumns(1070, 248.7);
    near(w.labelWidth, 472, 0.01, "label column at 1070");
    assert.equal(w.dropWidth, 248.7);
    near(w.dropX + w.dropWidth, 1070 - 45, 0.01, "dropdown end at 1070");
    // winpc's 790 card (2026-11-15): the labels wrapped at 332.3.
    near(R.soundColumns(790, 248.7).labelWidth, 332.3, 0.5, "label column at 790");
});
