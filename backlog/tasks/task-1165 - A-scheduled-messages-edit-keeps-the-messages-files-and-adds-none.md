---
id: TASK-1165
title: A scheduled message's edit keeps the message's files and adds none
status: In Progress
assignee:
  - '@meetx-agent'
created_date: '2026-12-25T17:53:00Z'
updated_date: '2026-12-26T03:28:00Z'
labels:
  - bug
  - compose
  - scheduled
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A scheduled message's edit box offers Attach files, but edit_scheduled never sends what is attached: the file silently doesn't go and nothing says so (0.6.0 to 0.6.7, main). Worse, api::scheduled::edit PUTs a whole new body and carries over only clips, their references and a Loop component, so a scheduled message Teams made with files (Teams 26304's pre-send checks don't refuse files with a schedule) loses them at any edit in OST, without a word. For 0.6.8: the edit carries the files over unchanged, and a scheduled edit adds no files.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Editing a scheduled message carries its properties.files over byte for byte, in whatever form the draft holds them (a JSON string, an array, or anything else, never parsed and rebuilt)
- [ ] #2 A scheduled message's edit box offers no Attach files and no clip, in a chat, a channel post's thread and a post window, and its message's files show without a remove button
- [ ] #3 Every other key a ScheduledDraft's message holds is listed with whether the edit's body sets it or drops it, and anything a person would notice missing is carried over or has a task
- [ ] #4 Removing a file from a scheduled message in its edit is honoured as Teams does (parity, main)
- [ ] #5 Tests in the scheduled API's own tests (files as a string, as an array, an edit without files) and the QML edit box in all three places, each with a red drill
- [ ] #6 Live on Teams 26334: a message scheduled with a file in Teams and edited in OST keeps its file, and goes out with it at its time
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Known limit (coordinator, 12-25): links_still_in matches with contains, so https://x/a counts as still there when only https://x/ab is.

Built so far (#1016): on main, the 0.6.8 commits 1960af3a9 and f602b55a6 carried forward (87e820779, 189ca4beb): the edit keeps the draft's files byte for byte and everything else it doesn't show (link previews, cards, a post's fields, media references), reads the list first and changes only a draft still waiting; the edit box offers no Attach and sends no files or clip in a chat, a channel's posts and a post window. Tests: the scheduled API's own, the QML edit box in all three places and the node source test, as on the release branch (each drilled red there). AC #6 (live on Teams 26334) is still open.
<!-- SECTION:NOTES:END -->
