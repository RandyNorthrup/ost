// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Dialog overlays (TASK-0806, TASK-0859): Teams dims the window behind a
// dialog with Fluent v9's colorBackgroundOverlay, black at 40 % in Light and
// at 50 % in Dark and in High contrast (Teams 26334's own backdrop, read on
// testpc2 2026-12-17: rgba(0, 0, 0, 0.4), rgba(0, 0, 0, 0.5) twice). OST has
// it once, as Theme.dialogScrim, and every Overlay.modal uses that: whatever
// else one says, in whatever spelling, fails here unless it's listed below.
// `node --test desktop/tests/`. What the scrims show, over a theme change
// and two dialogs deep, is tst_dialog_scrim.qml's.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync, readdirSync, statSync } from "node:fs";
import { basename, join } from "node:path";

const QML = new URL("../qml/", import.meta.url).pathname;

// Teams' older dialogs (Fluent v0), which dim otherwise: with what was
// measured on Teams.
const MEASURED = [
    { file: "CloudPicker.qml", scrim: "Rectangle { color: Qt.rgba(37 / 255, 36 / 255, 36 / 255, 0.75) }",
        why: "OneDrive's file picker, rgba(37, 36, 36, 0.75): winpc 2026-11-13 (the file's head)" },
    { file: "InviteDialog.qml", scrim: "Rectangle { color: Qt.rgba(37 / 255, 36 / 255, 35 / 255, 0.75) }",
        why: "Invite people to join you, rgba(37, 36, 35, 0.75): winpc 2026-11-27 (the file's head)" },
];

// Open: these ignore the theme or have values of their own, and nobody has
// measured Teams' in each theme. Each stays as it is until somebody does; it
// then moves to Theme.dialogScrim, or to MEASURED.
const OPEN = [
    { file: "ShareContactDialog.qml", scrim: 'Rectangle { color: "transparent" }', why: "doesn't dim at all" },
    { file: "AddPeopleDialog.qml", scrim: 'Rectangle { color: "transparent" }', why: "doesn't dim at all" },
    { file: "RoleChangeDialog.qml", scrim: "Rectangle { color: Qt.rgba(37 / 255, 36 / 255, 36 / 255, 0.75) }",
        why: "docs/spec has 75 % #252424, without the theme it was read in" },
    { file: "PersonalCloudPicker.qml", scrim: "Rectangle { color: Qt.rgba(37 / 255, 36 / 255, 36 / 255, 0.75) }",
        why: "CloudPicker's, for the consumer picker: not measured there" },
    { file: "PreJoin.qml", scrim: 'Rectangle { color: theme.pick("#66000000", "#99000000", "#CC000000") }', why: "40, 60 and 80 %" },
    { file: "CreateTeamDialog.qml", scrim: "Rectangle { color: Qt.rgba(0, 0, 0, 0.2) }", why: "the discard question over the dialog, 20 %" },
    { file: "CloudPicker.qml", scrim: 'Rectangle { color: "transparent" }', why: "New folder over the picker: doesn't dim again" },
];

// Files other changes are at work on (2026-12-26): not looked at until those
// are in main. The list only shrinks: whoever touches one of these files next
// takes it out of here and fixes what this test finds. UnsavedChangesDialog.qml
// is TASK-0831's new dialog, not in main yet.
const IN_OTHER_HANDS = ["MeetingForm.qml", "CalendarView.qml", "MeetingOptionsDialog.qml", "Main.qml",
    "UnsavedChangesDialog.qml"];

/// QML without its comments (blanks in their place, so positions stay);
/// what's in a string stays.
function withoutComments(src) {
    return src.replace(/"(?:[^"\\\n]|\\.)*"|'(?:[^'\\\n]|\\.)*'|`(?:[^`\\]|\\.)*`|\/\/[^\n]*|\/\*[\s\S]*?\*\//g,
        m => m[0] === "/" ? m.replace(/[^\n]/g, " ") : m);
}

