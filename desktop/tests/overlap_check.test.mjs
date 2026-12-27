// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// What a view draws over itself (desktop/qml/overlap_check.mjs, TASK-0785),
// over item trees modelled on the chat view. `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { findOverlaps, ALLOW, badgeOnCorner } from "../qml/overlap_check.mjs";

const T = { ElideNone: 3, NoWrap: 0, AlignRight: 2, AlignHCenter: 4, AlignBottom: 0x40, AlignVCenter: 0x80 };

// A minimal Qt Quick item: its own x, y, size and children, mapped to the
// window through its parents.
function item(type, props, children = []) {
    const it = Object.assign({ visible: true, opacity: 1, z: 0, x: 0, y: 0, width: 0, height: 0, clip: false, parent: null, children }, props);
    it.toString = () => type + "(0x1)";
    // (an item's `scale`, if any, about its top-left, as an app zoom scales
    // the window's content; with a size, the mapped size too, as Qt's does)
    it.mapToItem = (_to, px, py, w, h) => {
        let x = px, y = py, k = 1;
        for (let p = it; p; p = p.parent) { const sc = p.scale === undefined ? 1 : p.scale; x = p.x + x * sc; y = p.y + y * sc; k *= sc }
        return w === undefined ? { x, y } : { x, y, width: w * k, height: h * k };
    };
    for (const c of children) c.parent = it;
    return it;
}
const text = (s, props) => item("QQuickText", Object.assign({ text: s, font: {}, elide: T.ElideNone, wrapMode: T.NoWrap, contentWidth: props.width, contentHeight: props.height }, props));
// A ListView: its rows under its content item, cut at its edges.
function list(props, rows) {
    const content = item("QQuickItem", { width: props.width, height: props.height }, rows);
    const l = item("QQuickListView", Object.assign({ clip: true, flicking: false }, props), [content]);
    l.contentItem = content;
    return l;
}

test("the empty view's text over a chat's rows is text over text (Randy's screenshot)", () => {
    const row = text("OST Test 1 started recording.", { x: 230, y: 330, width: 190, height: 16 });
    const rows = list({ x: 0, y: 60, width: 1000, height: 600 }, [row]);
    const empty = text("Select a chat to start messaging", { x: 400, y: 380, width: 230, height: 19 });
    const root = item("Conversation_QMLTYPE_12", { width: 1000, height: 700 }, [rows, empty]);
    const f = findOverlaps(root, 1000, T);
    assert.deepEqual(f.map(x => x.kind), ["text over text"]);
    assert.equal(f[0].b.text, "Select a chat to start messaging");
    // Fixed: the empty view isn't on show while a chat is open.
    empty.visible = false;
    assert.deepEqual(findOverlaps(root, 1000, T), []);
});

test("an event row's text past the list's side is caught (Randy's screenshot)", () => {
    // The text is as wide as the row less its margins, but starts after the
    // time in front of it, so it runs past the list's right edge.
    const stamp = text("Yesterday 1:24 AM", { x: 0, y: 0, width: 120, height: 16 });
    const label = text("Recording has been saved to OST Test 1's OneDrive and will expire in 119 days. Remove expiration",
        { x: 132, y: 0, width: 836, height: 16, wrapMode: 1 });
    const row = item("QQuickRow", { x: 72, y: 200, width: 968, height: 16 }, [stamp, label]);
    const rows = list({ x: 0, y: 0, width: 1000, height: 600 }, [row]);
    const root = item("Conversation_QMLTYPE_12", { width: 1000, height: 700 }, [rows]);
    const f = findOverlaps(root, 1000, T);
    assert.deepEqual(f.map(x => x.kind), ["text runs past the side of a list"]);
    // Fixed: the text wraps in what's left beside the time.
    label.width = 1000 - 72 - 132 - 72;
    label.contentWidth = label.width; label.height = 32; label.contentHeight = 32;
    assert.deepEqual(findOverlaps(root, 1000, T), []);
});

test("rows cut at a list's top and bottom as it scrolls are fine", () => {
    const top = text("half shown at the top", { x: 40, y: -8, width: 200, height: 16 });
    const rows = list({ x: 0, y: 60, width: 1000, height: 600 }, [top]);
    assert.deepEqual(findOverlaps(item("Conversation_QMLTYPE_12", { width: 1000, height: 700 }, [rows]), 1000, T), []);
});

test("an opaque fill painted after a text covers it; one painted before is its background", () => {
    const t = text("the newest message", { x: 40, y: 560, width: 200, height: 20 });
    const bubble = item("QQuickRectangle", { x: 30, y: 550, width: 240, height: 40, color: { a: 1 } });
    const box = item("QQuickRectangle", { x: 0, y: 570, width: 1000, height: 100, color: { a: 1 } });
    const root = item("Conversation_QMLTYPE_12", { width: 1000, height: 700 }, [bubble, t, box]);
    const f = findOverlaps(root, 1000, T);
    assert.deepEqual(f.map(x => x.kind), ["text covered"]);
    box.y = 600;
    assert.deepEqual(findOverlaps(root, 1000, T), []);
});

test("a text wider than its box without elide overflows it; with elide it doesn't", () => {
    const t = text("a long chat name that doesn't fit", { x: 10, y: 10, width: 100, height: 20, contentWidth: 230 });
    const root = item("ChatList_QMLTYPE_3", { width: 400, height: 100 }, [t]);
    assert.deepEqual(findOverlaps(root, 400, T).map(x => x.kind), ["text overflows its box"]);
    t.elide = 1;
    t.contentWidth = 100;
    assert.deepEqual(findOverlaps(root, 400, T), []);
});

test("a box painted behind a text (negative z, an inline code box) doesn't cover it", () => {
    const box = item("QQuickRectangle", { x: 2, y: 2, width: 60, height: 16, z: -1, color: { a: 1 } });
    const t = text("let x = 1", { x: 40, y: 100, width: 200, height: 20 }, );
    t.children = [box]; box.parent = t;
    const root = item("Conversation_QMLTYPE_12", { width: 1000, height: 700 }, [t]);
    assert.deepEqual(findOverlaps(root, 1000, T), []);
    // The same box in front of the text covers it.
    box.z = 1;
    assert.deepEqual(findOverlaps(root, 1000, T).map(x => x.kind), ["text covered"]);
});

test("a report's text keeps no angle brackets", () => {
    const a = text("<b>bold</b> over", { x: 10, y: 10, width: 100, height: 20 });
    const b = text("another", { x: 20, y: 12, width: 100, height: 20 });
    const f = findOverlaps(item("Conversation_QMLTYPE_12", { width: 400, height: 100 }, [a, b]), 400, T);
    assert.equal(f[0].a.text, "bbold/b over");
});

// The Calendar (TASK-0787): with glyph boxes from TextMetrics (inkOf), as
// the Calendar's --cal-overlaps passes them.
const inks = new Map();
const withInk = (t, ink) => { inks.set(t, ink); return t };
const inkOf = t => inks.get(t) || null;
const icon = (props) => item("FluentIcon_QMLTYPE_7", Object.assign({ width: 20, height: 20 }, props));

test("a day header's date over its weekday: boxes touching by 2 px, glyphs apart, is fine", () => {
    // 1184x650 on main: the date's 27 px box ends 2 px into the weekday's.
    const date = withInk(text("14", { x: 296, y: 69, width: 22, height: 27 }), { x: 297, y: 74, w: 20, h: 15 });
    const day = withInk(text("Mon", { x: 296, y: 94, width: 25, height: 16 }), { x: 296, y: 97, w: 24, h: 9 });
    const root = item("CalendarView_QMLTYPE_9", { width: 1184, height: 650 }, [date, day]);
    assert.deepEqual(findOverlaps(root, 1184, T, 80, { inkOf }), []);
});

