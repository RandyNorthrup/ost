// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// A picked bot's command menu and its Settings item (desktop/qml/bot_menu.mjs,
// TASK-0436), as Teams 26304's bot input menu builds it (930187 `In`,
// 627711). `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import * as M from "../qml/bot_menu.mjs";

const texts = { title: "Settings", description: "Reconfigure bot settings" };
const forms = { commands: [{ title: "Help", description: "Get quick answers" }, { title: "Your question?", description: "Example" }] };
const standup = { commands: [{ title: "help", description: "Tips" }], configuration: { fetchTask: true } };

test("a bot with a configuration ends its commands with Teams' Settings", () => {
    assert.deepEqual(M.rows(standup, "", true, texts), [
        { kind: "command", key: "0", name: "help", mail: "Tips" },
        { kind: "command", key: "settings", settings: true, name: "Settings", mail: "Reconfigure bot settings" },
    ]);
    // Teams pushes Settings whatever is typed after the bot.
    assert.deepEqual(M.rows(standup, "zz", true, texts).map(r => r.name), ["Settings"]);
    assert.deepEqual(M.rows(standup, "He", true, texts).map(r => r.name), ["help", "Settings"]);
});

test("rows with one name have keys of their own, the same whatever is typed", () => {
    const same = { commands: [{ title: "Vote" }, { title: "Settings" }, { title: "Help" }, { title: "Help" }], configuration: { fetchTask: true } };
    assert.deepEqual(M.rows(same, "", true, texts).map(r => r.key), ["0", "1", "2", "3", "settings"]);
    assert.deepEqual(M.rows(same, "he", true, texts).map(r => r.key), ["2", "3", "settings"]);
});

test("no Settings without a configuration or with ECS enableBotConfiguration off", () => {
    assert.deepEqual(M.rows(forms, "", true, texts).map(r => r.name), ["Help", "Your question?"]);
    assert.deepEqual(M.rows(forms, "y", true, texts).map(r => r.name), ["Your question?"]);
    assert.deepEqual(M.rows(standup, "", false, texts).map(r => r.name), ["help"]);
    assert.deepEqual(M.rows(null, "", true, texts), []);
});

test("a configurable bot with no commands still opens its menu", () => {
    const only = { commands: [], configuration: { taskInfo: { url: "https://x/c" } } };
    assert.equal(M.opens(only, true), true);
    assert.equal(M.opens(only, false), false);
    assert.equal(M.opens({ commands: [] }, true), false);
    assert.equal(M.opens(forms, false), true);
    assert.deepEqual(M.rows(only, "", true, texts).map(r => r.name), ["Settings"]);
});

test("Settings asks the bot or opens the configuration's page", () => {
    assert.deepEqual(M.launch({ fetchTask: true }), { kind: "fetch" });
    assert.deepEqual(M.launch({ taskInfo: { url: "https://x/c", width: 400 } }), { kind: "page", taskInfo: { url: "https://x/c", width: 400 } });
    assert.equal(M.launch({ fetchTask: false }), null);
    assert.equal(M.launch(null), null);
});

test("the bot's config answer opens its page, shows its message or closes", () => {
    const page = { title: "Configure", url: "https://x/p", width: 500, height: 400 };
    assert.deepEqual(M.answer({ config: { type: "continue", value: page } }), { kind: "page", taskInfo: page });
    assert.deepEqual(M.answer({ config: { type: "message", value: "Saved" } }), { kind: "message", text: "Saved" });
    assert.deepEqual(M.answer({ errorCode: "x" }), { kind: "error" });
    assert.deepEqual(M.answer({}), { kind: "done" });
    assert.deepEqual(M.answer(null), { kind: "done" });
});

test("Settings doesn't depend on the bot's installation state, as Teams", () => {
    // Teams' bot input menu (930187 `In`) reads the bot from the
    // conversation's app entitlements whatever their state and checks only
    // ECS enableBotConfiguration, the scope and the configuration (627711
    // `r8`): SurveyMonkey, not installed in OST Test Team, opens its
    // command menu there (Teams on the web as ost-test1, 2026-12-07).
    for (const state of ["Installed", "NotInstalled", "PreConsented"]) {
        const rows = M.rows(Object.assign({ state }, standup), "", true, texts);
        assert.equal(rows[rows.length - 1].settings, true, state);
    }
});
