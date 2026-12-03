---
id: TASK-0458
title: 'Network plumbing: shared HTTP client, config and token caches, more workers'
status: Done
assignee:
  - '@agent-network'
created_date: '2026-12-03T01:50:00Z'
updated_date: '2026-12-03T04:43:00Z'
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
- [x] #1 One shared, pooled HTTP client (connect timeout, read timeout, the token-host redirect policy) serves every TeamsClient, and ad-hoc reqwest clients that send tokens use it (or a shared plain client when they send none); HTTP/2 is negotiated where the server offers it
- [x] #2 Config::load is served from an in-process cache, invalidated on save and when config.toml changes on disk, so the keyring is read once per change; no lock is held across a keyring prompt
- [x] #3 access_token_expiring and brokered_tokens reuse an unexpired token per scope and identity (single flight), cleared on sign-out and on a new sign-in
- [x] #4 The backend runtime has more than 2 workers, and large upload file reads run off the async workers
- [x] #5 Debug-level timing logs for requests, new connections and token mints, with no tokens in them
- [x] #6 Unit tests cover the caches: expiry, invalidation and sign-out clearing
- [x] #7 Measured on a test PC before and after: chat list load, opening 3 chats from cold start, a channel open (3 runs each)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Instrument first (ost_net timing logs, --perf-test harness) and build that as the "before".
2. Shared token/transfer/plain clients in token_hosts; route ad-hoc token clients through them.
3. Config cache keyed by profile and file stamp, invalidated on writes.
4. Token cache (single flight, expiry-aware) for access_token_expiring and brokered_tokens.
5. Workers 4..8; tokio::fs::read for large uploads.
6. Interleaved before/after cold-start runs on testpc2.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Measured on testpc2 (WSLg, software rendering) as OST Test 3 with `--perf-test`. Each run was a cold start, and the before and after runs alternated: before = f2b3efc4 (the timing logs only), after = f6112def. The machine was shared with other agents' builds, at load 3 to 17, so the UI times are noisy. The request-level numbers are steady from run to run. Six runs each; the table shows medians, with the range in brackets.

| Cold start, `--perf-test` | Before | After |
| --- | --- | --- |
| Chat list first shown (from launch) | 64.2 s (35.0–66.9) | 37.3 s (35.1–62.5) |
| Launch to the first chat's messages | 70.4 s (37.1–73.5) | 41.6 s (38.6–69.2) |
| Chat 1 "OST Personal 2", click to messages | 6.5 s (2.1–7.6) | 4.2 s (3.2–13.6) |
| Chat 2 "OST Personal 1, +2" | 1.29 s (0.99–2.63) | 1.46 s (0.87–2.26) |
| Chat 3 "OST Personal 2 and OST" | 1.27 s (1.16–2.27) | 0.96 s (0.74–1.57) |
| Channel OST Test Team › General | 3.02 s (2.49–4.41) | 2.78 s (2.12–3.62) |

Per run, from the `ost_net` debug log (about 160 TeamsClient requests per run):

| Per run | Before | After |
| --- | --- | --- |
| Median TeamsClient request | 213–267 ms (142 in one run) | 123–142 ms |
| Message-list loads (12 per run), mean | 375–649 ms | 181–264 ms |
| New TCP+TLS connections | 113–115\* | 22–25 |
| Time spent opening connections | 20–35 s | 3.2–3.9 s |
| Config reads (file + keyring) | 221–229 (1.8–4.1 s) | 4–11 (0.1–0.4 s) |
| Azure AD token mints | 34–36 (14–19 s) | 11 (1.9–2.6 s); 25 reused |

\* Before, only TeamsClient's own client counted its connections. The ad-hoc clients (presence, search, Substrate) opened more connections that weren't counted.

- Every request was HTTP/2 in both builds. Before, though, each new client opened its own connection, so nothing was multiplexed.
- The error answers were the same in both builds: two 401s per start from CSA's Skype-token bearer, which happen on main too. One after run also got transient Graph 503s on thumbnails.
- The chat list's first showing is dominated by start-up work on the GUI thread (QML under software rendering). The before runs fell into two groups, about 35 s or about 65 s; the after runs mostly stayed near 35 s. Most of the chat-open time beyond the requests is also UI work. The other agents' conversation-load and chat-list changes cover that part.

