// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// OneDrive's responsive layout (desktop/qml/onedrive_layout.mjs, TASK-0402),
// checked against what Teams' OneDrive did when its window was resized on
// winpc (2026-11-30): `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import * as L from "../qml/onedrive_layout.mjs";
import * as Place from "../qml/onedrive_place.mjs";

// Teams' pills at 1x: All 58.05, Word 87.35, Excel 84.1, PowerPoint 124.51,
// PDF 77.59, More 90.14 with their names; 45.33 and 49.33 without.
const textWidths = { all: 16.72, types: [35.02, 31.77, 72.18, 25.26], more: 33.8 };
function widths(labeled) {
    return [L.allPillWidth(textWidths.all)]
        .concat(textWidths.types.map(t => L.typePillWidth(t, labeled)))
        .concat([L.morePillWidth(textWidths.more, labeled)]);
}
// Teams' Recent row in an app `width` wide: the pills start 59 right of
// "Recent", which sits 8 into the card; the 240 px filter box ends at the
// card's right edge.
function modeAt(width) {
    const x = L.contentX(width);
    const cardLeft = x + L.CARD_LEFT, cardRight = width - L.CARD_RIGHT;
    const pills = cardLeft + 8 + 59, filter = cardRight - 240;
    return L.pillMode(filter - pills, L.rowWidth(widths(true)), L.rowWidth(widths(false)));
}

test("pill widths are Teams'", () => {
    const close = (a, b) => assert.ok(Math.abs(a - b) < 0.05, `${a} vs ${b}`);
    close(L.allPillWidth(16.72), 58.05);
    close(L.typePillWidth(35.02, true), 87.35);
    close(L.typePillWidth(72.18, true), 124.51);
    close(L.typePillWidth(72.18, false), 45.33);
    close(L.morePillWidth(33.8, true), 90.14);
    close(L.morePillWidth(33.8, false), 49.33);
    close(L.menuPillWidth(16.72), 81.05);
    // The rows as Teams drew them: 83 to 645 with names, 83 to 412 without.
    assert.ok(Math.abs(L.rowWidth(widths(true)) - 562) < 0.5);
    assert.ok(Math.abs(L.rowWidth(widths(false)) - 329) < 0.5);
});

test("the left pane shows from 1024 wide", () => {
    assert.equal(L.navShown(1023), false);
    assert.equal(L.navShown(1024), true);
    assert.equal(L.contentX(946), 0);
    assert.equal(L.contentX(1300), 280);
});

test("Recent's pills fold as Teams' did, window width by width", () => {
    // Without the pane: names from 945, icons down to 721, then All ▾.
    for (const [w, mode] of [[1023, "labels"], [946, "labels"], [945, "labels"], [944, "icons"], [900, "icons"],
                             [878, "icons"], [730, "icons"], [721, "icons"], [720, "menu"], [600, "menu"]])
        assert.equal(modeAt(w), mode, `at ${w}`);
    // With the pane: icons until 1225, names from there.
    for (const [w, mode] of [[1024, "icons"], [1100, "icons"], [1224, "icons"], [1225, "labels"], [1300, "labels"]])
        assert.equal(modeAt(w), mode, `at ${w}`);
});

test("the fit reckons Teams' names in Segoe UI whatever font draws them", () => {
    // Selawik's semibold widths as OST drew them on testpc2 (about 1% wider).
    const selawik = { All: 17.09, Word: 36.02, Excel: 32.49, PowerPoint: 74.44, PDF: 25.62, More: 34.38 };
    const names = ["Word", "Excel", "PowerPoint", "PDF"];
    const row = labeled => L.rowWidth([L.allPillWidth(L.fitTextWidth("All", selawik.All))]
        .concat(names.map(n => L.typePillWidth(L.fitTextWidth(n, selawik[n]), labeled)))
        .concat([L.morePillWidth(L.fitTextWidth("More", selawik.More), labeled)]));
    // OneDrive's 946 wide window: 582 from the first pill to the filter box.
    assert.equal(L.pillMode(582, row(true), row(false)), "labels");
    assert.equal(L.pillMode(581, row(true), row(false)), "icons");
    // A name OneDrive's table doesn't have (a translation) keeps its drawn width.
    assert.equal(L.fitTextWidth("Wort", 40), 40);
    assert.equal(L.fitTextWidth("Folders", 50), 46.23);
});

