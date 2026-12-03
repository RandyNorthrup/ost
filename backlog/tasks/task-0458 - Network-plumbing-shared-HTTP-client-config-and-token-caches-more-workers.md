---
id: TASK-0458
title: 'Network plumbing: shared HTTP client, config and token caches, more workers'
status: In Progress
assignee:
  - '@agent-network'
created_date: '2026-12-03T01:50:00Z'
updated_date: '2026-12-03T01:50:00Z'
labels:
  - performance
  - network
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Loading conversations "takes forever". Every API call builds a new reqwest Client (fresh TCP+TLS handshake, CA roots reloaded), Config::load re-reads config.toml and asks the keyring on every call, and access_token_expiring / brokered_tokens mint a new Azure AD token on every call (the presence poll alone mints 60+ an hour). The backend runs on 2 tokio workers.

Verified in the perf review (C-5, C-6) on 7b54ab60; re-checked on 6a611f67.

Built so far: token_hosts::http_client() exists (https only, token-host redirect policy) but is built per TeamsClient; broker.rs keeps its own cache for embedded apps' brokered tokens; a few callers (loop_page, msgactions, directory, app_details) keep small token caches of their own.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 One shared, pooled HTTP client (connect timeout, read timeout, the token-host redirect policy) serves every TeamsClient, and ad-hoc reqwest clients that send tokens use it (or a shared plain client when they send none); HTTP/2 is negotiated where the server offers it
- [ ] #2 Config::load is served from an in-process cache, invalidated on save and when config.toml changes on disk, so the keyring is read once per change; no lock is held across a keyring prompt
- [ ] #3 access_token_expiring and brokered_tokens reuse an unexpired token per scope and identity (single flight), cleared on sign-out and on a new sign-in
- [ ] #4 The backend runtime has more than 2 workers, and large upload file reads run off the async workers
- [ ] #5 Debug-level timing logs for requests, new connections and token mints, with no tokens in them
- [ ] #6 Unit tests cover the caches: expiry, invalidation and sign-out clearing
- [ ] #7 Measured on a test PC before and after: chat list load, opening 3 chats from cold start, a channel open (3 runs each)
<!-- AC:END -->
