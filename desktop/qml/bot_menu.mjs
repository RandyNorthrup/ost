// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// A picked bot's command menu (Teams' bot input menu, 930187 `In`, Teams
// 26304; TASK-0427, TASK-0436). Node tests: desktop/tests/bot_menu.test.mjs.

/// Whether picking `bot` opens its menu: it has commands for the scope,
/// or (ECS extensibility enableBotConfiguration, `configEnabled`) a
/// configuration Teams offers there.
export function opens(bot, configEnabled) {
    return !!bot && ((bot.commands || []).length > 0 || (!!configEnabled && !!bot.configuration));
}

/// The menu's rows for what's typed after the bot (`query`): its commands
/// that start with it (`{kind: "command", key, name, mail}`; two may have
/// one name, so `key` is the command's place in the bot's list), then, for a
/// bot with a configuration, Teams' Settings item whatever is typed (`In`
/// pushes it after the commands without checking the query), with
/// `settings: true`. `texts` holds the Settings item's title and
/// description (extensibility bot_configuration_settings_option_title and
/// _description: "Settings", "Reconfigure bot settings").
export function rows(menu, query, configEnabled, texts) {
    if (!menu) return [];
    const ql = String(query || "").replace(/\u00a0/g, " ").toLowerCase();
    const out = (menu.commands || [])
        .map((c, i) => ({ kind: "command", key: String(i), name: c.title, mail: c.description || "" }))
        .filter(r => !ql || String(r.name).toLowerCase().startsWith(ql));
    if (configEnabled && menu.configuration)
        out.push({ kind: "command", key: "settings", settings: true, name: texts.title, mail: texts.description });
    return out;
}

/// What picking Settings does (Teams' launchBotConfig with ReConfig,
/// 627711): ask the bot (`config/fetch`) when its configuration says
/// fetchTask, else open the configuration's own page (its taskInfo's url);
/// null when it has neither.
export function launch(configuration) {
    const c = configuration || {};
    if (c.fetchTask === true) return { kind: "fetch" };
    const info = c.taskInfo || {};
    if (info.url) return { kind: "page", taskInfo: info };
    return null;
}

/// The bot's answer to config/fetch or config/submit (Teams' `Po` and the
/// task module's result handling): `{config: {type: "continue", value:
/// taskInfo}}` opens that page, `{type: "message", value}` shows the
/// message; anything else (or nothing: the bot is done) closes.
export function answer(reply) {
    const r = reply || {};
    const c = r.config || r.task || {};
    if (c.type === "continue" && c.value && c.value.url) return { kind: "page", taskInfo: c.value };
    if (c.type === "message" && c.value) return { kind: "message", text: String(c.value) };
    if (r.error || r.errorCode) return { kind: "error" };
    return { kind: "done" };
}
