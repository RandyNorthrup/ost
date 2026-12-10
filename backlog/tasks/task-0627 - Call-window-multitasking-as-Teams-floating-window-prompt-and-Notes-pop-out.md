---
id: TASK-0627
title: 'Call window multitasking as Teams: floating-window prompt and Notes pop-out'
status: In Progress
assignee:
  - '@meetx'
created_date: '2026-12-09T01:04:00Z'
updated_date: '2026-12-10T03:02:00Z'
labels:
  - parity
  - desktop
  - meetings
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams (docs/spec/call-and-meeting-window.md §11 L899-L900; calls.md §22): after the meeting window is minimized 4 times Teams asks "Don't need the floating window?" (leading to Settings ▸ Accessibility's "Hide Call Monitor when minimizing meeting window"). Chat and Notes can be popped out into their own windows.
Gap items: docs/parity/gaps-calls-meetings.md §13 (2 items).
Built so far: the Hide Call Monitor setting (desktop/qml/AccessibilityPane.qml:155, CallWindow.qml:4643) and the meeting chat's "Open in new window" (CallWindow.qml:958).

Priority from the gap list: P2. Created by the 2026-12-08 parity audit of docs/parity/gaps-calls-meetings.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The fourth minimize shows Teams' "Don't need the floating window?" prompt with its actions, checked side by side with Teams desktop
- [x] #2 Notes pops out into its own window if Teams desktop offers it (recorded either way)
- [x] #3 The minimize count that triggers the prompt is kept across calls and reset as Teams does, with a unit test
- [ ] #4 While you present, the call window minimizes into the compact view with your share preview and video (1:1 calls too) and comes back when the share stops
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- PR #336: the call monitor's Minimize clicks (enableCallMonitorNotShownOnMinimize, not while sharing, lightweight / horizontal gallery) count per account in desktop.json's callMonitorMinimizeClickCount (Teams' clientPreferences key); the 4th (callMonitorMinimizeSuggestionThreshold) shows the floating UFD "Don't need the floating window?" (Stack glyph, text, primary Hide window with StackOff, Close), centred 70 px down; then the count is set handled (threshold + 1). src/calling/call_monitor.rs has the rules and tests.
- Notes pop-out (enableMeetingNotesPopoutContent, desktop only): Teams desktop 26334 (testpc1) side by side: the notes' More menu ends with a divider and "Open in new window"; the window "Notes | <meeting>" opens over the pane at its size, its menu without the item. OST matches; it pops out only once the notes exist.
- Live (testpc1 WSL, test3): the 4th Minimize click showed the prompt; the pop-out showed the meeting's notes page. Not yet: the UFD side by side on Teams desktop (needs 4 clicks on Teams' own call monitor) and AC #4 (presenting into the compact view).
<!-- SECTION:NOTES:END -->
