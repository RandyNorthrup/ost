---
id: TASK-0734
title: >-
  Settings: a failed settings request's message overlaps App permissions'
  Loading line
status: Done
assignee:
  - '@calendar-agent'
created_date: '2026-12-12T04:40:00Z'
updated_date: '2026-12-28T05:47:00Z'
labels:
  - desktop
  - settings
  - polish
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Live check 2026-12-12, Teams desktop 26304.1215 on testpc1 (ost-test1, window 984x780 CSS px, 100%) side by side with OST built from the gold-polish fixes (OST_PROFILE=test1, same size) under WSLg; Teams measured over CDP and from its screenshots.
With the account's /users/ME/properties answering HTTP 429 (API calls quota exceeded), OST shows "Couldn't save your setting. Try again." under every page's cards, as it does after a failed save. On App permissions, while the apps load, it is drawn over "Loading...". (It is also shown for a failed read, not only a failed save.)
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The message never overlaps other text on any page
- [x] #2 A failed read and a failed save are told apart as Teams does (read Teams' settings-app error handling first)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-28 (calendar agent): nothing to build. The message is gone since TASK-0728 (7bbcf92a16, 2026-12-11): SettingsView.qml has no text for a failed save or a failed read any more, so nothing can lie over App permissions' Loading line or any other text.
#2: TASK-0728 read in Teams 26304's settings app that a refused save is only logged while the control goes back. Teams 26334's settings texts (its bundle, read again today) have no general text for a failed save or a failed read either. A few controls say it themselves: following a person's presence and Compose's automatic capitals (both 'Something went wrong. Please try again.'), shared sections (to screen readers only: 'Couldn't update this section. Try again.'), the parental controls and the cloud storage card. Read from the bundle, nothing run.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Nothing was built. The message that lay over App permissions' Loading line is gone since TASK-0728 (7bbcf92a16): Settings has no text for a failed save or a failed read any more, so it can't lie over other text. A refused save only puts the control back, as TASK-0728 read in Teams 26304; Teams 26334's settings texts have no general text for either failure. Read from OST's source and Teams' texts, nothing run.
<!-- SECTION:FINAL_SUMMARY:END -->