test("the filter box never covers the pills", () => {
    for (let w = 588; w <= 1600; w++) {
        const x = L.contentX(w), pills = x + L.CARD_LEFT + 67, filter = w - L.CARD_RIGHT - 240;
        const mode = modeAt(w);
        const end = pills + (mode === "labels" ? L.rowWidth(widths(true)) : mode === "icons" ? L.rowWidth(widths(false)) : L.menuPillWidth(textWidths.all));
        assert.ok(end <= filter, `at ${w}: pills end ${end}, filter at ${filter}`);
    }
});

// Which OneDrive view the backend serves (desktop/qml/onedrive_place.mjs),
// shared by the main window's OneDrive and OneDrive's own window.
test("the backend's place belongs to the view that asked last", () => {
    const main = Place.newToken(), popOut = Place.newToken();
    assert.notEqual(main, popOut);
    assert.ok(main > 0 && popOut > 0);
    Place.asked(main);
    assert.equal(Place.owner(), main);
    // OneDrive's window asks for Home: the backend's reloads and errors are
    // its own from then on, whatever answer came in last, and the main
    // window has to ask again.
    Place.asked(popOut);
    assert.equal(Place.owner(), popOut);
});

test("an answer is a view's only with the column filters it asked for", () => {
    const editor = { field: "Editor", values: ["i:0#.f|membership|a@b"], labels: ["A"] };
    const day = { field: "Modified", values: ["2026-11-30"], labels: ["11/30/2026"] };
    assert.ok(Place.sameFilters([], undefined));
    assert.ok(Place.sameFilters([editor, day], [day, Object.assign({}, editor, { labels: [] })]));
    // The backend drops a folder's filters when another view's place comes
    // between: its unfiltered answer isn't the filtered view's.
    assert.ok(!Place.sameFilters([], [editor]));
    assert.ok(!Place.sameFilters([editor], [day]));
});

test("a failure is the answer only for the view whose place and filters it names", () => {
    const home = { view: "recent", drive_id: "", item_id: "" };
    const folder = { view: "folder", drive_id: "b!x", item_id: "01A" };
    const editor = { field: "Editor", values: ["@Me"], labels: ["@Me"] };
    // The backend's failure for OneDrive's window (Home), arriving late.
    const homeFailed = { view: "recent", drive_id: "", item_id: "", filters: [], error: "Couldn't load" };
    assert.ok(Place.answers(homeFailed, home, []));
    assert.ok(!Place.answers(homeFailed, folder, []));
    // The main window's filtered folder: only its own filtered answer counts.
    assert.ok(Place.answers({ view: "folder", drive_id: "b!x", item_id: "01A", filters: [editor], items: [] }, folder, [editor]));
    assert.ok(!Place.answers({ view: "folder", drive_id: "b!x", item_id: "01A", filters: [], error: "x" }, folder, [editor]));
    // A failure without a place (an older backend) answers nobody.
    assert.ok(!Place.answers({ error: "x" }, home, []));
});

// ── TASK-0414: the Name cell at narrow widths ──────────────────────────
// Teams' OneDrive window on winpc (2026-12-01), resized from 1300 to 520:
// Home's columns at each width, as its header showed them (the grid is
// the window less 108).
const r2 = a => a.map(x => Math.round(x * 100) / 100);
const homeAt = width => L.spartanWidths(width - 108);

test("Home's columns drop as Teams' did, width by width", () => {
    assert.deepEqual(r2(homeAt(946)), [341.25, 171.25, 171.25, 154.25]);
    assert.deepEqual(r2(homeAt(800)), [304.75, 134.75, 134.75, 117.75]);
    assert.deepEqual(r2(homeAt(782)), [301, 130, 130, 113]);
    // Activity goes by 780, the person by 660, the date by 520.
    assert.deepEqual(r2(homeAt(780)), [337.33, 167.33, 167.33, 0]);
    assert.deepEqual(r2(homeAt(700)), [310.67, 140.67, 140.67, 0]);
    assert.deepEqual(r2(homeAt(660)), [361, 191, 0, 0]);
    assert.deepEqual(r2(homeAt(520)), [412, 0, 0, 0]);
});

