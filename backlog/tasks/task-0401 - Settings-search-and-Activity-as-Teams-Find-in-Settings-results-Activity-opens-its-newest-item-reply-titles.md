---
id: TASK-0401
title: >-
  Settings search and Activity as Teams: Find in Settings results, Activity
  opens its newest item, reply titles
status: Done
assignee:
  - '@t401'
created_date: '2026-11-30T05:44:00Z'
updated_date: '2026-11-30T08:22:00Z'
labels: []
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From the 2026-11-29 parity audit (scope D), which compared Teams desktop 26304 on winpc (ost-test1, read over CDP) with OST main 6fea3bae on linuxlt (ost-test1). Each acceptance criterion is one verified gap. The full entry for each (what Teams does, what OST does, severity, evidence) is in /home/randy/.local/share/ost-remaining/audit/auditD.md, under its D-number, with screenshots and text dumps in audit/shots-D/ (t-* Teams, o-* OST).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 D-14: Find in Settings lists matching settings as "Page > Setting" rows that open that setting (e.g. "meeting controls" → General > New meeting controls), with a clear button, as Teams desktop does it, checked side by side
- [x] #2 D-15: Opening Activity selects its newest item and shows it on the right, as Teams desktop does it, checked side by side
- [x] #3 D-16: Activity reply titles ("replied to message", "replied to message in a thread", "replied to your message") and the deleted-message preview "This message has been deleted.", translated, as Teams desktop does it, checked side by side
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Research Teams (winpc CDP + 26304 bundles): read the live Find in Settings index from the settings-app React state, the fd matcher, result rows, no-results, navigation; Activity selection on open; reply processors and preview template options.
2. desktop/src/settings_search.rs: Teams index in its order with OST wording and conditions; Backend.settingsSearch; SettingsView box, clear, results, none, picking via launchSection with title-based resolution.
3. ActivityView opens its newest item each time it opens; activity.rs reply titles and the deleted preview, translated (ids.json).
4. Unit tests, --settings-search-test and --activity-newest-test harnesses, spec; live side by side with Teams on winpc.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far: Find in Settings (Ctrl+F) exists in SettingsView.qml but only filters the page list by page name. ActivityView.qml lists, filters and opens items on click; nothing selects one on open. activity.rs builds every reply/replyToReply item as format!("{who} replied to your message") (not translated) and leaves a deleted message's preview empty.

- Teams research (winpc CDP, MSTeams 26304 bundles): the Find in Settings index (195 items) read live from the settings-app React state; the fd matcher, row layout (346 x 40 every 46 from 117), no-results picture, Clear filter text, 300 ms debounce. Activity: Teams selects the newest item every time Activity opens (checked after opening another item and visiting Chat). Replies: ChannelActivityProcessor Pd and ChatActivityProcessor ReplyInChat; Teams has no "replied to your message" string; messagePreviewTemplateOption "deleted" shows "This message has been deleted." in italics.
- Live: --settings-search-test on linuxlt (ost-test1) gives Teams' rows for Teams' queries at the same y. All 187 index items in ost-test1's context open their page and find their row (0 missing). --activity-newest-test: the newest item is open on arrival and again after coming back; reply titles match Teams'.
- Not measured: the index Teams for personal use builds. Follow-up TASK-0409: a channel item's post view.

- Codex review on #119 (5113a15b): the index now follows the rows' own conditions (personal-hidden urgent rows and "When I open a chat"; position and size only where OST draws its banners). A heading result focuses the control under it. OutlineDropdown, SearchCombobox and SettingsParts.Button take the keyboard (Tab, Space/Enter, Up/Down/Esc in lists). Harness: 185 results, 0 missing.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Find in Settings now lists Teams' results.
- desktop/src/settings_search.rs holds Teams' live index in its order, worded as OST's pages word each setting, matched as Teams' fd does.
- SettingsView shows each result as a "Page > Setting" row with the page icon, with Clear filter text, Esc to clear and the no-results picture.
- Picking a result opens the setting, focused and highlighted.

Activity opens its newest item each time it opens.

Reply titles are Teams' ("replied to message", "... in a thread"), translated. A deleted message's preview is "This message has been deleted." in italics.

Tests: settings_search::tests (6) and api::activity::tests::replies_worded_as_teams. Harnesses: --settings-search-test (187 items, 0 missing) and --activity-newest-test. Checked side by side with Teams desktop on winpc. PR #119.
<!-- SECTION:FINAL_SUMMARY:END -->
