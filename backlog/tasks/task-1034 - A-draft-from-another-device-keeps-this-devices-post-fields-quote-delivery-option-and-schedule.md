---
id: TASK-1034
title: >-
  A draft from another device keeps this device's post fields, quote, delivery
  option and schedule
status: Done
assignee:
  - '@compose-agent'
created_date: '2026-12-23T16:52:00Z'
updated_date: '2026-12-28T04:59:00Z'
labels:
  - compose
  - drafts
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When another device's draft arrives for a chat or channel that has a draft here, OST shows it as a conflict ("There's a draft saved from another platform"). "Use this version" builds a new draft from the remote one, so the local draft's post fields (subject, headline, banner, reply setting, other channels), quote, delivery option and schedule are dropped without a word. A lost schedule matters most: the message then goes at once when sent. A local draft with a post's fields and no text (TASK-1024) also becomes a conflict, where adopting the remote text and keeping the fields would fit better. Found in the 0.6.4 audit of drafts with post fields only (Codex on #901). Not new: 0.6.3 drops the quote, delivery option and schedule the same way. Before building it, compare what Teams desktop does in the same conflict (which version's options it keeps, and whether it says so).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Teams desktop's behaviour in the same conflict is recorded in the task (options kept, dropped or shown)
- [x] #2 "Use this version" keeps the local draft's post fields, quote, delivery option and schedule, or says plainly which it drops, matching Teams where Teams decides
- [x] #3 A local draft with post fields and no text takes another device's text and keeps its fields, with no conflict
- [x] #4 Tests for each option kept or named, and for the fields-only case; red drills
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. roam_step: a draft here with no text (post_fields_only) takes the other device's text, in both places where it is a conflict now.
2. Rows for it in the test table; written text here still asks.
3. Red drills: the rule taken out, and each option dropped in taken_draft.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Teams' side, live 2026-12-24 03:51-03:56 UTC (testpc1, Teams desktop as OST Test 1; nothing sent, drafts discarded and read back):
- Roaming stays off here: four drafts sat 1-4 minutes (longer than the 60/120 s roam debounce) and Teams sent no POST/PUT .../users/ME/drafts; nothing in localStorage or the settings stores names enableRoamMessageDraft (the ECS reply on winpc, docs/spec §18, doesn't set it). So Teams shows no draft from another device and no conflict in this tenant; OST's behaviour is covered by its own tests.
- What Teams keeps for a draft with a quote (1:1 chat, Reply with quote): the quote is in the draft's content as the compose card, before the text: <card class="skipProofing" itemscope="QuotedReplyCard" itemid="<32 hex>" data-itemprops="{from, messageId, preview, timestamp, userName, quotedMessageReplyChainId, emojis}"> </card><p>text</p>. properties.qtdMsgs is present but empty. So a roamed Teams draft carries its quote in the HTML.
- A schedule is kept twice: properties.sendAt (ms, "1798128000000") and draftDetails.clientDraftProperties.scheduledSendTime (ISO). The service keeps properties (mentions, cards, files, links per §18; sendAt not yet seen roamed) and drops draftDetails.
- Important and a schedule don't mix: setting a schedule put the delivery option back to Standard (the IMPORTANT! label went), and picking Important afterwards didn't take (importance "" in the store, no label).
- Drafts lists it as "You: Quoted message T1034Q draft", with no schedule mark.

2026-12-25 check: #1 ticked: Teams' side is recorded above (live 2026-12-24 03:51-03:56 UTC, testpc1: roaming is off in this tenant, so Teams shows no other device's draft and no conflict; what its drafts keep). The code is c3fcd51ec (taken_draft keeps quote, schedule, delivery option and post fields), Released in v0.6.5 (#939, merged into main by #960). #2-#4 not ticked yet: the tests and red drills for each option and for the fields-only case are not recorded here.

2026-12-28, what is left (read in the code): #2's code is on main, taken_draft in backend.rs with a test of each option; the decision is roam_step in backend_roam_step.rs. #3 is not: a draft here with a post's fields and no text still becomes a conflict. Local branch parked/local-1058 (be55bfeadb, on the 0.6.4 line) has it in 35173c46c0 and d114d49e1c: roam_step takes the other device's text when post_fields_only holds for the draft here, with its rows in the test table. To port: that rule and its rows; then the red drills for #4.

2026-12-28, #2 to #4 (cloud run t1034 on f25739a475): roam_step takes the other device's text where nothing is written here (takes_their_text), for the shared draft and for another device's own; a quote picked here still asks when the other draft quotes another message, which would replace it. Desktop tests 1687 passed, 0 failed; clippy clean both ways. Red drills, each at its predicted assertion: the rule taken out in either place, the quote not looked at, and taken_draft dropping the schedule, the delivery option, the post's fields or the quote. Parked local-1058's rule and rows are ported with this.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Another device's text now joins a draft here that has none yet: a channel post with only its fields set, or a box with only a schedule, a delivery option or a quote, keeps those and takes the text without a conflict. If both sides quote different messages OST still asks. Taking the other device's version of a written draft keeps this device's options (since 0.6.5). Each option and each case has a test and a red drill. Not seen live: roaming is off in the test tenant.
<!-- SECTION:FINAL_SUMMARY:END -->