Left alone on purpose: calling signaling and Trouter clients (another agent is working on SRTP/SDP; these run once per call or session), and cloud_attach.rs (another agent's UTF-8 fix). The read timeout (60 s) is on the API client only; uploads use transfer_client() (no read timeout), because in reqwest 0.13 the read timeout also covers sending the body before the answer's headers arrive.
CodeQL flagged a second http:// literal added to the plain-http test; the test is back as it was on main.

Codex review (P2): Loop's forceRefresh went through access_token_expiring, which would hand back the kept token. Added oauth::access_token_fresh (mints a new token and replaces the kept one); loop_page::token uses it when forced. Clippy (workspace + desktop, -D warnings) and the token_cache tests pass on testpc1.

Codex review (P2): Channel Agent provisioning (project_agent.rs) allows 180 s before answering; it now goes through the transfer client so the 60 s read timeout doesn't cut it short.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Randy said loading conversations "takes forever". This is the network plumbing under every request. The perf review's C-5 and C-6 findings were re-checked on 6a611f67.

## Cause
- `token_hosts::http_client()` built a new `reqwest::Client` for every `TeamsClient::new` (about 286 call sites), and about 70 other places built their own with `reqwest::Client::new()`. Each API call opened a new TCP and TLS connection and reloaded the CA roots. Nothing set a connect or read timeout.
- `Config::load` read and parsed config.toml and asked the keyring (several D-Bus calls) on every call: every `TeamsClient::new`, plus 93 direct calls. Some of those run on the GUI thread.
- `access_token_expiring` and `brokered_tokens` asked Azure AD for a new token on every call. The presence poll alone did 60 or more an hour, search suggestions one per typing pause, a channel upload one per 5 MiB chunk.
- The engine runtime had 2 worker threads, and upload files of up to 250 MiB were read on them.

## Fix
- **One pooled client** (`token_hosts::http_client()`, a `OnceLock`). It keeps its connections and TLS sessions and negotiates HTTP/2 through ALPN where the server offers it (reqwest 0.13's `native-tls` feature includes ALPN). It has a 10 s connect timeout, a 60 s read timeout, a 90 s idle-connection timeout, and the same token-host redirect policy and https-only rule as before.
  - `transfer_client()` is the same client without the read timeout, for uploads. In reqwest 0.13 the read timeout also covers sending the body before the answer's headers arrive, so a slow upload would otherwise fail.
  - `plain_client()` is for requests that carry no token.
  - The ad-hoc `reqwest::Client::new()` calls that send tokens now use the shared clients: 72 sites in `src/api`, `src/auth` and `desktop/src/backend.rs`, including the presence poll. The emoticon picture client is shared too.
  - Left as they were: calling signaling and Trouter (another agent is working on SRTP/SDP; these run once per call or session), and `cloud_attach.rs` (another agent's UTF-8 fix).
- **Kept config** (`Config::shared()`, `Config::load()` returns a copy). The config is read from the file and the keyring once, then reused.
  - It's read again when config.toml's modification time, size or inode changes, or when this run writes a config file or changes where the tokens are kept (`write_private`, `memory_set`, `clear_tokens`).
  - No lock is held while the file or the keyring is read, so a keyring waiting on its unlock prompt doesn't block a caller that finds the config already kept.
  - A read that was under way when the cache was invalidated, or while the file changed, isn't kept.
- **Kept minted tokens** (`auth::token_cache`). Tokens are keyed by scope and identity: profile, sign-in flow, tenant and account MRI, plus the app, origin and claims for brokered tokens.
  - A token is reused until 5 minutes before it expires. Callers asking at the same time share one mint.
  - Errors, and tokens that don't say how long they last, aren't kept.
  - The cache is cleared on sign-out, logout and every new sign-in.
  - An embedded app's `forceRefresh` mints a new token (`brokered_tokens_fresh`).
- **Workers:** the engine runtime has one worker per CPU, clamped to 4..8.
- **File reads:** large upload reads use `tokio::fs::read`: chat and channel files, OneDrive uploads, video clips.
- **Timing logs** at debug level under the `ost_net` target (`RUST_LOG=warn,ost_net=debug`). They cover each TeamsClient request (status, HTTP version, time, connections opened meanwhile), each new connection, TeamsClient::new, config reads, and token mints and reuses. They log no tokens or query strings, and paths have their ids replaced with `…`.
- `--perf-test` (test-harness builds) times the chat list, three chat opens and a channel open from a cold start.

## Measurements
Measured on testpc2 (WSLg, software rendering) as OST Test 3 with `--perf-test`. Each run was a cold start, and the before and after runs alternated: before = f2b3efc4 (the timing logs only), after = f6112def. The machine was shared with other agents' builds, at load 3 to 17, so the UI times are noisy. The request-level numbers are steady from run to run. Six runs each; the table shows medians, with the range in brackets.

| Cold start, `--perf-test` | Before | After |
| --- | --- | --- |
| Chat list first shown (from launch) | 64.2 s (35.0–66.9) | 37.3 s (35.1–62.5) |
| Launch to the first chat's messages | 70.4 s (37.1–73.5) | 41.6 s (38.6–69.2) |
| Chat 1 "OST Personal 2", click to messages | 6.5 s (2.1–7.6) | 4.2 s (3.2–13.6) |
| Chat 2 "OST Personal 1, +2" | 1.29 s (0.99–2.63) | 1.46 s (0.87–2.26) |
| Chat 3 "OST Personal 2 and OST" | 1.27 s (1.16–2.27) | 0.96 s (0.74–1.57) |
| Channel OST Test Team › General | 3.02 s (2.49–4.41) | 2.78 s (2.12–3.62) |

Per run, from the `ost_net` debug log (about 160 TeamsClient requests per run):

| Per run | Before | After |
| --- | --- | --- |
| Median TeamsClient request | 213–267 ms (142 in one run) | 123–142 ms |
| Message-list loads (12 per run), mean | 375–649 ms | 181–264 ms |
| New TCP+TLS connections | 113–115\* | 22–25 |
| Time spent opening connections | 20–35 s | 3.2–3.9 s |
| Config reads (file + keyring) | 221–229 (1.8–4.1 s) | 4–11 (0.1–0.4 s) |
| Azure AD token mints | 34–36 (14–19 s) | 11 (1.9–2.6 s); 25 reused |

\* Before, only TeamsClient's own client counted its connections. The ad-hoc clients (presence, search, Substrate) opened more connections that weren't counted.

- Every request was HTTP/2 in both builds. Before, though, each new client opened its own connection, so nothing was multiplexed.
- The error answers were the same in both builds: two 401s per start from CSA's Skype-token bearer, which happen on main too. One after run also got transient Graph 503s on thumbnails.
- The chat list's first showing is dominated by start-up work on the GUI thread (QML under software rendering). The before runs fell into two groups, about 35 s or about 65 s; the after runs mostly stayed near 35 s. Most of the chat-open time beyond the requests is also UI work. The other agents' conversation-load and chat-list changes cover that part.

## Tests
- `auth::token_cache` tests: reuse until near expiry, renewal with 5 minutes or less left, expiry, keys kept apart, clearing (including a mint under way), forceRefresh, errors not kept, and 8 concurrent callers sharing one mint.
- `config::storage_tests`: a kept config isn't read again, another profile gets its own, a replaced or rewritten or removed file is read again, invalidation (including mid-read), and a write invalidates the process cache.
- `net::tests`: request names leave out the query and ids.
- `token_hosts`: the shared client still refuses plain http (the existing test).
- On testpc2: the 27 tests above with `cargo test --lib`, and the harness build ran the perf runs.

PR #165.
<!-- SECTION:FINAL_SUMMARY:END -->
