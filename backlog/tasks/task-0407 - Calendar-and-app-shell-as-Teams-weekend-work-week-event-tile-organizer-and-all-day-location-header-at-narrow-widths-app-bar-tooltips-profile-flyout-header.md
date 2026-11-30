---
id: TASK-0407
title: >-
  Calendar and app shell as Teams: weekend work week, event tile organizer and
  all-day location, header at narrow widths, app bar tooltips, profile flyout
  header
status: Done
assignee:
  - '@t407'
created_date: '2026-11-30T05:46:00Z'
updated_date: '2026-11-30T08:39:00Z'
labels: []
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From the 2026-11-29 parity audit (scope C), which compared Teams desktop 26304 on winpc (ost-test1, read over CDP) with OST main 6fea3bae on linuxlt (ost-test1, profile spatest). Each acceptance criterion is one verified gap. The full entry for each (what Teams does, what OST does, severity, evidence) is in /home/randy/.local/share/ost-remaining/audit/auditC.md, under its C-number, with screenshots in audit/shots-C/ (t-* Teams, o-* OST).

Built so far: CalendarView.qml work week / week / day / month views with the mini month and tiles (subject and location), AppRail.qml ToolTipLabel (an item inside the bar), TitleBar.qml profile flyout (header Text DemiBold, width parent - 120).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 C-22: On a Saturday or Sunday, Work week (and the mini month's highlight) open on the coming week as Teams does, checked side by side
- [x] #2 C-23: Calendar event tiles show the organizer on the line after the location, and all-day bars show the location after the subject, when there is room, as Teams does, checked side by side
- [x] #3 C-24: App bar tooltips ('Calendar (Ctrl+3)') show in full beside the bar, above the list or pane next to it, as Teams does, checked side by side
- [x] #4 C-25: The profile flyout's organization line has Teams' style and width (14 px bold, about 144 px, then …), checked side by side
- [x] #5 C-26: At a 1000 px window the calendar header fits as Teams lays it out (Teams hides the Today and Meet now labels; the date range and the view button never draw over each other), checked side by side
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Research Teams (web in headless Chrome and desktop on testpc1 over CDP, ost-test1): Outlook hosted calendar bundles for the work week range, tile line sharing, all-day items, toolbar overflow/label/pane rules; Fluent tooltip and me-control header.
2. calendar_layout.js (pure rules, node unit tests in desktop/tests): workWeekStart, tileLines/shareLines/tileFields, overflowKeys, toolbarLabels, paneOverlay.
3. CalendarView: Work week start, tiles and all-day bars, toolbar overflow + icon-only labels + folding pane with overlay; AppRail tooltip as a popup; TitleBar org line.
4. Harness: --cal-narrow, --app-bar-test tip:<app>, --status-test org line; spec updates.
5. Live checks on testpc1 (Teams desktop 1024 and OST under WSLg 1000x720), PR, CI, Codex.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Research (2026-11-29, Teams on the web in my own headless Chrome on linuxlt and Teams desktop 26304 on testpc1 over CDP, both ost-test1): read the hosted Outlook calendar bundles (owa.HostedCalendarFunctionalBoot 0a49117f, navigation toolbar chunk 76876) and swept widths 800–1920.
- C-22: Outlook's WorkWeek range is the work days of the Sunday-first week holding the chosen day. Sunday 11/29 opens on Nov 30 – Dec 4 (mini month row 29–5). Saturday does NOT open on the coming week: picking Sat 11/28 in Teams shows November 23–27 (the AC's "Saturday or Sunday" was inaccurate; OST follows Teams).
- C-23: tile text (CalendarSurfaceItem*): subject, location unless the event has ended (dim past events), organizer for IsMeeting (you too), nothing after the subject when canceled/declined; <40 px one line; >=40 px Outlook's line sharing (pre-pass, then natural wrapped heights cut organizer→location→subject). All-day bars: subject 10/600 + location + meeting organizer 10/400. Teams desktop on testpc1 first showed stale tiles (mounted while its window was minimized after a restart); after a re-render it matched the web and OST exactly.
- C-24: Fluent Tooltip "after" the button, 4 px right of the bar, centred, padding 4 11 6, depth-8 shadow, 250 ms.
- C-25: me control header grid 8fr 1fr 7fr → 144 px, 14/20 bold 700, 16 in; Sign out 16 from the right (desktop and web).
- C-26: labels on Today/Meet now/New only from a 1000 px frame (cal-toolbar-hideTextExperiment); the pane folds below 1000 (≥4 day columns), 692 (fewer), 1080 (Month), toggle opens it as a 256 px overlay with a 40 % scrim; Fluent priority overflow with padding 102 (Filter, view, range, arrows, Today, then New, Meet now) — thresholds match Teams to the pixel; with Copilot open the frame loses the pane width (measured at 1920 and 1280).

