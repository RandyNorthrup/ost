---
id: TASK-0444
title: 'Compose: a picked bot command goes in after a plain space as Teams'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-02T09:15:00Z'
updated_date: '2026-12-02T09:52:00Z'
labels:
  - compose
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in TASK-0427: picking a command in a bot's command menu inserts a no-break space before the command's title; Teams 26304 inserts a plain space (winpc 2026-12-02, OST test channel reply box: "He" then Help gives "He Help&nbsp;", U+0020 before the title, a no-break space after).

Built so far: the command menu and the inserted " title " (TASK-0427, ComposeBox.insertMention, kind "command").
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Picking a bot command puts a plain space before its title and a no-break space after it, as Teams' editor does
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read what Teams' editor holds after a picked command (winpc reply box, CDP; nothing sent).
2. Insert a plain space before the title in ComposeBox.
3. Check with a harness against Teams.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Teams 26304 on winpc (ost-test1, my own pop-out of the TASK-0420 post, its Reply in thread box, read over CDP, nothing sent): Forms for Microsoft Teams picked, the mention deleted, "He" typed and Help picked gives "He\u2060 Help&nbsp;": U+0020 before the title, a no-break space after (TASK-0427 saw "...Teams</readonly>He Help&nbsp;" with the mention kept).
- OST inserted "&nbsp;title&nbsp;" because QTextDocument drops a leading space in inserted HTML. Checked under qmltestrunner on testpc1: a plain " ", "&#32;" and " title" all lose the space; `<span style="white-space:pre"> </span>` keeps a U+0020 and leaves no format behind. ComposeBox.insertMention (kind "command") now inserts that, then the title and a no-break space.
- Live (testpc1, OST Test 3, --mention-edit-test, OST test channel compose, nothing sent): Forms, "He", Help: FormsU+00A0forU+00A0MicrosoftU+00A0TeamsU+2060HeU+0020HelpU+00A0, exported as "...Teams</a>\u2060He Help&nbsp;"; the first command: "...U+2060U+0020Your question? Option1, Option2U+00A0".
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A command picked from a bot's command menu now goes in after a plain space, as in Teams 26304 ("He Help&nbsp;": U+0020 before the title, a no-break space after).

- ComposeBox.insertMention (command): the space before the title is inserted as `<span style="white-space:pre"> </span>`, since QTextDocument drops a leading space in inserted HTML (checked under qmltestrunner).
- Checked live on testpc1 with --mention-edit-test (nothing sent) against Teams' editor on winpc.
<!-- SECTION:FINAL_SUMMARY:END -->
