---
id: TASK-1023
title: A picture that can't upload says so in a sentence, not the raw error
status: Done
assignee:
  - '@compose-agent'
created_date: '2026-12-23T07:28:00Z'
updated_date: '2026-12-27T07:22:00Z'
labels:
  - compose
  - reliability
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When a message's pasted or attached picture can't upload (no network, a refused upload), the status bar shows the raw error, with the service's address: "Couldn't send the picture: Media create failed: error sending request for url (https://…/v1/objects/): client error (Connect): …". It stays there after the message is later sent. Teams shows a short sentence. The message itself already comes back to its box.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A picture upload that fails shows one clear sentence (as a message with files does), never the raw error or a URL
- [x] #2 The status clears once the message is sent
- [x] #3 Tests fail on the raw error and on a status left after the send, with their red drills
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. One sentence for each way a picture does not go.
2. The sentence ends once a message has gone to that chat.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built: picture_not_sent_text says why in the words every refused action uses when the service or the connection failed, Send's words when the picture's file cannot be read, and otherwise only that the picture did not go. The log has the stage and a code. Teams has no text for these cases, so they are OST's own.

The sentence goes away once a message has gone to the same chat (a reply counts for its channel), a scheduled message and a post with a banner too; not for another chat's message, and not when the status line says something else by then. An upload that fails after signing out or in again says nothing to the next account.

Tests: backend_chat_picture_status_tests.rs (seven).

Red without it: the raw error in the sentence (F1), the sentence left after a plain send (F2), an end that never comes (F3), and the missing look at the sign-in (F4) each turn their own tests red.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A picture that cannot upload says so in one short sentence, never with the raw error or an address, and the sentence goes once the message is sent. Not tried in the running app.
<!-- SECTION:FINAL_SUMMARY:END -->
