---
id: TASK-0574
title: >-
  App host: a tab's or stage view's first address outside its app's valid
  domains
status: To Do
assignee: []
created_date: '2026-12-06T04:13:00Z'
labels:
  - security
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From the Q25 re-audit (preview #1; TASK-0572 did the task-module part). OST frames a tab's contentUrl or a stage view's address and treats its origin (app_host.js firstOrigin) as the app's, even when it isn't on the app's validDomains, so that page gets getContext, authentication.getUser and the app frame's own NAA answers (SSO tokens, joined teams and chat members are already checked against valid domains in the backend). Teams documents the validDomains rule for dialogs; for tabs it checks contentUrl at setSettings (OST does too, M-02.2c), but a tab made another way (Graph) or a stage view may carry another address. Microsoft's own file-viewer tabs (Excel, Word, PowerPoint), Calendar stage views, Copilot SSR, OneNote and Whiteboard may rely on today's behaviour.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Teams desktop measured (testpc1/testpc2, test accounts) with a tab whose contentUrl is off its app's validDomains: whether it frames it and which TeamsJS calls it answers
- [ ] #2 OST matches it: a first address outside the app's valid domains gets no account answers or NAA tokens beyond what Teams gives, and Microsoft's first-party tabs and stage views still work (checked live)
<!-- AC:END -->
