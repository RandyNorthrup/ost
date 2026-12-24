// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// The Settings pages list's keyboard as Teams' (its Fluent TabList, vertical,
// data-tid settings-list; Teams desktop 26334.1703.5459.7547 on testpc2,
// 2026-12-19, over CDP, TASK-0681): Up and Down move the focus between the
// pages without opening them and wrap at both ends (About Teams, the last,
// Down goes to General; General Up to About Teams); Home and End go to the
// first and the last. Shared by SettingsView.qml and
// desktop/tests/settings_tabs.test.mjs.

/// Where the focus goes from page `index` of `count` for a key ("up",
/// "down", "home", "end"); -1 for any other key or an empty list.
export function tabKeyTarget(key, index, count) {
    if (!(count > 0)) return -1;
    const i = Math.max(0, Math.min(count - 1, index));
    switch (key) {
    case "down": return (i + 1) % count;
    case "up": return (i - 1 + count) % count;
    case "home": return 0;
    case "end": return count - 1;
    default: return -1;
    }
}