test("glyphs that overlap by 3 px are text over text, whatever the boxes", () => {
    const date = withInk(text("14", { x: 296, y: 69, width: 22, height: 27 }), { x: 297, y: 74, w: 20, h: 15 });
    const low = withInk(text("Mon", { x: 296, y: 94, width: 25, height: 16 }), { x: 296, y: 86, w: 24, h: 9 }); // 86..95 into 74..89
    const root = item("CalendarView_QMLTYPE_9", { width: 1184, height: 650 }, [date, low]);
    assert.deepEqual(findOverlaps(root, 1184, T, 80, { inkOf }).map(x => x.kind), ["text over text"]);
});

test("boxes over 3 px into each other, or side by side, are text over text with inkOf", () => {
    const date = withInk(text("14", { x: 296, y: 69, width: 22, height: 27 }), { x: 297, y: 74, w: 20, h: 15 });
    const deep = withInk(text("Mon", { x: 296, y: 92, width: 25, height: 16 }), { x: 296, y: 95, w: 24, h: 9 }); // boxes 4 px
    assert.equal(findOverlaps(item("CalendarView_QMLTYPE_9", { width: 1184, height: 650 }, [date, deep]), 1184, T, 80, { inkOf }).length, 1);
    const left = withInk(text("Busy", { x: 0, y: 0, width: 30, height: 16 }), { x: 0, y: 3, w: 27, h: 10 });
    const right = withInk(text("Tentative", { x: 28, y: 0, width: 60, height: 16 }), { x: 31, y: 3, w: 56, h: 10 });
    assert.equal(findOverlaps(item("CalendarView_QMLTYPE_9", { width: 400, height: 100 }, [left, right]), 400, T, 80, { inkOf }).length, 1);
});

test("the event page's … under Join is a picture covered; folded under …, nothing (TASK-0787)", () => {
    // 1008x712 on main: … at x 697-717, Join's outlined button from 701, painted after it.
    const more = icon({ x: 697, y: 66 });
    const join = item("QQuickRectangle", { x: 701, y: 61, width: 81, height: 31, color: { a: 1 } }, [icon({ x: 13, y: 5 })]);
    const bar = item("QQuickRow", { x: 0, y: 0, width: 1008, height: 100 }, [more, join]);
    const root = item("MeetingForm_QMLTYPE_4", { width: 1008, height: 712 }, [bar]);
    // (The two icons cross by 3 px only; Join's fill painted over the … is what hides it.)
    assert.deepEqual(findOverlaps(root, 1008, T, 80, { inkOf }).map(x => x.kind), ["picture covered"]);
    more.visible = false; // folded under the bar's …
    assert.deepEqual(findOverlaps(root, 1008, T, 80, { inkOf }), []);
});

test("two icons over each other are picture over picture", () => {
    const a = icon({ x: 100, y: 10 }), b = icon({ x: 108, y: 12 });
    assert.deepEqual(findOverlaps(item("MeetingForm_QMLTYPE_4", { width: 400, height: 100 }, [a, b]), 400, T).map(x => x.kind), ["picture over picture"]);
});

test("an icon over a text is text over picture; moved clear of it, nothing", () => {
    const t = text("Join", { x: 740, y: 66, width: 26, height: 19 });
    const i = icon({ x: 735, y: 66 });
    assert.deepEqual(findOverlaps(item("MeetingForm_QMLTYPE_4", { width: 1008, height: 712 }, [t, i]), 1008, T).map(x => x.kind), ["text over picture"]);
    i.x = 700;
    assert.deepEqual(findOverlaps(item("MeetingForm_QMLTYPE_4", { width: 1008, height: 712 }, [t, i]), 1008, T), []);
});

// The whole-window scan's rules (OverlapScan.qml passes these options; the
// checks above don't).
const scanOpts = extra => Object.assign({ layers: true, cuts: true, layouts: true, windowHeight: 700, allow: ALLOW, allowed: [] }, extra);

test("a popup in the Overlay over the content is its own layer: not compared with what's under it", () => {
    const under = text("Chat name under the menu", { x: 100, y: 100, width: 200, height: 20 });
    const menuItem = text("Pin", { x: 20, y: 10, width: 120, height: 20 });
    const menu = item("QQuickPopupItem", { x: 90, y: 92, width: 160, height: 40 }, [menuItem]);
    const overlay = item("QQuickOverlay", { width: 1000, height: 700 }, [menu]);
    const root = item("QQuickRootItem", { width: 1000, height: 700 }, [item("Main_QMLTYPE_1", { width: 1000, height: 700 }, [under]), overlay]);
    assert.deepEqual(findOverlaps(root, 1000, T).map(x => x.kind), ["text over text"]);
    assert.deepEqual(findOverlaps(root, 1000, T, 80, scanOpts()), []);
});

test("cut off by a clipping parent that isn't a list: its glyphs, with the edges; a list's scroll cut is fine", () => {
    const t = text("A line cut at its foot", { x: 0, y: 30, width: 100, height: 40 });
    const pane = item("QQuickItem", { x: 0, y: 0, width: 100, height: 50, clip: true }, [t]);
    const root = item("Pane_QMLTYPE_2", { width: 1000, height: 700 }, [pane]);
    const f = findOverlaps(root, 1000, T, 80, scanOpts());
    assert.deepEqual(f.map(x => [x.kind, x.cut, x.by]), [["text cut off", "y", "QQuickItem"]]);
    assert.deepEqual(findOverlaps(root, 1000, T), []); // without the option, as before
    // the box is cut, but the glyphs (contentWidth 60) aren't: fine
    const short = text("Short", { x: 0, y: 0, width: 140, height: 20, contentWidth: 60 });
    const narrow = item("QQuickItem", { x: 0, y: 0, width: 100, height: 50, clip: true }, [short]);
    assert.deepEqual(findOverlaps(item("Pane_QMLTYPE_2", { width: 1000, height: 700 }, [narrow]), 1000, T, 80, scanOpts()), []);
});

test("a clipping tile inside a list: the list's foot is fine, the tile's own cut is reported against the tile", () => {
    const inTile = text("Planning sync with the whole team", { x: 2, y: 2, width: 200, height: 16 });
    const tile = item("QQuickItem", { x: 20, y: 580, width: 120, height: 40, clip: true }, [inTile]);
    const rows = list({ x: 0, y: 0, width: 1000, height: 600 }, [tile]);
    const f = findOverlaps(item("Agenda_QMLTYPE_5", { width: 1000, height: 700 }, [rows]), 1000, T, 80, scanOpts());
    assert.deepEqual(f.map(x => [x.kind, x.cut]), [["text cut off", "x"]]); // the tile's right edge, not the list's foot
});

test("the Calendar's short tile cut at its right edge is allowed (Teams does it); cut at its foot it isn't", () => {
    const line = text("Microsoft Teams Meeting", { x: 5, y: 1, width: 135, height: 14 });
    const tile = item("QQuickItem", { x: 240, y: 460, width: 60, height: 16, clip: true }, [line]);
    const grid = list({ x: 0, y: 0, width: 1184, height: 650 }, [tile]);
    const cal = item("CalendarView_QMLTYPE_9", { width: 1184, height: 650 }, [grid]);
    const opts = scanOpts();
    assert.deepEqual(findOverlaps(cal, 1184, T, 80, opts), []);
    assert.equal(opts.allowed.length, 1);
    assert.match(opts.allowed[0].reason, /calendar tile/);
    line.y = 10; line.width = 50; line.contentWidth = 50; // now cut at its foot only
    assert.deepEqual(findOverlaps(cal, 1184, T, 80, scanOpts()).map(x => [x.kind, x.cut]), [["text cut off", "y"]]);
});

