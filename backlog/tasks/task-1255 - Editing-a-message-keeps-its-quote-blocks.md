---
id: TASK-1255
title: Editing a message keeps its quote blocks
status: In Progress
assignee:
  - '@compose-agent'
created_date: '2026-12-27T02:51:00Z'
updated_date: '2027-01-01T03:30:00Z'
labels:
  - compose
  - rich-text
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Every way that puts a sent message's HTML into the box through Qt's HTML import (editing a sent or a scheduled message, a draft taken from another device, a message given back to its box in Qt's form) drops its quote blocks, so the message goes out with the quoted lines as plain paragraphs although nobody touched them.

Measured in cloud run d338ebae7 (2026-12-27; the message's edit HTML, the box's import as an edit does it, the box's export, the send's teams_html_with_media), the same on main d11041c60 and in v0.6.8 434348c87:
- <p>before</p><blockquote><p>quoted line</p></blockquote> goes out as <p>before</p><p>quoted line</p>;
- <blockquote> with bold, italic and a link in it: they stay, the quote goes;
- <blockquote><p>q1</p><p>q2</p></blockquote><p>then text</p> goes out as three plain paragraphs;
- a reply's quote is not affected (it is kept apart from the box's text).

Qt's import keeps the quote on each block as its quote level (QTextFormat::BlockQuoteLevel; Qt's own Markdown writer gives "> quoted" after it); the box's export and its quote look go by the box's own quote mark only. A draft of this device keeps its quotes: the box's own importer puts it in.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 An edited message with a quote block goes out with it as Teams sends one (<blockquote>), whatever was changed elsewhere in the message, also over several edits in a row
- [x] #2 A quote with formatting, links or mentions in it keeps them and stays a quote; a quote followed by text and text followed by a quote keep their order and kind
- [ ] #3 In the edit box the quote looks as a quote typed there does (Teams' quote), and one undo takes the edit's whole import back
- [x] #4 A reply's quote is unchanged by this
- [x] #5 Tests run each shape through the edit, the send and the draft three times, each with a red drill
- [ ] #6 Editing a scheduled message, and a draft from another device, keep their quote blocks the same way
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Mark the quotes Qt's HTML import leaves as a quote level and margins as the box's own quote, in the import's own undo step (fixImported in desktop/src/richtext.cpp, beside TASK-1180's step).
2. Take every shape through edit, send and draft three times, each with a red drill.
3. Look at it live: an edit in OST, the message read back from the chat service, 0.6.9 as the counter-proof.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built (2026-12-27). Qt keeps an imported <blockquote> as the first block's quote level and as the margins of each block in it; the box's quote is a mark of its own, so the quote was gone in the box and in what was sent. The import now marks them.

Evidence, cloud run t1255f (the branch on main cd1ef789a): 33 tests of the box's export and the send paths passed. Four faults put in one at a time, each red only in rich_text.rs exported_code_blocks and with the shapes predicted: no block marked (every shape), the box not told after an import (Enter and the Quote button), the level without the margins (every quote of more than one block), only the last level's margins kept (the quote inside a quote).
#1: a_quote_stays_a_quote_however_often_it_is_edited and an_edited_quote_behaves_as_a_typed_one.
#2: a_quote_stays_a_quote_however_often_it_is_edited (bold, italic, a link; text before and after) and a_mention_in_a_quote_stays_a_mention_of_the_same_person.
#4: an_edited_reply_keeps_its_reply_quote_as_sent.
#5: every shape in QUOTES three times through edit and send, edit with undo and redo, and draft, with the four drills above.
#3 in part: one undo takes the import back (an_edited_quote_behaves_as_a_typed_one); its look next to a typed quote isn't checked yet. #6 in part: both ways end in the same import (a_message_put_in_front_keeps_its_quotes_and_the_typed_text_its_own and the draft rounds); a scheduled message and a draft from another device haven't been tried live. Both are in the slot of 2026-12-28, 10:15 UTC.

Two quotes right after each other and a quote inside a quote come back as one quote: the box has one quote level. Keeping them apart is a task of its own.

Built so far (#1167): #1, #2, #4 and #5, with their tests: an edited message keeps its quotes, in the box and as it is sent. Missing: #3 and #6, the live looks, in the next booked slot.

#3 and #6 tried in the running app against the mock (2027-01-01, cloud run mockrun, the real program against ost-mock-services; main f3593b13b1 with e78431b9dd, the message box's next change, on it). Both stay open.
#3: the edited message's quote and one typed under it in the same box have the same bar, edges, fill, left edge, width and text inset (read from the picture's pixels and the box), and one undo takes the whole import back, one redo brings it again. Missing: a line typed with Enter inside a quote keeps the first line's margins, so it stands 14 px further down than the imported quote's second line.
#6: a scheduled message opened for editing shows its quote, and the service gets it back as <blockquote>. A draft from another device lost it: the drafts list of the run named no author (OST sends none with a draft), and OST then took the draft's plain text alone, so the save and the sent message had no quote. A draft in one's own list is always one's own.
<!-- SECTION:NOTES:END -->