Built: desktop/qml/calendar_layout.js (+ node tests desktop/tests/calendar_layout.test.mjs, 20 cases), CalendarView (work week start, tiles, all-day bars, toolbar overflow/labels/folding pane with overlay, "…" contents in toolbar order), AppRail tooltip as a ToolTip popup, TitleBar org line; harness --cal-narrow, --app-bar-test tip:<app>, STATUS org line; spec calendar.md, store.md, presence.md, desktop.md.

Live (testpc1, OST under WSLg 1000x720 as ost-test1 next to Teams desktop 1024x720): --cal-narrow at 1280/1000/900 gave the same hidden items, labels, folded pane and tile lines as Teams (1280: Work week + Filter in "…"; 1000: pane folded, icons, Filter in "…", range and Work week clear; 900: Work week in "…"); week Nov 30 – Dec 4 with row 29–5; overlay pane; real hover shows "Calendar (Ctrl+3)" over the chat list; flyout "Secure Coast Netw…" bold 144 px.

Follow-up (after #121): added calendar-today-20 (Fluent System Icons ic_fluent_calendar_today_20_regular, MIT, covered by icons/LICENSE and the icons/*.svg row in THIRD-PARTY-NOTICES); "Go to today" in "…" referenced it but it was missing. Today's icon now follows Outlook's toolbar (Teams' bundle, module 196896): CalendarTodayRegular while today is shown, ArrowLeft/ArrowRight toward it (ArrowUp/ArrowDown in Month), CalendarToday in Work week on a day off. Harness --cal-narrow-today.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Calendar and app shell now follow Teams (audit C-22..C-26), from the hosted Outlook calendar bundles Teams loads and live checks against Teams on the web and desktop (ost-test1).

- C-22: Work week = the work days of the Sunday-first week holding the day (Sunday 11/29 opens on Nov 30 – Dec 4; Saturday stays on its week, as Teams).
- C-23: tiles show the location (hidden once ended) and a meeting's organizer (you too) with Outlook's line sharing, clipped not elided; all-day bars add location and organizer.
- C-24: app bar tooltips are popups (Fluent Tooltip: 4 px right of the bar, centred, 28 tall, depth-8 shadow, 250 ms) over the pane beside the bar.
- C-25: profile flyout org line 14/20 bold, 144 px, 16 in.
- C-26: below a 1000 px frame Today / Meet now / New are icons and the pane folds (toggle opens a 256 px overlay with a scrim; Esc or a click closes it); the toolbar overflows into "…" by Fluent's priority rules (padding 102), so the range and the view button never overlap; "…" lists overflowed items in toolbar order (Meet now keeps Join with an ID; personal accounts' actions too).

Tests: desktop/tests/calendar_layout.test.mjs (20 cases, node --test in CI) for calendar_layout.js; harness --cal-narrow, --app-bar-test tip:<app>, STATUS org line. Live on testpc1 next to Teams desktop at 1024 (see notes). Spec: calendar.md, store.md, presence.md, desktop.md.

PR #121.
<!-- SECTION:FINAL_SUMMARY:END -->
