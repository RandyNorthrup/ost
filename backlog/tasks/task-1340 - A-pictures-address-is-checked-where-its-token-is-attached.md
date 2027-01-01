---
id: TASK-1340
title: A picture's address is checked where its token is attached
status: Done
assignee:
  - '@coverage-agent'
created_date: '2026-12-27T19:23:00Z'
updated_date: '2026-12-27T20:05:00Z'
labels:
  - engine
  - security
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
photo_versioned (src/api/directory.rs) puts the addresses of people's, teams' and chats' pictures together as text from the middle tier's base. That base is checked before (https, one of Teams' hosts), and the client refuses http by itself, so nothing can go out unencrypted. Neither can be seen at the place where the token is attached, and CodeQL's rule for unencrypted data reports it again each time the lines move. token_hosts::service_url makes the check on the finished address and encodes each part, as calendar.rs does.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Every address of photo_versioned is built by token_hosts::service_url, and the addresses stay what they were (the picture tests)
- [x] #2 A group chat's own picture has a test of its address, red when the stored image's address is left out
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far: photo_versioned gives a path and a query for each kind of picture and builds the address once, with token_hosts::service_url. The addresses are the same as before: the five picture tests against the test server pass unchanged. Cloud test run of this code: directory tests 28 passed, the library's 5003 passed, clippy clean. Drill: with the stored image's address left out, exactly a_group_chats_own_picture_goes_before_the_merged_one fails.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The addresses of people's, teams' and chats' pictures are built by token_hosts::service_url, which checks the finished address (https, one of Teams' hosts) where the token is attached and encodes each part. What OST asks for is unchanged. A group chat's own picture has a test of its address for the first time.
<!-- SECTION:FINAL_SUMMARY:END -->