test("a horizontal list cuts at its sides as it scrolls; a cut at its top or foot is across it", () => {
    const card = text("A card's caption", { x: 900, y: 10, width: 200, height: 16 });
    const strip = list({ x: 0, y: 100, width: 1000, height: 120, orientation: 1 }, [card]);
    assert.deepEqual(findOverlaps(item("Strip_QMLTYPE_6", { width: 1000, height: 700 }, [strip]), 1000, T, 80, scanOpts()), []);
    card.x = 40; card.y = 110;
    assert.deepEqual(findOverlaps(item("Strip_QMLTYPE_6", { width: 1000, height: 700 }, [strip]), 1000, T, 80, scanOpts()).map(x => x.kind),
        ["text runs past the side of a list"]);
});

test("children of a Row, Column or Layout drawn over each other", () => {
    const a = item("Button_QMLTYPE_8", { x: 0, y: 0, width: 80, height: 32 }), b = item("Button_QMLTYPE_8", { x: 70, y: 0, width: 80, height: 32 });
    const row = item("QQuickRowLayout", { x: 10, y: 10, width: 200, height: 32 }, [a, b]);
    const root = item("Toolbar_QMLTYPE_10", { width: 1000, height: 700 }, [row]);
    assert.deepEqual(findOverlaps(root, 1000, T, 80, scanOpts()).map(x => x.kind), ["layout items overlap"]);
    b.x = 88;
    assert.deepEqual(findOverlaps(root, 1000, T, 80, scanOpts()), []);
});

test("with the window's height: text below the window and a picture past its edge", () => {
    const t = text("Below the fold", { x: 10, y: 690, width: 120, height: 20 });
    const i = item("FluentIcon_QMLTYPE_7", { x: 990, y: 10, width: 20, height: 20 });
    const root = item("Main_QMLTYPE_1", { width: 1000, height: 700 }, [t, i]);
    assert.deepEqual(findOverlaps(root, 1000, T, 80, scanOpts()).map(x => x.kind).sort(), ["picture runs past the window", "text runs past the window"]);
    assert.deepEqual(findOverlaps(root, 1000, T).map(x => x.kind), []); // width only, text only, as before
});

test("an Image with no picture loaded paints nothing, so a placeholder icon in its place is fine", () => {
    const thumb = item("QQuickImage", { x: 0, y: 0, width: 120, height: 96, status: 2, paintedWidth: 0, paintedHeight: 0 });
    const placeholder = item("FluentIcon_QMLTYPE_7", { x: 44, y: 32, width: 32, height: 32 });
    const card = item("UrlPreviewCard_QMLTYPE_11", { width: 400, height: 200 }, [thumb, placeholder]);
    assert.deepEqual(findOverlaps(card, 400, T), []);
    Object.assign(thumb, { status: 1, paintedWidth: 120, paintedHeight: 96 }); // loaded, still under the icon
    assert.deepEqual(findOverlaps(card, 400, T).map(x => x.kind), ["picture over picture"]);
});

test("a text field scrolls its long text inside itself: no overflow", () => {
    const field = text("a long search that scrolls inside the box", { x: 10, y: 10, width: 120, height: 24, contentWidth: 300, cursorPosition: 41 });
    assert.deepEqual(findOverlaps(item("SearchBox_QMLTYPE_12", { width: 400, height: 100 }, [field]), 400, T, 80, scanOpts()), []);
});

test("under an app zoom (the content scaled to 60%) widths are in window pixels too", () => {
    // at 60%, x 900 is 540 in the window and the 100 px text 60 px: it ends at the 600 px window's edge;
    // an unscaled width (100) would put it past the edge
    const t = text("Settings", { x: 900, y: 10, width: 100, height: 20 });
    const content = item("Main_QMLTYPE_1", { width: 1000, height: 700, scale: 0.6 }, [t]);
    assert.deepEqual(findOverlaps(content, 600, T), []);
    t.x = 960; // now 576 + 60 = 636: past it
    assert.deepEqual(findOverlaps(content, 600, T).map(x => x.kind), ["text runs past the window"]);
});

test("a presence or count badge on an avatar's corner is allowed; a small icon in its middle isn't", () => {
    const avatar = item("QQuickImage", { x: 0, y: 0, width: 40, height: 40, status: 1, paintedWidth: 40, paintedHeight: 40 });
    const badge = item("FluentIcon_QMLTYPE_7", { x: 28, y: 28, width: 14, height: 14 });
    const opts = scanOpts();
    assert.deepEqual(findOverlaps(item("Avatar_QMLTYPE_13", { width: 400, height: 100 }, [avatar, badge]), 400, T, 80, opts), []);
    assert.match(opts.allowed[0].reason, /badge/);
    badge.x = 13; badge.y = 13;
    assert.deepEqual(findOverlaps(item("Avatar_QMLTYPE_13", { width: 400, height: 100 }, [avatar, badge]), 400, T, 80, scanOpts()).map(x => x.kind), ["picture over picture"]);
    assert.equal(badgeOnCorner({ a: { x: 0, y: 0, w: 40, h: 40 } }), false);
});

test("the Calendar allowance is for event content only: a toolbar label cut at its side is still reported", () => {
    const label = text("Work week of December 14", { x: 0, y: 2, width: 220, height: 20 });
    const bar = item("QQuickItem", { x: 300, y: 8, width: 120, height: 24, clip: true }, [label]);
    const cal = item("CalendarView_QMLTYPE_9", { width: 1184, height: 650 }, [bar]);
    assert.deepEqual(findOverlaps(cal, 1184, T, 80, scanOpts()).map(x => [x.kind, x.cut]), [["text cut off", "x"]]);
});

test("an icon sliding over an avatar's side isn't a badge: reported", () => {
    const avatar = item("QQuickImage", { x: 0, y: 0, width: 28, height: 28, status: 1, paintedWidth: 28, paintedHeight: 28 });
    const icon2 = item("FluentIcon_QMLTYPE_7", { x: 20, y: 4, width: 20, height: 20 }); // over the right side, mid-height
    const f = findOverlaps(item("PeopleRow_QMLTYPE_14", { width: 400, height: 100 }, [avatar, icon2]), 400, T, 80, scanOpts());
    assert.deepEqual(f.map(x => x.kind), ["picture over picture"]);
});

test("a flyout raised in the window (z > 0, opaque background) is its own layer; a plain panel over the messages isn't", () => {
    const msg = text("A message under the flyout", { x: 600, y: 200, width: 300, height: 20 });
    const name = text("OST Test 2", { x: 16, y: 40, width: 200, height: 20 });
    const back = item("QQuickRectangle", { x: 0, y: 0, width: 320, height: 500, color: { a: 1 } });
    const flyout = item("ParticipantsPane_QMLTYPE_15", { x: 580, y: 160, width: 320, height: 500, z: 2 }, [back, name]);
    const root = item("Conversation_QMLTYPE_12", { width: 1000, height: 700 }, [item("QQuickItem", { width: 1000, height: 700 }, [msg]), flyout]);
    assert.deepEqual(findOverlaps(root, 1000, T, 80, scanOpts()), []);
    flyout.z = 0; // not raised: what it paints over the message is reported (covered by its
    // background; not "text over text" under its name, which sits on that opaque background, TASK-1197)
    assert.deepEqual(findOverlaps(root, 1000, T, 80, scanOpts()).map(x => x.kind), ["text covered"]);
});

