---
id: TASK-0786
title: >-
  Web pages: inner pages signed in from OST's own tokens after a sign-in in the
  browser (#402)
status: To Do
assignee: []
created_date: '2026-12-13T21:37:00Z'
labels:
  - sign-in
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
After the browser (device-code) sign-in that a passkey kept in a password manager needs (TASK-0774), OST's web profile has no Microsoft web session, so inner pages that rely on it showed Microsoft's sign-in inside OST. Randy: no documented limits; a 1Password-passkey user must be able to use all of OST, inner pages included, like Teams, with no script injected into Microsoft's pages. Each page type is fed from OST's own tokens the way Teams feeds its embedded content: SharePoint and OneDrive through SharePoint's NativeClient/Authenticate (its SPOIDCRL cookie put into the profile natively by the web sign-in plugin of TASK-0773), token-fed pages (Immersive Reader, Loop, PowerPoint Live, TeamsJS getAuthToken/NAA apps) verified. Pages that sign themselves in with MSAL in the page (SharePoint start page, some web apps) need Microsoft's web session, which on unmanaged Linux only a PRT gives: TASK-0783 (opt-in device registration).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 For a work account's device-code session, OST signs the tenant's SharePoint and OneDrive hosts in from its own token (NativeClient/Authenticate, SPOIDCRL as a session cookie set natively, no page script), refreshed while OST runs, and those pages (OneDrive, Lists, SharePoint pages, the Stream player) load signed in without Microsoft's page
- [ ] #2 The OneDrive Copilot pane signs its OneDrive host in natively the same way, with the old in-page path only where the plugin is missing
- [ ] #3 Every inner page type is measured live after a device-code sign-in (--inner-pages-test) and the PR carries a table of page type -> mechanism -> signed in today / waits on TASK-0783
- [ ] #4 Unit tests for the cookie parsing, the host checks, the request to NativeClient/Authenticate and the redacted Debug; the packages install libost-websso.so beside the binary and a CI check fails without it
<!-- AC:END -->
