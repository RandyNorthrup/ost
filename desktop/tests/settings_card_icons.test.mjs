// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Settings' cards (desktop/qml/SettingsView.qml): each names an icon that is
// there, and those Teams draws another way than OST did have Teams' (TASK-0682;
// Teams 26304.1215 on testpc1, 2026-12-12, matched by the icons' path data).
// `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";

const at = (p) => new URL(`../${p}`, import.meta.url);
const view = readFileSync(at("qml/SettingsView.qml"), "utf8");
const cards = [...view.matchAll(/\bicon: "([a-z0-9-]+)"[;,] title: qsTr\("([^"]+)"\)/g)].map((m) => ({ icon: m[1], title: m[2] }));

const TEAMS = {
    Meeting: "calendar-20",
    "Time zone": "calendar-clock-20",
    Translation: "translate-20",
    "Out of office": "arrow-circle-left-20",
    "Use Enter or Spacebar to show content": "arrow-enter-left-20",
    "Efficiency mode": "leaf-one-20",
    "Skin tone preference": "thumb-like-20",
    "Viewing chats, teams, and channels": "app-generic-20",
    "Automatically follow threads in channels": "chat-multiple-checkmark-20",
    Compose: "edit-20",
    "Read receipts": "receipt-20",
    "In post channels, show recent activity": "people-team-20",
    "Suggested replies": "arrow-reply-20",
    "Replies to followed threads and posts": "chat-multiple-checkmark-20",
    Presence: "people-20",
    "Do not disturb": "alert-snooze-20",
    "Blocked contacts": "book-contacts-20",
    Surveys: "form-20",
    "Identify me in attendance reports": "document-text-20",
    "Keyboard shortcut to unmute": "alert-off-20",
    "Sign language mode": "hand-multiple-stack-20",
    "Video settings": "video-person-sparkle-20",
    "Out-of-office voicemail": "voicemail-20",
    "File previews": "glasses-20",
};

test("every card's icon is there", () => {
    assert.ok(cards.length > 80, `${cards.length} cards found`);
    for (const c of cards) assert.ok(existsSync(at(`assets/icons/${c.icon}.svg`)), `${c.title}: ${c.icon}`);
});

test("the cards have Teams' icons", () => {
    for (const [title, icon] of Object.entries(TEAMS)) {
        const found = cards.filter((c) => c.title === title);
        assert.ok(found.length > 0, `no card ${title}`);
        for (const c of found) assert.equal(c.icon, icon, title);
    }
});

test("the six skin tones have a swatch each, no two alike", () => {
    const swatches = [0, 1, 2, 3, 4, 5].map((i) => readFileSync(at(`assets/settings/skin-tone-${i}.svg`), "utf8"));
    const colours = swatches.map((s) => [...s.matchAll(/stop-color="(#[0-9A-F]{6})"/g)].map((m) => m[1]).join());
    assert.ok(colours.every((c) => c.length > 6), colours.join(" | "));
    assert.equal(new Set(colours).size, 6);
});