test("what an opaque fill hides isn't over what's drawn on that fill (TASK-1197: the participants flyout, the hover bar)", () => {
    // ti1197's light sweep (2026-12-26, its window picture kept): a long message's text runs on under
    // the participants flyout, whose FluentSurface hides it; the flyout's "People (2)" and avatars sit
    // on that surface. A person sees the flyout, not the message: covered, not text over text or picture.
    const msg = text("TL layout long: Lorem ipsum dolor sit amet", { x: 436, y: 167.8, width: 602.7, height: 80, wrapMode: 1 });
    const bg = fill({ width: 251.3, height: 150.4 }, 1);
    const surface = item("FluentSurface_QMLTYPE_9", { width: 251.3, height: 150.4 }, [item("QQuickRectangularShadow", { width: 251.3, height: 150.4 }), bg]);
    const people = text("People (2)", { x: 15.7, y: 17.7, width: 55.2, height: 16 });
    const avatar = item("QQuickImage", { x: 18.7, y: 44.7, width: 32, height: 32, status: 1, paintedWidth: 32, paintedHeight: 32 });
    const flyout = item("QQuickItem", { x: 1000.7, y: 149, width: 251.3, height: 150.4 }, [surface, people, avatar]);
    const root = item("Conversation_QMLTYPE_12", { width: 1268, height: 758 }, [msg, flyout]);
    const kinds = () => findOverlaps(root, 1268, T).map(x => x.kind);
    assert.deepEqual(kinds(), ["text covered"]);
    // Its background half see-through: the message shows under the name and the avatar, both reported.
    bg.color = { a: 0.5 };
    assert.deepEqual(kinds().sort(), ["text over picture", "text over text"]);
    // A fill that hides only part of where they cross lets the rest show: still reported.
    bg.color = { a: 1 }; bg.width = 30;
    assert.ok(kinds().includes("text over text"));
    // The hover bar over a message's timestamp: its icons sit on its opaque background.
    const stamp = text("12/8 7:23 PM", { x: 1125.9, y: 306.8, width: 70.1, height: 16 });
    const icon = item("FluentIcon_QMLTYPE_30", { x: 181, y: 6, width: 20, height: 20 });
    const bar = item("QQuickLoader", { x: 950, y: 292.8, width: 246, height: 32, z: 5 },
        [item("FluentSurface_QMLTYPE_50", { width: 246, height: 32 }, [fill({ width: 246, height: 32 }, 1), icon])]);
    const conv = item("Conversation_QMLTYPE_12", { width: 1268, height: 758 }, [stamp, bar]);
    assert.deepEqual(findOverlaps(conv, 1268, T).map(x => x.kind), ["text covered"]);
    // and two pictures, one hidden under the fill the other sits on, aren't picture over picture
    const under = item("QQuickImage", { x: 1131, y: 298.8, width: 20, height: 20, status: 1, paintedWidth: 20, paintedHeight: 20 });
    const conv2 = item("Conversation_QMLTYPE_12", { width: 1268, height: 758 }, [under, bar]);
    assert.deepEqual(findOverlaps(conv2, 1268, T).map(x => x.kind), ["picture covered"]);
});

test("a picture a list scrolls partly out of view at the window's top isn't past the window; one drawn past it is (Codex review)", () => {
    const thumb = item("QQuickImage", { x: 20, y: -40, width: 80, height: 80, status: 1, paintedWidth: 80, paintedHeight: 80 });
    const rows = list({ x: 0, y: 0, width: 400, height: 600 }, [thumb]);
    const root = item("Conversation_QMLTYPE_12", { width: 1000, height: 700 }, [rows]);
    assert.deepEqual(findOverlaps(root, 1000, T, 80, scanOpts()), []);
    // Not in a list, nothing hides its top: past the window.
    const loose = item("QQuickImage", { x: 20, y: -40, width: 80, height: 80, status: 1, paintedWidth: 80, paintedHeight: 80 });
    const root2 = item("Conversation_QMLTYPE_12", { width: 1000, height: 700 }, [loose]);
    assert.deepEqual(findOverlaps(root2, 1000, T, 80, scanOpts()).map(x => x.kind), ["picture runs past the window"]);
});

// Teams' live-meeting roster: 32 px avatars, each 10 px over the next
// (Conversation.qml's bandRoster, a Row with spacing -10).
const avatar = (x, size = 32) => item("Avatar_QMLTYPE_20", { x, y: 0, width: size, height: size },
    [item("QQuickImage", { x: 0, y: 0, width: size, height: size, status: 1, paintedWidth: size, paintedHeight: size })]);

test("a roster row's avatars stacked by its negative spacing are allowed; drawn further over each other they aren't (Codex review)", () => {
    const row = item("QQuickRow", { x: 600, y: 10, width: 76, height: 32, spacing: -10 }, [avatar(0), avatar(22), avatar(44)]);
    const root = item("Conversation_QMLTYPE_12", { width: 1000, height: 700 }, [row]);
    const opts = scanOpts();
    assert.deepEqual(findOverlaps(root, 1000, T, 80, opts), []);
    assert.deepEqual([...new Set(opts.allowed.map(x => x.kind))].sort(), ["layout items overlap", "picture over picture"]);
    assert.ok(opts.allowed.every(x => /negative spacing/.test(x.reason) && x.stack.spacing === -10 && x.stack.axis === "x"));
    // The third avatar at 34 instead of 44: 20 px over the second (22..54),
    // more than the row's spacing.
    row.children[2].x = 34;
    assert.deepEqual([...new Set(findOverlaps(root, 1000, T, 80, scanOpts()).map(x => x.kind))].sort(), ["layout items overlap", "picture over picture"]);
});

test("the same avatars in a row without negative spacing, or across two rows, are still reported", () => {
    const row = item("QQuickRow", { x: 600, y: 10, width: 76, height: 32, spacing: 0 }, [avatar(0), avatar(22)]);
    const root = item("Conversation_QMLTYPE_12", { width: 1000, height: 700 }, [row]);
    assert.deepEqual([...new Set(findOverlaps(root, 1000, T, 80, scanOpts()).map(x => x.kind))].sort(), ["layout items overlap", "picture over picture"]);
    // Two stacking rows over each other: their nearest common parent isn't a stack.
    const r1 = item("QQuickRow", { x: 600, y: 10, width: 54, height: 32, spacing: -10 }, [avatar(0)]);
    const r2 = item("QQuickRow", { x: 610, y: 10, width: 54, height: 32, spacing: -10 }, [avatar(0)]);
    const root2 = item("Conversation_QMLTYPE_12", { width: 1000, height: 700 }, [r1, r2]);
    assert.deepEqual(findOverlaps(root2, 1000, T, 80, scanOpts()).map(x => x.kind), ["picture over picture"]);
});

test("a Column or Rectangle a QML file gave extra properties (QQuickColumn_QML_361) is still checked as one (Codex review)", () => {
    const a = item("Button_QMLTYPE_8", { x: 0, y: 0, width: 80, height: 32 }), b = item("Button_QMLTYPE_8", { x: 0, y: 20, width: 80, height: 32 });
    const col = item("QQuickColumn_QML_361", { x: 10, y: 10, width: 80, height: 64 }, [a, b]);
    const t = text("Covered label", { x: 300, y: 300, width: 120, height: 20 });
    const fill = item("QQuickRectangle_QML_7", { x: 290, y: 295, width: 200, height: 40, color: { a: 1 } });
    const root = item("Toolbar_QMLTYPE_10", { width: 1000, height: 700 }, [col, t, fill]);
    const f = findOverlaps(root, 1000, T, 80, scanOpts());
    assert.deepEqual(f.map(x => x.kind).sort(), ["layout items overlap", "text covered"]);
    assert.equal(f.find(x => x.kind === "layout items overlap").layout, "QQuickColumn");
});

test("Teams' Chat counter badge (16x16 at the 24 px icon's x+14, y-4, over 10x12 of it) is allowed; deeper in it isn't", () => {
    const icon = item("FluentIcon_QMLTYPE_7", { x: 22, y: 56, width: 24, height: 24 });
    const badge = item("FluentIcon_QMLTYPE_7", { x: 36, y: 52, width: 16, height: 16 });
    const opts = scanOpts();
    assert.deepEqual(findOverlaps(item("AppRail_QMLTYPE_3", { width: 68, height: 700 }, [icon, badge]), 1000, T, 80, opts), []);
    assert.match(opts.allowed[0].reason, /badge/);
    badge.x = 32; badge.y = 56; // 14x16 of the icon: past the 50 % corner square
    assert.deepEqual(findOverlaps(item("AppRail_QMLTYPE_3", { width: 68, height: 700 }, [icon, badge]), 1000, T, 80, scanOpts()).map(x => x.kind), ["picture over picture"]);
});

