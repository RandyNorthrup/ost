// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// The chat list's keyboard rows (desktop/qml/chat_nav.js, TASK-0599), with
// Node's own test runner: `node --test desktop/tests/`. Teams' tree, as
// measured on Teams web 2026-12-09: section headers at level 1, their rows
// at level 2, a team's channels at level 3.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import vm from "node:vm";

const SOURCE = readFileSync(new URL("../qml/chat_nav.js", import.meta.url), "utf8")
    .replace(/^\.pragma library\s*$/m, "");
const lib = {};
vm.runInNewContext(SOURCE + "\nObject.assign(out, { rows, channelNavId });", { out: lib });
const { rows } = lib;

const fav = { id: "f-fav", kind: "Favorites", expanded: true };
const chats = { id: "f-chats", kind: "RecentChats", expanded: true };
const tc = { id: "f-tc", kind: "TeamsAndChannels", expanded: true };
const general = { id: "19:gen@thread.tacv2", name: "General" };
const team = { id: "t1", name: "OST Test Team", channels: [general, { id: "19:c2@thread.tacv2", name: "OST test channel 2" }] };
const state = over => Object.assign({
    showCopilot: true, pane: "combined", personal: false, hasRequests: false, filtered: false, teamsFolded: false,
    labels: { copilot: "Copilot", requests: "Requests", seeMore: "See more", seeAllTeams: "See all your teams", seeAllChannels: "See all channels", joinCommunities: "Join communities", newMessage: "New message" },
    sectionKey: f => f.id, folderTitle: f => f.kind, teamOpen: () => true,
    sections: [
        { folder: fav, rows: [{ type: "chat", chat: { id: "c-self", name: "OST Test 3 (You)" } }, { type: "channel", channel: general, team }] },
        { folder: chats, rows: [{ type: "chat", chat: { id: "c-2", name: "OST Test 2" } }, { type: "seeMore", kind: "RecentChats" }] },
        { folder: tc, rows: [{ type: "team", team }, { type: "seeAllTeams" }] },
    ],
}, over);

test("the tree's rows, levels and parents", () => {
    const r = rows(state({}));
    assert.deepEqual(Array.from(r, x => x.id), ["copilot", "sec:f-fav", "c-self", "19:gen@thread.tacv2@f-fav", "sec:f-chats", "c-2",
        "seeMore:RecentChats", "sec:f-tc", "team:t1", "19:gen@thread.tacv2", "19:c2@thread.tacv2", "seeAllTeams"]);
    assert.deepEqual(Array.from(r, x => x.level), [1, 1, 2, 2, 1, 2, 2, 1, 2, 3, 3, 2]);
    assert.equal(r.find(x => x.id === "19:c2@thread.tacv2").parent, "team:t1");
    assert.equal(r.find(x => x.id === "c-2").parent, "sec:f-chats");
});

test("a channel in a section and under its team are two rows with one conversation", () => {
    const r = rows(state({})).filter(x => x.cid === general.id);
    assert.equal(r.length, 2);
    assert.notEqual(r[0].id, r[1].id);
});

test("folded sections and teams leave their rows out", () => {
    const r = rows(state({ teamOpen: () => false, sections: state({}).sections.map(s => s.folder === chats ? { folder: Object.assign({}, chats, { expanded: false }), rows: s.rows } : s) }));
    const ids = Array.from(r, x => x.id);
    assert.ok(!ids.includes("c-2"));
    assert.ok(!ids.includes("19:c2@thread.tacv2"));
    assert.equal(r.find(x => x.id === "sec:f-chats").open, false);
    assert.equal(r.find(x => x.id === "team:t1").open, false);
});

test("no Copilot row in the Teams app's list", () => {
    assert.ok(!rows(state({ pane: "teams" })).some(x => x.id === "copilot"));
});

test("See all channels follows a team with hidden channels, not while filtered", () => {
    const hiddenTeam = Object.assign({}, team, { someHidden: true });
    const secs = state({}).sections.map(s => s.folder === tc ? { folder: tc, rows: [{ type: "team", team: hiddenTeam }] } : s);
    const ids = Array.from(rows(state({ sections: secs })), x => x.id);
    assert.equal(ids[ids.indexOf("19:c2@thread.tacv2") + 1], "seeAllChannels:t1");
    assert.ok(!rows(state({ sections: secs, filtered: true })).some(x => x.kind === "seeAllChannels"));
    assert.ok(!rows(state({})).some(x => x.kind === "seeAllChannels"));
});
