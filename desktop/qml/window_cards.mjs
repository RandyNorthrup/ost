// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Settings > General's window cards as Teams 26334 shows them (TASK-0675):
// its General page (settings-app) picks them by ECS flags. With
// Core.enableConsolidatedWindowModeSetting, one card ("Opening content in
// Teams windows": pictures, then a Content / Main window / New window table)
// whose rows are the content (Core.enableWindowModeLayout), Pages
// (Core.enableFCMWindowModeSetting) and New chats (Chat.enableNewChatPopOut,
// unless chat is off by policy); without it, a card each for the same three,
// with two image radio tiles. An unset flag takes Teams 26334's prod default
// (its config-prod chunk): enableWindowModeLayout false, enableNewChatPopOut
// true on Teams desktop's platforms (OST is a desktop client), the FCM and
// consolidated flags unset (false).

/** The flags read, [key, area, ECS key, Teams' prod default]. */
export const FLAGS = [
    ["consolidated", "core", "enableConsolidatedWindowModeSetting", false],
    ["content", "core", "enableWindowModeLayout", false],
    ["pages", "core", "enableFCMWindowModeSetting", false],
    ["chats", "chat", "enableNewChatPopOut", true],
    ["composeByPolicy", "messaging", "enableComposeDisabledBasedOnPolicy", false],
];

/** One ECS answer (a JSON value as text, "" when unset) as a boolean, or null when unset. */
export function flagValue(text) {
    if (text === undefined || text === null || text === "") return null;
    try {
        const v = JSON.parse(text);
        return typeof v === "boolean" ? v : v === "true" ? true : v === "false" ? false : !!v;
    } catch (e) {
        return text === "true";
    }
}

/**
 * The flags as `get(area, key)` (ECS: text, "" when unset) gives them:
 * {values: {key: bool}, unset: [keys taken from Teams' defaults], chatPolicy:
 * "Enabled" | "Disabled" | "Unknown"} (module 881107's jc: with
 * enableComposeDisabledBasedOnPolicy, Messaging's allowUserChat decides).
 */
export function readFlags(get) {
    const values = {};
    const unset = [];
    for (const [key, area, ecsKey, dflt] of FLAGS) {
        const v = flagValue(get(area, ecsKey));
        if (v === null) unset.push(key);
        values[key] = v === null ? dflt : v;
    }
    let chatPolicy = "Enabled";
    if (values.composeByPolicy) {
        const allow = flagValue(get("messaging", "allowUserChat"));
        const policy = get("messaging", "messagingPolicy");
        chatPolicy = allow !== null || (policy !== undefined && policy !== "") ? (allow ? "Enabled" : "Disabled") : "Unknown";
    }
    return { values, unset, chatPolicy };
}

/**
 * The cards: {consolidated, rows: ["content" | "pages" | "chats"]} in Teams'
 * order; a consolidated card with no row, and no separate card, is none.
 */
export function windowCards(flags) {
    const v = flags.values;
    const rows = [];
    if (v.content) rows.push("content");
    if (v.pages) rows.push("pages");
    if (v.chats && flags.chatPolicy !== "Disabled") rows.push("chats");
    return { consolidated: v.consolidated && rows.length > 0, rows };
}