test("a counter's pill (a fill 24.6x16) over 12x4 of a 24 px icon's corner is allowed; a wide bar over it isn't", () => {
    const icon = item("FluentIcon_QMLTYPE_7", { x: 22, y: 600, width: 24, height: 24 });
    const pill = item("QQuickRectangle", { x: 34, y: 588, width: 24.6, height: 16, color: { a: 1 } });
    const opts = scanOpts();
    assert.deepEqual(findOverlaps(item("MtmaHub_QMLTYPE_9", { width: 68, height: 700 }, [icon, pill]), 1000, T, 80, opts), []);
    assert.equal(opts.allowed[0].kind, "picture covered");
    pill.width = 40; // wider than a counter: a bar over the icon is still reported
    assert.deepEqual(findOverlaps(item("MtmaHub_QMLTYPE_9", { width: 68, height: 700 }, [icon, pill]), 1000, T, 80, scanOpts()).map(x => x.kind), ["picture covered"]);
});

test("a roster row's stack under an app zoom (200 %) is still allowed: its spacing is scaled like the overlap (Codex review)", () => {
    const row = item("QQuickRow", { x: 300, y: 10, width: 54, height: 32, spacing: -10 }, [avatar(0), avatar(22)]);
    const content = item("QQuickItem", { width: 500, height: 350, scale: 2 }, [row]);
    const root = item("Conversation_QMLTYPE_12", { width: 1000, height: 700 }, [content]);
    const opts = scanOpts();
    assert.deepEqual(findOverlaps(root, 1000, T, 80, opts), []);
    assert.ok(opts.allowed.length > 0 && opts.allowed.every(x => x.stack.px === 20));
    row.children[1].x = 12; // 20 local px over the first: past the spacing at any zoom
    assert.deepEqual([...new Set(findOverlaps(root, 1000, T, 80, scanOpts()).map(x => x.kind))].sort(), ["layout items overlap", "picture over picture"]);
});

test("under an app zoom (200 %) the badge and Calendar allowances keep their sizes in the app's pixels (Codex review)", () => {
    const icon = item("FluentIcon_QMLTYPE_7", { x: 22, y: 56, width: 24, height: 24 });
    const badge = item("FluentIcon_QMLTYPE_7", { x: 36, y: 52, width: 16, height: 16 });
    const rail = item("QQuickItem", { width: 340, height: 340, scale: 2 }, [item("AppRail_QMLTYPE_3", { width: 68, height: 300 }, [icon, badge])]);
    const opts = scanOpts();
    assert.deepEqual(findOverlaps(item("Main_QMLTYPE_1", { width: 1000, height: 700 }, [rail]), 1000, T, 80, opts), []);
    assert.equal(opts.allowed[0].zoom, 2);
    const line = text("Microsoft Teams Meeting", { x: 5, y: 1, width: 135, height: 14 });
    const tile = item("QQuickItem", { x: 140, y: 200, width: 60, height: 16, clip: true }, [line]);
    const grid = list({ x: 0, y: 0, width: 480, height: 320 }, [tile]);
    const cal = item("QQuickItem", { width: 500, height: 340, scale: 2 }, [item("CalendarView_QMLTYPE_9", { width: 480, height: 320 }, [grid])]);
    const copts = scanOpts();
    assert.deepEqual(findOverlaps(item("Main_QMLTYPE_1", { width: 1000, height: 700 }, [cal]), 1000, T, 80, copts), []);
    assert.match(copts.allowed[0].reason, /calendar tile/);
});

// The opacity rules (opts.opacity, Randy 2026-12-16: translucent popups,
// hover bars and sticky bars over a chat read as overlaps).
const fill = (props, a, children) => item("QQuickRectangle", Object.assign({ color: { a } }, props), children);
// A chat: a list of message rows, cut at its edges.
function chat() {
    const rows = [0, 1, 2, 3, 4, 5].map(i => text("Message " + i + " with enough words to be busy", { x: 20, y: 10 + i * 40, width: 400, height: 20 }));
    return { rows, view: list({ x: 0, y: 60, width: 1000, height: 560 }, rows) };
}
const popupOver = (under, menu, extra = []) => item("QQuickRootItem", { width: 1000, height: 700 },
    [item("Main_QMLTYPE_1", { width: 1000, height: 700 }, [under]), item("QQuickOverlay", { width: 1000, height: 700 }, extra.concat([menu]))]);
const opacityOpts = extra => scanOpts(Object.assign({ opacity: true }, extra));

test("a translucent popup over a chat is reported with its alpha; an opaque one isn't", () => {
    const { view } = chat();
    const back = fill({ width: 200, height: 120 }, 0.85);
    const menu = item("QQuickPopupItem", { x: 10, y: 60, width: 200, height: 120 }, [back, text("Pin", { x: 12, y: 10, width: 100, height: 20 })]);
    const root = popupOver(view, menu);
    const f = findOverlaps(root, 1000, T, 80, opacityOpts());
    assert.deepEqual(f.map(x => x.kind), ["translucent surface over text"]);
    assert.equal(f[0].alpha, 0.85);
    assert.equal(f[0].b.text.slice(0, 9), "Message 0");
    assert.equal(f[0].under, 3);
    // without the option, as before: a popup is a layer of its own
    assert.deepEqual(findOverlaps(root, 1000, T, 80, scanOpts()), []);
    back.color = { a: 1 };
    assert.deepEqual(findOverlaps(root, 1000, T, 80, opacityOpts()), []);
    // an opaque colour on a popup faded to 0.9 (its own opacity or an ancestor's) lets the chat through too
    menu.opacity = 0.9;
    const g = findOverlaps(root, 1000, T, 80, opacityOpts());
    assert.deepEqual(g.map(x => [x.kind, x.alpha, x.color, x.opacity]), [["translucent surface over text", 0.9, 1, 0.9]]);
});

test("a popup with no background at all over a chat is reported; one whose content hides it isn't", () => {
    const { view } = chat();
    const menuText = text("Pin", { x: 12, y: 100, width: 100, height: 20 });
    const menu = item("QQuickPopupItem", { x: 10, y: 60, width: 200, height: 120 }, [fill({ x: 0, y: 0, width: 200, height: 40 }, 1), menuText]);
    const root = popupOver(view, menu);
    const f = findOverlaps(root, 1000, T, 80, opacityOpts());
    assert.deepEqual(f.map(x => [x.kind, x.surface]), [["surface without a background over text", "popup"]]);
    // (the menu's own text over a message's is text over text, not this rule's: a fill under it all fixes both)
    menu.children[0].height = 120;
    assert.deepEqual(findOverlaps(root, 1000, T, 80, opacityOpts()), []);
});

test("a modal popup's scrim over the window is marked as one", () => {
    const { view } = chat();
    const menu = item("QQuickPopupItem", { x: 300, y: 200, width: 400, height: 200 }, [fill({ width: 400, height: 200 }, 1)]);
    const scrim = fill({ width: 1000, height: 700 }, 0.4);
    const f = findOverlaps(popupOver(view, menu, [scrim]), 1000, T, 80, opacityOpts({ allow: [] }));
    assert.deepEqual(f.map(x => [x.kind, x.alpha, x.scrim]), [["translucent surface over text", 0.4, true]]);
    // allowed at Teams' alpha for the theme (TASK-0806: 40 % in Light, 50 % in High contrast), not at others
    const allowed = [];
    assert.deepEqual(findOverlaps(popupOver(view, menu, [scrim]), 1000, T, 80, opacityOpts({ allowed, theme: "light" })), []);
    assert.match(allowed[0].reason, /colorBackgroundOverlay/);
    const hc = findOverlaps(popupOver(view, menu, [scrim]), 1000, T, 80, opacityOpts({ theme: "highContrast" }));
    assert.deepEqual(hc.map(x => [x.kind, x.alpha, x.teamsScrim]), [["translucent surface over text", 0.4, 0.5]]);
    scrim.color = { a: 0.5 };
    assert.deepEqual(findOverlaps(popupOver(view, menu, [scrim]), 1000, T, 80, opacityOpts({ theme: "highContrast" })), []);
    scrim.color = { a: 0.7 };
    assert.deepEqual(findOverlaps(popupOver(view, menu, [scrim]), 1000, T, 80, opacityOpts({ theme: "light" })).map(x => x.kind), ["translucent surface over text"]);
});