test("the Name cell takes the line of what has dropped", () => {
    const line = w => L.spartanMetaLine(homeAt(w));
    assert.equal(line(946), "");
    assert.equal(line(782), "");
    assert.equal(line(780), "activity");
    assert.equal(line(700), "activity");
    assert.equal(line(670), "activity");
    assert.equal(line(660), "person");
    assert.equal(line(540), "person");
    assert.equal(line(520), "dateperson");
    // Taller rows once anything drops; no header with Name alone.
    assert.ok(!L.spartanExtended(homeAt(782)) && L.spartanExtended(homeAt(780)));
    assert.ok(!L.spartanHeaderHidden(homeAt(540)) && L.spartanHeaderHidden(homeAt(520)));
    assert.equal(L.SPARTAN_ROW_EXTENDED, 74);
});

test("the line reads as Teams' did", () => {
    const tr = { opened: "Opened %1", sharedBy: "Shared by %1", dateBy: "%1 by %2", modifiedBy: "Modified by %1" };
    const home = { owner: "OST Test 1", modified_text: "Yesterday at 8:45 PM", activity: { kind: "share", type: 9, text: "You shared this in a Teams chat" } };
    const shared = { modified_by: "OST Test 3", modified_text: "Thu at 9:18 PM", activity: { kind: "share", type: 9, text: "OST Test 3 shared this with you" } };
    assert.deepEqual(L.spartanMetaText("activity", "recent", home, tr), { text: "You shared this in a Teams chat" });
    assert.deepEqual(L.spartanMetaText("person", "recent", home, tr), { text: "OST Test 1" });
    assert.deepEqual(L.spartanMetaText("dateperson", "recent", home, tr), { date: "Opened Yesterday at 8:45 PM", person: "OST Test 1" });
    assert.deepEqual(L.spartanMetaText("activity", "shared", shared, tr), { text: "OST Test 3 shared this with you" });
    assert.deepEqual(L.spartanMetaText("person", "shared", shared, tr), { text: "Shared by OST Test 3" });
    assert.deepEqual(L.spartanMetaText("dateperson", "shared", shared, tr), { text: "Thu at 9:18 PM by OST Test 3" });
    // A row without an activity has no line (Teams' notebooks).
    assert.deepEqual(L.spartanMetaText("activity", "recent", { owner: "x" }, tr), { text: "" });
    // "You recently opened this" isn't in Home's Activity column, but the
    // Name cell names it, with the View glyph.
    assert.ok(!L.activityInColumn("recent", 2) && L.activityInColumn("shared", 2));
    assert.ok(!L.activityInColumn("shared", 3) && L.activityInColumn("recent", 9));
    assert.equal(L.metaGlyph("view"), "eye-16");
    assert.equal(L.metaGlyph("share"), "share-16");
    assert.equal(L.metaGlyph(""), "");
});

test("My files folds as Teams' did", () => {
    // Teams' grids (the header's widths) at 916 and 908: Sharing drops,
    // then File size, Activity and Modified By.
    const at = grid => L.responsiveWidths(grid);
    assert.ok(!L.filesExtended(at(784.62)));
    assert.equal(L.filesMetaLine(at(784.62)), "");
    assert.ok(L.filesExtended(at(780.62)));
    assert.equal(L.filesMetaLine(at(780.62)), "");
    assert.deepEqual(r2(at(780.62)).slice(0, 5), [40, 224.52, 144.52, 144.52, 99.52]);
    // 800 wide: File size too, the size under the name; 600: Modified By
    // too, "Modified by … · size".
    assert.equal(L.filesMetaLine(at(672.68)), "size");
    assert.equal(L.filesMetaLine(at(472.68)), "modifiedBy");
    assert.equal(L.filesMetaLine([40, 300, 0, 0, 0, 0, 0]), "modified");
    assert.equal(L.FILES_ROW_EXTENDED, 63);
});
