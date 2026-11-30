---
id: TASK-0401
title: >-
  Settings search and Activity as Teams: Find in Settings results, Activity
  opens its newest item, reply titles
status: To Do
assignee: []
created_date: '2026-11-30T05:44:00Z'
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
- [ ] #1 D-14: Find in Settings lists matching settings as "Page > Setting" rows that open that setting (e.g. "meeting controls" → General > New meeting controls), with a clear button, as Teams desktop does it, checked side by side
- [ ] #2 D-15: Opening Activity selects its newest item and shows it on the right, as Teams desktop does it, checked side by side
- [ ] #3 D-16: Activity reply titles ("replied to message", "replied to message in a thread", "replied to your message") and the deleted-message preview "This message has been deleted.", translated, as Teams desktop does it, checked side by side
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far: Find in Settings (Ctrl+F) exists in SettingsView.qml but only filters the page list by page name. ActivityView.qml lists, filters and opens items on click; nothing selects one on open. activity.rs builds every reply/replyToReply item as format!("{who} replied to your message") (not translated) and leaves a deleted message's preview empty.
<!-- SECTION:NOTES:END -->
