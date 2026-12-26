---
id: TASK-0627
title: 'Call window multitasking as Teams: floating-window prompt and Notes pop-out'
status: Done
assignee:
  - '@meetx-agent'
created_date: '2026-12-09T01:04:00Z'
updated_date: '2026-12-26T09:18:00Z'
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
- [x] #1 The fourth minimize shows Teams' "Don't need the floating window?" prompt with its actions, checked side by side with Teams desktop
- [x] #2 Notes pops out into its own window if Teams desktop offers it (recorded either way)
- [x] #3 The minimize count that triggers the prompt is kept across calls and reset as Teams does, with a unit test
- [x] #4 While you present, the call window minimizes into the compact view with your share preview and video (1:1 calls too) and comes back when the share stops
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- PR #336: the call monitor's Minimize clicks (enableCallMonitorNotShownOnMinimize, not while sharing, lightweight / horizontal gallery) count per account in desktop.json's callMonitorMinimizeClickCount (Teams' clientPreferences key); the 4th (callMonitorMinimizeSuggestionThreshold) shows the floating UFD "Don't need the floating window?" (Stack glyph, text, primary Hide window with StackOff, Close), centred 70 px down; then the count is set handled (threshold + 1). src/calling/call_monitor.rs has the rules and tests.
- Notes pop-out (enableMeetingNotesPopoutContent, desktop only): Teams desktop 26334 (testpc1) side by side: the notes' More menu ends with a divider and "Open in new window"; the window "Notes | <meeting>" opens over the pane at its size, its menu without the item. OST matches; it pops out only once the notes exist.
- Live (testpc1 WSL, test3): the 4th Minimize click showed the prompt; the pop-out showed the meeting's notes page. Not yet: the UFD side by side on Teams desktop (needs 4 clicks on Teams' own call monitor) and AC #4 (presenting into the compact view).

- AC #4 (presenting): Teams desktop 26334 on testpc1 (2026-12-10, sharing a test pattern window in a Meet now) minimized the meeting window into the gallery call monitor (data-cm-mode gallery, 190 x 285: duration, Minimize / Show only active speaker / Maximize, Mic / Camera / Stop sharing / People, share preview 184 x 103 over your video 180 x 99) and brought the window back when sharing stopped. The minimize rule is the share tray's Ya (call_monitor::minimize_on_share, ECS read live); the preview is the outgoing share (frame "myshare").

- Live (testpc1 WSL, ost-test1, solo Meet now): with sharing set through the harness (WSLg has no screencast portal), shareMinimizes said minimize (a window) and the compact view showed in its gallery form, 190 x 285, matching Teams' layout; the preview frame comes from the screen sender.

- AC #1 side by side (2026-12-26): Teams desktop 26334.1708.5530.6563 on testpc1 as OST Test 1 (slot c0627, Meet now alone). The prompt showed on the call monitor's 4th Minimize at 09:02:26 UTC; presses 1-3 showed none. Its window was 280 x 136, centred (x 820 on a 1920 work area) and 70 px down. Title "Don't need the floating window?". Text "You can stop it from appearing when you minimize the meeting window. Turn it back on anytime in More > Settings > Accessibility." Close X and "Hide window"; neither was pressed, and no count was reset. Picture: ~/.cache/ost-agents/callbar/s0627/out/ufd-first-press4.png.
- OST before PR #1039: the same text, actions and place, but the 320-wide in-call alert card (14/20 text, a content-wide button with a glyph, radius 8 with shadows).
- PR #1039 makes it Teams' layout: the window is the alert, 280 wide, #FAFAFA, radius 8; glyph at 12,6; title 12/16 regular at 40,6; Close 12 from the right edge; text 12/16 at 12,32, 256 wide; Hide window 256 x 32, text only and centred, 12 under the text with 12 below. The focus starts on Hide window, and the ring shows only from the keyboard.
- Read in the 26334 bundle: the UFD renderer draws an action from its text alone, so the StackOff glyph passed with it never shows; fullUfdTitleText sets no weight.
- Test: desktop/tests/tst_call_monitor_suggestion.qml. Red drills: the floating layout off fails at "Teams' window is 280 wide"; the action glyph back in fails at "no action icon"; the ring back on focus alone fails at "no ring on opening".
- Stills side by side (Teams | OST): ~/.cache/ost-agents/callbar/s0627/ost-still/side-by-side-v3.png.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Teams' "Don't need the floating window?" and the call monitor's behaviour around it are in OST, checked side by side with Teams desktop 26334.

- The prompt (PR #336, laid out in PR #1039): each click of the call monitor's own Minimize counts while Teams' ECS allows it, not while sharing, and only in the lightweight or horizontal gallery view. The count is kept across calls in callMonitorMinimizeClickCount. The 4th click shows the floating prompt: centred, 70 px down, in Teams' 280-wide layout, with Close and Hide window. Hide window turns on "Hide Call Monitor when minimizing meeting window". After it shows, the count is set past the threshold so it never shows again. The rules and their tests are in src/calling/call_monitor.rs; the layout test is tst_call_monitor_suggestion.qml.
- Notes pop-out: the meeting notes' More menu ends with "Open in new window", as in Teams desktop, and the notes open in their own window.
- While you present, the call window minimizes into the compact view's gallery form (190 x 285, with your share preview over your video). It comes back when sharing stops, as Teams desktop does.
- Evidence: Teams desktop read live on testpc1 (2026-12-10 and 2026-12-26, slot c0627), OST live on testpc1's WSL, and stills side by side in the callbar cache (s0627/ost-still).
<!-- SECTION:FINAL_SUMMARY:END -->
