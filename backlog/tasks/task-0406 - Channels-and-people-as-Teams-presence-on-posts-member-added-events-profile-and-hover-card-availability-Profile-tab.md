---
id: TASK-0406
title: >-
  Channels and people as Teams: presence on posts, member-added events, profile
  and hover card availability, Profile tab
status: Done
assignee:
  - '@t406'
created_date: '2026-11-30T05:46:00Z'
updated_date: '2026-12-01T04:24:00Z'
labels: []
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From the 2026-11-29 parity audit (scope C), which compared Teams desktop 26304 on winpc (ost-test1, read over CDP) with OST main 6fea3bae on linuxlt (ost-test1, profile spatest). Each acceptance criterion is one verified gap. The full entry for each (what Teams does, what OST does, severity, evidence) is in /home/randy/.local/share/ost-remaining/audit/auditC.md, under its C-number, with screenshots in audit/shots-C/ (t-* Teams, o-* OST).

Built so far: ProfileCard.qml (availability with 'Free at' and work hours from getSchedule, local time, Organization tab matching Teams), HoverCard.qml (status or 'Last seen' for offline people, Profile and Direct reports sections), Avatar's presence badge (used in chats and the post box card), ChannelPosts.qml / PostThread.qml post and reply rows.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 C-17: Channel posts' and replies' author pictures and your picture on Reply in thread show presence badges, as Teams does, checked side by side
- [x] #2 C-18: Member-added events in a channel (e.g. the org-wide team's General) aren't shown as 'Unknown user added … to the chat.' posts; the channel shows what Teams shows (here its empty-channel welcome), checked side by side
- [x] #3 C-19: The profile card's availability line reads as Teams' does: 'Last seen … ago' for Away as well as Offline, and 'Free on <date>' when the next free time is on another day, checked side by side
- [x] #4 C-20: The hover card's availability box has Teams' Last seen / Free line, work hours and local time rows, checked side by side
- [x] #5 C-21: The profile card's Profile tab has Teams' content (quick message, availability box, Contact information with icons and links), checked side by side
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Research on winpc Teams (CDP, read only) and the LPC bundles: hover/full card DOM, Loki schedule request/answer, presence text rules (host zt/Me), next availability (LPC 15713 QL), empty channel state (118491), member events.
2. Engine: api::profile::loki_schedule + next_availability (unit tests).
3. Desktop: profile card loads Loki schedule (next, offset); presence poll refreshes people asked for (unit tests).
4. QML: AvailabilityBox shared by hover and full card; ProfileCard presence/next/last-seen as Teams; Profile tab = quick message + box + two-column contact; hover card box with work hours and local time; channel posts/replies/Reply-in-thread presence; member events hidden; Teams empty-channel welcome.
5. Harness --people-parity-test; spec docs; live side by side with winpc Teams.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Research (winpc Teams 26304 over CDP, read only; LPC bundles from res.cdn.office.net/midgard): availability box = LPC RichAvailability panel; presence text from Teams host `zt`/`Me` (Last seen for away/BRB/offline/OOF-offline, short units on the compact card, long on the full one); next availability = LPC 15713 `QL` over Loki /api/v1/schedule (nextAvailability + workingHoursCalendar with offset). Show more contact information opens the Profile tab (the LPC Contact view). Empty channel = 118491 `channel-empty-state` (channel-l/d-standard.svg, title/description rules). Member events are drawn in the channel info pane, not as posts.
- Built: api::profile::loki_schedule + next_availability (Rust, unit tested); backend loads the schedule with the org chart and keeps load_presences people current in the minute poll; AvailabilityBox.qml shared by both cards; ProfileCard Profile tab rebuilt; ChannelPosts/PostThread presence; member events skipped; Teams welcome for an empty channel; --people-parity-test.

- Live (linuxlt, OST harness build 52e674a910, profile spatest = ost-test1; Teams desktop on winpc, ost-test1, read over CDP): `--people-parity-test` with the org General, OST Test Team General and OST test channel 2.
  - Hover card: OST "Last seen 46 m ago • Free at 8:00 AM / Work hours: 8:00 AM - 5:00 PM / 12:45 AM - Same time zone as you", box bottom 293.0 (Teams 293.0; Teams at 12:08: "Last seen 9 m ago • Free at 8:00 AM", the same lastActive).
  - Full card Overview and Profile: "Last seen 46 minutes ago • Free at 8:00 AM"; Profile = quick message, box, two-column Email/Chat (Teams the same).
  - Org General: 12 AddMember/DeleteMember messages, no posts, welcome "Welcome to the Secure Coast Network Solutions team!" / "Secure Coast Network Solutions" (Teams the same; the title line 336 below the header in both).
  - OST test channel 2 / General: post and reply pictures carry Away/Available/Offline badges and Reply in thread yours (Teams the same).
- "Free on 11/30" (the Sunday case) is covered by the unit test; it shows live only on a non-working day.

- Harness pictures now go to `--people-shots=<prefix>` (no positional shot path), so the flag no longer touches the shared shot-timer line in Main.qml that every PR edits.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Channels and people now read as Teams desktop (audit C-17..C-21).

Changes:
- C-17: post, reply and Reply in thread pictures carry presence badges (ChannelPosts, PostThread). Authors are asked for with load_presences, and the backend's minute poll keeps them current (watched_presences / refreshed_presences).
- C-18: member added/removed control messages aren't posts in a posts channel. A channel with no posts shows Teams' welcome (channel-l/d-standard.svg, title and description by Teams' rules).
- C-19/C-20: availability as Teams words it. "Last seen" for Away, Be right back and Offline (short units on the hover card, long on the full card); "Free on/at/until/all day" and "Out of office (until)" from Loki's /api/v1/schedule (api::profile::loki_schedule + next_availability, a port of the LPC's rule). The hover card's box gains work hours and local time (AvailabilityBox.qml, shared by both cards).
- C-21: the Profile tab is the quick message, the availability box and two-column Contact information. Overview's "Show more contact information" opens it. Contact cells as Teams (374.3 x 54, Copy on hover).
- --people-parity-test harness; specs (profile-card, messages-and-composer) updated; i18n ids for the new strings.

Tests: api::profile next_availability and day_seconds tests, presence_watch_tests; live side by side with winpc Teams (see notes).

Not verifiable with the test accounts: someone in another time zone (OST keeps "{time} - {zone}" there), Out of office states, contact fields beyond Email and Chat.
<!-- SECTION:FINAL_SUMMARY:END -->