test("a sticky header in a list, over the rows scrolling under it, must be opaque", () => {
    const { view } = chat();
    // (as a ListView keeps its current section's label on top, z 2, painted after the rows)
    const sticky = item("SectionHeader_QMLTYPE_30", { x: 0, y: 5, width: 1000, height: 30, z: 2 },
        [fill({ width: 1000, height: 30 }, 0.7), text("Today", { x: 480, y: 6, width: 40, height: 18 })]);
    view.contentItem.children.push(sticky); sticky.parent = view.contentItem;
    const root = item("Conversation_QMLTYPE_12", { width: 1000, height: 700 }, [view]);
    const f = findOverlaps(root, 1000, T, 80, opacityOpts());
    assert.deepEqual(f.map(x => [x.kind, x.alpha, x.b.text.slice(0, 9)]), [["translucent surface over text", 0.7, "Message 0"]]);
    // opaque: raised over the rows (z 2, its background over all of it), covering them by design
    sticky.children[0].color = { a: 1 };
    assert.deepEqual(findOverlaps(root, 1000, T, 80, opacityOpts()), []);
    // no background at all: the message shows through beside the header's own text
    sticky.children[0].visible = false;
    assert.deepEqual(findOverlaps(root, 1000, T, 80, opacityOpts()).map(x => [x.kind, x.surface]), [["surface without a background over text", "in-list"]]);
});

test("a bar laid over the list (a later sibling) with a translucent background, and a fade over text", () => {
    const { view } = chat();
    const bar = item("ChatHeader_QMLTYPE_31", { x: 0, y: 40, width: 1000, height: 48 }, [fill({ width: 1000, height: 48 }, 0.92), text("OST Test 3", { x: 600, y: 14, width: 120, height: 20 })]);
    const root = item("Conversation_QMLTYPE_12", { width: 1000, height: 700 }, [view, bar]);
    const opts = opacityOpts({ surfaces: [] });
    const f = findOverlaps(root, 1000, T, 80, opts);
    assert.deepEqual(f.map(x => [x.kind, x.alpha]), [["translucent surface over text", 0.92]]);
    // listed for the pixel check: its box, alpha, its own text set aside, the message under it
    const s = opts.surfaces.find(x => x.kind === "over-list");
    assert.equal(s.alpha, 0.92);
    assert.deepEqual(s.box, { x: 0, y: 40, w: 1000, h: 48 });
    assert.deepEqual(s.own, [{ x: 600, y: 54, w: 120, h: 20 }]);
    assert.deepEqual(s.under, [{ x: 20, y: 70, w: 400, h: 18 }]);
    bar.children[0].color = { a: 1 };
    assert.deepEqual(findOverlaps(root, 1000, T, 80, opacityOpts()).map(x => x.kind), ["text covered"]);
    // a fade: a gradient from clear to the page's colour over the list's top, where Teams draws none
    bar.visible = false;
    const fade = item("QQuickRectangle", { x: 0, y: 60, width: 1000, height: 40, color: { a: 1 },
        gradient: { orientation: 2, stops: [{ position: 0, color: { a: 1 } }, { position: 1, color: { a: 0 } }] } });
    root.children.push(fade); fade.parent = root;
    const g = findOverlaps(root, 1000, T, 80, opacityOpts());
    assert.deepEqual(g.map(x => [x.kind, x.gradient, x.b.text.slice(0, 9)]), [["translucent surface over text", true, "Message 0"]]);
    // (the least over the message's glyphs, y 70 to 90 of a fade from 60 to 100)
    assert.equal(g[0].alpha, 0.25);
});

test("a list that doesn't clip draws its rows past its top over the header (as it overshoots)", () => {
    const { rows, view } = chat();
    view.clip = false;
    const header = fill({ x: 0, y: 0, width: 1000, height: 60 }, 1, [text("OST Test 3", { x: 600, y: 20, width: 120, height: 20 })]);
    const root = item("Conversation_QMLTYPE_12", { width: 1000, height: 700 }, [header, view]);
    assert.deepEqual(findOverlaps(root, 1000, T, 80, opacityOpts()), []);
    rows[0].y = -40; // pulled past the top
    const f = findOverlaps(root, 1000, T, 80, opacityOpts());
    assert.deepEqual(f.map(x => [x.kind, x.list]), [["text drawn past its list", "QQuickListView"]]);
    view.clip = true;
    assert.deepEqual(findOverlaps(root, 1000, T, 80, opacityOpts()), []);
});

test("a banner floating over a page that scrolls is reported even when opaque (the field agent's Settings banner)", () => {
    const { view } = chat();
    view.contentHeight = 2000;
    const banner = item("StatusBar_QMLTYPE_40", { x: 0, y: 596, width: 1000, height: 24 }, [fill({ width: 1000, height: 24 }, 1), text("Can't connect", { x: 12, y: 4, width: 120, height: 16 })]);
    const root = item("Main_QMLTYPE_1", { width: 1000, height: 700 }, [view, banner]);
    const f = findOverlaps(root, 1000, T, 80, opacityOpts());
    assert.deepEqual(f.map(x => [x.kind, x.list, x.overlap]), [["surface over a list", "QQuickListView", { w: 1000, h: 24 }]]);
    // a list whose content all fits doesn't pass under it
    view.contentHeight = 400;
    assert.deepEqual(findOverlaps(root, 1000, T, 80, opacityOpts()), []);
    // placed below the list, nothing to say
    view.contentHeight = 2000; banner.y = 620;
    assert.deepEqual(findOverlaps(root, 1000, T, 80, opacityOpts()), []);
});

test("a raised flyout over the messages (z > 0, opaque) is a popup in all but name: not a surface over a list", () => {
    const { view } = chat();
    view.contentHeight = 2000;
    const pane = item("ParticipantsPane_QMLTYPE_15", { x: 600, y: 80, width: 250, height: 150, z: 2 }, [fill({ width: 250, height: 150 }, 1), text("People (2)", { x: 16, y: 16, width: 100, height: 18 })]);
    const holder = item("QQuickItem", { width: 1000, height: 700 }, [pane]);
    const root = item("Conversation_QMLTYPE_12", { width: 1000, height: 700 }, [view, holder]);
    assert.deepEqual(findOverlaps(root, 1000, T, 80, opacityOpts()), []);
    pane.z = 0; // laid flat over the list: content scrolls under it and is cut
    assert.ok(findOverlaps(root, 1000, T, 80, opacityOpts()).some(f => f.kind === "surface over a list"));
});

test("a raised flyout whose background is a FluentSurface (shadows, then a fill over it all) is a popup in all but name too", () => {
    // (the participants flyout: Item { z: 50; FluentSurface { anchors.fill: parent } ... }, reported as
    // a surface over the messages in the 2026-12-17 re-sweep's transitions)
    const { view } = chat();
    view.contentHeight = 2000;
    const shadow = item("QQuickRectangularShadow", { x: 0, y: 0, width: 251, height: 150 });
    const bg = fill({ width: 251, height: 150 }, 1);
    const surface = item("FluentSurface_QMLTYPE_9", { width: 251, height: 150 }, [shadow, bg]);
    const pane = item("QQuickItem", { x: 600, y: 80, width: 251, height: 150, z: 50 }, [surface, text("People (2)", { x: 16, y: 16, width: 100, height: 18 })]);
    const root = item("Conversation_QMLTYPE_12", { width: 1000, height: 700 }, [view, pane]);
    assert.deepEqual(findOverlaps(root, 1000, T, 80, opacityOpts()), []);
    bg.color = { r: 1, g: 1, b: 1, a: 0.5 }; // its background half see-through: not a raised panel, reported
    assert.ok(findOverlaps(root, 1000, T, 80, opacityOpts()).some(f => f.kind === "surface over a list"));
    bg.color = { r: 1, g: 1, b: 1, a: 1 }; pane.z = 0; // laid flat over the list: reported
    assert.ok(findOverlaps(root, 1000, T, 80, opacityOpts()).some(f => f.kind === "surface over a list"));
});