/// The value given at `at`: an object up to its closing brace, else the rest
/// of the line; its white space made even.
function valueAt(src, at) {
    const start = at + /^\s*/.exec(src.slice(at))[0].length;
    let depth = 0, end = start;
    const head = /^[\w.]*\s*\{/.exec(src.slice(start));
    if (head) {
        do {
            if (src[end] === "{") depth++;
            else if (src[end] === "}") depth--;
            end++;
        } while (end < src.length && (depth > 0 || end < start + head[0].length));
    } else {
        while (end < src.length && src[end] !== "\n" && src[end] !== ";") end++;
    }
    return src.slice(start, end).replace(/\s+/g, " ").trim();
}

/// Each scrim a QML source gives a popup, however it's written: the attached
/// Overlay.modal (under any import name, on one line or several) bound,
/// assigned or bound late (Qt.binding), as {line, scrim}.
function scrims(source) {
    const src = withoutComments(source);
    return [...src.matchAll(/\bOverlay\s*\.\s*modal\s*(?::|=(?!=))/g)].map(m => ({
        line: src.slice(0, m.index).split("\n").length,
        scrim: valueAt(src, m.index + m[0].length),
    }));
}

/// Theme's scrim, by whatever name the file has its theme.
const OF_THE_THEME = /^(?:\w+\.)?Rectangle \{ color: (?:\w+\.)+dialogScrim;? \}$/;

/// Whether the window stays visible behind a scrim, whatever the theme: the
/// theme's own, "transparent", or colors that each have an alpha under 1.
/// Anything this can't read counts as opaque.
function seeThrough(scrim) {
    if (OF_THE_THEME.test(scrim)) return true;
    const color = /^(?:\w+\.)?Rectangle \{ color: (.+?);? \}$/.exec(scrim)?.[1] ?? "";
    const rgba = /^Qt\.rgba\((?:[^,()]+,){3} ?(0?\.\d+|0|1(?:\.0+)?)\)$/.exec(color);
    if (rgba) return Number(rgba[1]) < 1;
    const one = /^["'](?:transparent|#(?!ff)[0-9a-f]{8})["']$/i;
    const each = /^(?:\w+\.)+(?:pick|hc)\(([^()]*)\)$/.exec(color);
    return each ? each[1].split(",").every(c => one.test(c.trim())) : one.test(color);
}

function qmlFiles(dir) {
    return readdirSync(dir).flatMap(n => {
        const p = join(dir, n);
        return statSync(p).isDirectory() ? qmlFiles(p) : n.endsWith(".qml") ? [p] : [];
    });
}
const sources = new Map(qmlFiles(QML).map(p => [p.slice(QML.length), readFileSync(p, "utf8")]));
const all = [...sources].flatMap(([file, src]) => scrims(src).map(s => ({ file, ...s })));
const ours = all.filter(s => !IN_OTHER_HANDS.includes(basename(s.file)));

test("the dialogs' overlays are found", () => {
    assert.ok(all.length >= 100, `found ${all.length}`);
    // Every mention outside a comment is one that was read.
    for (const [file, src] of sources) {
        const mentions = withoutComments(src).match(/\bOverlay\s*\.\s*modal\b/g) || [];
        assert.equal(all.filter(s => s.file === file).length, mentions.length, `${file}: an Overlay.modal this test can't read`);
    }
});

test("Theme has Teams' scrim for each theme, and nothing else names one so", () => {
    assert.match(sources.get("Theme.qml"),
        /^ {4}readonly property color dialogScrim: pick\("#66000000", "#80000000", "#80000000"\)$/m,
        "black at 40 % in Light, 50 % in Dark and in High contrast");
    for (const [file, src] of sources)
        if (file !== "Theme.qml") assert.doesNotMatch(src, /\bproperty\s+\w+\s+dialogScrim\b/, file);
});

test("every dialog's scrim is the theme's, or listed", () => {
    const listed = [...MEASURED, ...OPEN];
    const bad = ours.filter(s => !OF_THE_THEME.test(s.scrim) && !listed.some(l => l.file === s.file && l.scrim === s.scrim));
    assert.deepEqual(bad.map(s => `${s.file}:${s.line} ${s.scrim}`), [], "use Theme.dialogScrim, or list Teams' measurement");
});

test("no scrim hides the window, in the files other changes are at work on either", () => {
    const theirs = all.filter(s => IN_OTHER_HANDS.includes(basename(s.file)));
    assert.deepEqual(theirs.filter(s => !seeThrough(s.scrim)).map(s => `${s.file}:${s.line} ${s.scrim}`), []);
    for (const c of ["root.th.dialogScrim", '"transparent"', "Qt.rgba(0, 0, 0, 0.4)", "Qt.rgba(37 / 255, 36 / 255, 36 / 255, .75)",
        '"#66000000"', 'theme.pick("#66000000", "#99000000", "#CC000000")'])
        assert.ok(seeThrough(`Rectangle { color: ${c} }`), c);
    for (const c of ['"black"', '"#000000"', '"#000"', '"#FF000000"', "Qt.rgba(0, 0, 0, 1)", "Qt.rgba(0, 0, 0, 1.0)",
        'root.th.hc("#66000000", "#000000")', 'theme.pick("#66000000", "#80000000", "black")', "dimColor"])
        assert.ok(!seeThrough(`Rectangle { color: ${c} }`), c);
    assert.ok(!seeThrough("dimmer"));
});

test("each listed scrim is there, once", () => {
    for (const l of [...MEASURED, ...OPEN]) {
        const found = ours.filter(s => s.file === l.file && s.scrim === l.scrim);
        assert.equal(found.length, 1, `${l.file} ${l.scrim}: take it off the list when it's gone`);
    }
});

test("a scrim is found in each spelling, and one that ignores the theme isn't the theme's", () => {
    const bad = [
        "Overlay.modal: Rectangle { color: Qt.rgba(0, 0, 0, 0.4) }",
        "QC.Overlay.modal: Rectangle { color: '#66000000' }",
        "Overlay . modal :\n    Rectangle {\n        color: \"black\"\n    }",
        "Overlay.modal: Rectangle { opacity: 0.4; color: \"#000000\" }",
        "Overlay.modal: Rectangle { color: root.th.dialogScrim; opacity: 0.5 }",
        "Overlay.modal: Rectangle { color: root.th.hc(\"#66000000\", \"#80000000\") }",
        "Overlay.modal: Rectangle { color: Qt.alpha(root.th.dialogScrim, 1) }",
        "Overlay.modal: DimmedWindow { }",
        "Overlay.modal: dimmer",
        "Overlay.modal: Item { Rectangle { anchors.fill: parent; color: \"#66000000\" } }",
        "Component.onCompleted: popup.Overlay.modal = dimmer",
        "Overlay.modal: Rectangle { /* theme.dialogScrim */ color: \"#66000000\" }",
    ];
    for (const s of bad) {
        const found = scrims(`Popup {\n    ${s}\n}`);
        assert.equal(found.length, 1, s);
        assert.equal(found[0].line, 2, s);
        assert.doesNotMatch(found[0].scrim, OF_THE_THEME, s);
    }
    for (const s of ["Overlay.modal: Rectangle { color: root.th.dialogScrim }", "QC.Overlay.modal: Rectangle {\n color: theme.dialogScrim // Teams'\n }"])
        assert.match(scrims(s)[0].scrim, OF_THE_THEME, s);
    // Not one: a comment, a string's //, a comparison.
    assert.deepEqual(scrims('// Overlay.modal: Rectangle { }\n/* Overlay.modal: a */ property bool b: Overlay.modal === null'), []);
    assert.equal(scrims('property string u: "https://example.invalid"; Overlay.modal: dimmer').length, 1);
});