test("a flyout named in FLYOUT_LAYERS on an opaque FluentSurface is a layer of its own; a see-through one, an unnamed one and the hover bar are still compared (TASK-1197)", () => {
    const msg = () => text("TL layout long: Lorem ipsum dolor sit amet", { x: 436, y: 167.8, width: 602.7, height: 80, wrapMode: 1 });
    const flyout = (name, a) => {
        const bg = fill({ width: 251.3, height: 150.4 }, a);
        const surface = item("FluentSurface_QMLTYPE_9", { width: 251.3, height: 150.4 }, [item("QQuickRectangularShadow", { width: 251.3, height: 150.4 }), bg]);
        return item("QQuickItem", { objectName: name, x: 1000.7, y: 149, width: 251.3, height: 150.4, z: 50 },
            [surface, text("People (2)", { x: 15.7, y: 17.7, width: 55.2, height: 16 })]);
    };
    const scan = f => findOverlaps(item("Conversation_QMLTYPE_12", { width: 1268, height: 758 }, [msg(), f]), 1268, T, 80, scanOpts()).map(x => x.kind);
    // The participants flyout covers the message by design, as Teams' People flyout: nothing reported.
    assert.deepEqual(scan(flyout("participantsFlyout", 1)), []);
    // Its background see-through (0.9): the message shows under it, reported.
    assert.ok(scan(flyout("participantsFlyout", 0.9)).includes("text over text"));
    // Not named in the list: still compared, its cover is "text covered".
    assert.deepEqual(scan(flyout("someFlyout", 1)), ["text covered"]);
    // The hover bar over a message's text stays compared (it can sit on text someone needs).
    const bar = item("QQuickLoader", { x: 503, y: 466, width: 246, height: 32, z: 5 },
        [item("FluentSurface_QMLTYPE_50", { width: 246, height: 32 }, [item("QQuickRectangularShadow", { width: 246, height: 32 }), fill({ width: 246, height: 32 }, 1)])]);
    const body = text("TASK-0492.01 idle check b52 m1 09:12:33", { x: 476, y: 470, width: 300, height: 20 });
    assert.deepEqual(findOverlaps(item("Conversation_QMLTYPE_12", { width: 1000, height: 700 }, [body, bar]), 1000, T, 80, scanOpts()).map(f => f.kind), ["text covered"]);
    // Checks inside the layer stay: two of its own texts over each other are still text over text,
    // and so is its text past the window's edge.
    const f = flyout("participantsFlyout", 1);
    f.children.push(text("OST Test 3", { x: 15.7, y: 20, width: 80, height: 16 })); f.children[2].parent = f;
    assert.ok(scan(f).includes("text over text"));
    const g = flyout("participantsFlyout", 1); g.x = 1200;
    assert.ok(scan(g).includes("text runs past the window"));
});

test("the scan never reads a Rectangle's border itself when given a reader (TASK-0877, QTBUG-137166)", () => {
    // Reading QML's `border` makes the rectangle's pen, and Qt then draws it as an opaque black box
    // once its colour goes fully transparent: the scan's own reads turned a hover card's row black.
    const { view } = chat();
    const reads = [];
    const outline = item("QQuickRectangle", { width: 200, height: 120, color: { a: 0 }, radius: 4, gradient: null });
    const hoverFill = item("QQuickRectangle", { x: 0, y: 30, width: 200, height: 32, color: { a: 0 }, radius: 0, gradient: null });
    for (const r of [outline, hoverFill])
        Object.defineProperty(r, "border", { enumerable: true, get() { reads.push(r); return { width: r === outline ? 1 : 1, color: { a: 1 } }; } });
    const menu = item("QQuickPopupItem", { x: 10, y: 60, width: 200, height: 120 }, [outline, hoverFill, text("Pin", { x: 12, y: 100, width: 100, height: 20 })]);
    // the reader (WindowTool.rectBorder in OST): the outline has a border, the hover fill has none
    const borderOf = it => it === outline ? { width: 1, color: { a: 1 } } : null;
    const surfaces = [];
    const f = findOverlaps(popupOver(view, menu), 1000, T, 80, opacityOpts({ surfaces, borderOf }));
    assert.equal(reads.length, 0, "the scan read `border` directly");
    // the outline is still found through the reader: masked as edges, as without one
    assert.deepEqual(f.map(x => [x.kind, x.surface]), [["surface without a background over text", "popup"]]);
    assert.deepEqual(surfaces.find(s => s.kind === "popup").own.filter(o => !o.edge).length, 1);
    // without a reader (plain objects, as in the other tests) the property is read
    findOverlaps(popupOver(chat().view, menu), 1000, T, 80, opacityOpts());
    assert.ok(reads.length > 0);
});

test("a popup's translucent scroll bar over its own opaque background shows nothing of what's under the popup", () => {
    const { view } = chat();
    const bar = fill({ x: 190, y: 0, width: 6, height: 120 }, 0.75);
    const menu = item("QQuickPopupItem", { x: 10, y: 60, width: 200, height: 120 }, [fill({ width: 200, height: 120 }, 1), bar]);
    assert.deepEqual(findOverlaps(popupOver(view, menu), 1000, T, 80, opacityOpts()), []);
    // without the background under it, the chat shows through the bar (and the popup has none)
    menu.children[0].visible = false;
    const kinds = findOverlaps(popupOver(view, menu), 1000, T, 80, opacityOpts()).map(f => f.kind);
    assert.ok(kinds.includes("translucent surface over text"), kinds.join());
});

test("the hover bar (246 x 32) over a message's header line is allowed, as Teams' (TASK-0852); over the message text it isn't", () => {
    const header = text("OST Test 3  Monday 9:12 AM", { x: 460, y: 444, width: 154, height: 16 });
    const body = text("TASK-0492.01 idle check b52 m1 09:12:33", { x: 476, y: 470, width: 300, height: 20 });
    // (as Conversation.qml holds it: a Loader at z 5, the bar's FluentSurface in it)
    const bar = item("QQuickLoader", { x: 503, y: 430, width: 246, height: 32, z: 5 },
        [item("FluentSurface_QMLTYPE_50", { width: 246, height: 32 }, [fill({ width: 246, height: 32 }, 1)])]);
    const conv = item("Conversation_QMLTYPE_12", { width: 1000, height: 700 }, [header, body, bar]);
    const allowed = [];
    assert.deepEqual(findOverlaps(conv, 1000, T, 80, scanOpts({ allowed })), []);
    assert.match(allowed[0].reason, /TASK-0852/);
    bar.y = 466; // down over the message's own text
    assert.deepEqual(findOverlaps(conv, 1000, T, 80, scanOpts()).map(f => f.kind), ["text covered"]);
});

test("a cut long message's See more fade over its own text is allowed, as Teams fades it (TASK-0515, Codex review)", () => {
    const body = text("A long message cut at 220 px, its last lines fading out", { x: 40, y: 300, width: 400, height: 220, wrapMode: 1 });
    const fade = item("QQuickRectangle", { x: 40, y: 440, width: 400, height: 80, color: { a: 1 },
        gradient: { orientation: 2, stops: [{ position: 0, color: { a: 0 } }, { position: 1, color: { a: 1 } }] } });
    const conv = item("Conversation_QMLTYPE_12", { width: 1000, height: 700 }, [body, fade]);
    const allowed = [], surfaces = [];
    assert.deepEqual(findOverlaps(conv, 1000, T, 80, opacityOpts({ allowed, surfaces })), []);
    assert.match(allowed[0].reason, /TASK-0515/);
    // its pixel check isn't failed either: the surface carries the allowance
    assert.match(surfaces.find(s => s.kind === "fill").allowed, /TASK-0515/);
    // upside down (opaque at the top) or another height, it's no See more fade
    fade.gradient.stops = [{ position: 0, color: { a: 1 } }, { position: 1, color: { a: 0 } }];
    assert.deepEqual(findOverlaps(conv, 1000, T, 80, opacityOpts()).map(f => f.kind), ["translucent surface over text"]);
});

test("a scrim at Teams' alpha carries its allowance to the pixel check; a shadow isn't the surface's own content (Codex review)", () => {
    const { view } = chat();
    const shadow = item("QQuickRectangularShadow", { x: -8, y: -8, width: 416, height: 216 });
    const menu = item("QQuickPopupItem", { x: 300, y: 200, width: 400, height: 200 }, [shadow, fill({ width: 400, height: 200 }, 1), text("Leave the chat?", { x: 16, y: 16, width: 200, height: 20 })]);
    const scrim = fill({ width: 1000, height: 700 }, 0.4);
    const surfaces = [];
    findOverlaps(popupOver(view, menu, [scrim]), 1000, T, 80, opacityOpts({ theme: "light", surfaces }));
    assert.match(surfaces.find(s => s.kind === "fill").allowed, /scrim/);
    // the popup's own content is its text; its shadow (behind it) isn't masked out of its background
    const pop = surfaces.find(s => s.kind === "popup");
    if (pop) assert.deepEqual(pop.own, [{ x: 316, y: 216, w: 200, h: 20 }]);
});

test("an outlined popup with no background still lets the chat through (Codex review)", () => {
    const { view } = chat();
    // (a full-size rectangle with a 1 px border and a clear colour: an outline, no fill)
    const outline = item("QQuickRectangle", { width: 200, height: 120, color: { a: 0 }, border: { width: 1, color: { a: 1 } }, radius: 4, gradient: null });
    const menu = item("QQuickPopupItem", { x: 10, y: 60, width: 200, height: 120 }, [outline, text("Pin", { x: 12, y: 100, width: 100, height: 20 })]);
    const surfaces = [];
    const f = findOverlaps(popupOver(view, menu), 1000, T, 80, opacityOpts({ surfaces }));
    assert.deepEqual(f.map(x => [x.kind, x.surface]), [["surface without a background over text", "popup"]]);
    // and its outline is masked as edges only, so the pixel check still measures inside it
    assert.deepEqual(surfaces.find(s => s.kind === "popup").own.filter(o => !o.edge).length, 1); // (its own text)
});

// The reaction picker's tabs (EmojiPanel.qml): each icon a 20 x 40 sprite of two states, one over
// the other, in a 20 x 20 clip that shows the top one (TASK-1219).
function categoryTab(img = {}, clip = {}) {
    const sprite = item("QQuickImage", Object.assign({ width: 20, height: 40, status: 1 }, img));
    const icon = item("CategoryIcon_QMLTYPE_40", Object.assign({ x: 3.6, y: 11.7, width: 20, height: 20, clip: true }, clip), [sprite]);
    return item("EmojiPanel_QMLTYPE_41", { x: 800, y: 40, width: 317, height: 372 },
        [item("QQuickRectangle", { x: 8.7, y: 324.3, width: 27.3, height: 43.3, color: { a: 0 } }, [icon])]);
}
const cutsOf = (panel, extra) => findOverlaps(item("Main_QMLTYPE_1", { width: 1268, height: 758 }, [panel]), 1268, T, 80, scanOpts(extra)).map(f => [f.kind, f.cut]);

test("a two-state icon clipped to its top state isn't a picture cut off (TASK-1219)", () => {
    const allowed = [];
    assert.deepEqual(cutsOf(categoryTab(), { allowed }), []);
    assert.match(allowed[0].reason, /two-state icon/);
    // under an app zoom too
    const tab = categoryTab();
    tab.x = 100; tab.y = -20;
    assert.deepEqual(cutsOf(item("QQuickItem", { width: 634, height: 379, scale: 2 }, [tab])), []);
});

test("an image cut anywhere else is still a picture cut off (TASK-1219)", () => {
    const cut = (img, clip) => cutsOf(categoryTab(img, clip));
    // its lower state on show, or a part of each
    assert.deepEqual(cut({ y: -20 }), [["picture cut off", "y"]]);
    assert.deepEqual(cut({ y: -10 }), [["picture cut off", "y"]]);
    // not exactly two states tall: an icon whose foot is cut
    assert.deepEqual(cut({ height: 24 }), [["picture cut off", "y"]]);
    assert.deepEqual(cut({ height: 39 }), [["picture cut off", "y"]]);
    // a clip that also shows a strip of the state below, or cuts the top one
    assert.deepEqual(cut({}, { height: 24 }), [["picture cut off", "y"]]);
    assert.deepEqual(cut({}, { height: 16 }), [["picture cut off", "y"]]);
    // cut at its side as well
    assert.deepEqual(cut({ x: 4 }), [["picture cut off", "xy"]]);
    assert.deepEqual(cut({ width: 30 }), [["picture cut off", "xy"]]);
    // a square photo in a clip half its height: no two states
    assert.deepEqual(cut({ width: 40 }, { width: 40 }), [["picture cut off", "y"]]);
    // the tab itself cut by the panel: the state on show isn't whole
    const tab = categoryTab();
    tab.height = 345; tab.clip = true;
    assert.deepEqual(cutsOf(tab), [["picture cut off", "y"]]);
});

test("a section of a popup's list on the popup's opaque background isn't bare over the window's content (TASK-1219)", () => {
    // The chat header's Audio call, More call options, Start a group chat and Find in chat, where
    // the scan found them: under the reaction picker's Recent section, hidden by its background.
    const header = [[1071, 105, 20], [1097, 107, 16], [1121, 105, 20], [1167, 105, 20]]
        .map(([x, y, w]) => item("FluentIcon_QMLTYPE_7", { x, y, width: w, height: w }));
    const conv = item("Conversation_QMLTYPE_12", { width: 1268, height: 758 }, header);
    // Recent: its heading and the skin-tone dots, no fill of its own, crossing a section painted before it
    const dot = x => fill({ x, y: 48, width: 5, height: 5 }, 1);
    const people = item("QQuickItem", { y: 60, width: 317, height: 200 }, []);
    const recent = item("QQuickItem", { width: 317, height: 113 }, [text("Recent", { x: 16, y: 10, width: 48, height: 20 }), dot(56.3), dot(148.3), dot(286.3)]);
    const sections = list({ y: 56, width: 317, height: 264 }, [people, recent]);
    const back = fill({ width: 317, height: 372 }, 1);
    const picker = item("QQuickPopupItem", { x: 900, y: 40, width: 317, height: 372 },
        [item("FluentSurface_QMLTYPE_50", { width: 317, height: 372 }, [back]), item("EmojiPanel_QMLTYPE_41", { width: 317, height: 372 }, [sections])]);
    const root = popupOver(conv, picker);
    const found = () => findOverlaps(root, 1268, T, 80, opacityOpts()).map(f => [f.kind, f.surface, f.under]);
    assert.deepEqual(found(), []);
    // The background see-through: the header does show, under the section as well.
    back.color = { a: 0.9 };
    assert.deepEqual(found().find(k => k[1] === "in-list"), ["surface without a background over picture", "in-list", 4]);
    // Opaque again, but the section over a heading of its own list: that shows through it.
    back.color = { a: 1 };
    const heading = text("People", { x: 200, y: 2, width: 60, height: 20 });
    people.children.push(heading); heading.parent = people;
    recent.children[2].y = 90;
    assert.deepEqual(found(), [["surface without a background over text", "in-list", 1]]);
});
