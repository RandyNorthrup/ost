---
id: TASK-0520
title: >-
  Post-quantum hybrid TLS (X25519MLKEM768) wherever OST controls TLS, with a
  negotiated-group diagnostic
status: Done
assignee:
  - '@claude-pqc'
created_date: '2026-12-04T03:13:00Z'
updated_date: '2026-12-04T06:56:00Z'
labels:
  - security
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Measure which key-exchange group OST's TLS (OpenSSL via native-tls, QtWebEngine) negotiates with Microsoft's endpoints, make OST offer X25519MLKEM768 first with TLS 1.3 preferred and TLS 1.2 the only fallback, and record the negotiated group. Built so far: native-tls 0.2.18 already defaults to TLS 1.2 minimum.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Negotiated groups measured per platform (Linux, Windows 11 testpc1, macOS) against login.microsoftonline.com, teams.microsoft.com, *.skype.com, trouter, Graph and SharePoint, before and after, recorded in docs/security/cryptography.md
- [x] #2 OST's HTTPS and WebSocket clients offer X25519MLKEM768 first where the TLS library supports it, prefer TLS 1.3, and refuse TLS 1.0/1.1
- [x] #3 QtWebEngine's ML-KEM support is checked and documented
- [x] #4 A command or startup diagnostic records the negotiated TLS version, group and cipher, covered by a test
- [x] #5 SChannel/Security.framework and the rustls + aws-lc-rs alternative are evaluated and the decision documented
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Measure groups with openssl s_client (defaults, -groups X25519MLKEM768) on Arch, Ubuntu 26.04 WSL on testpc1; SChannel ClientHello on testpc1; macOS URLSession; QtWebEngine via qmltestrunner + Cloudflare trace
2. src/tls.rs: offered_groups (in-memory handshake), negotiated(), probe(); teams-cli tls-check; desktop startup log line
3. Explicit TLS 1.2 minimum for reqwest shared_builder and the WebSocket connector
4. Tests against local OpenSSL servers: hybrid-only server, TLS 1.2 P-384 server, TLS 1.1 server
5. Document SChannel/Security.framework/rustls evaluation
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Measured 2026-12-03: Linux (Arch OpenSSL 3.6.4, Ubuntu 26.04 OpenSSL 3.5.5 in testpc1 WSL) offer X25519MLKEM768 first; every Teams endpoint picks secp384r1/secp521r1 (HRR), refuses X25519 and ML-KEM; api.flightproxy is TLS 1.2 only. statics CDN negotiates X25519MLKEM768 on one edge.
- SChannel (testpc1, build 26200, curl.exe): x25519/P-256/P-384, TLS 1.3, no ML-KEM. macOS 15.7.9 URLSession: kex=X25519. QtWebEngine 6.10.2 (Chromium 134): kex=X25519MLKEM768.
- teams-cli tls-check run in testpc1 WSL matches s_client.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Hybrid post-quantum TLS wherever OST controls it, with diagnostics (PR #220).

Measured on 2026-12-03:

- **What OST offers:** X25519MLKEM768 first, on every package. Every package uses the system OpenSSL, 3.5 or later; checked on Arch (3.6.4) and on Ubuntu 26.04 (3.5.5) in WSL on testpc1, Windows 11.
- **What Microsoft picks:** every Teams endpoint chooses secp384r1 or secp521r1 through a HelloRetryRequest and accepts no ML-KEM group. That covers sign-in, Teams, the Skype APIs, chat, Trouter, Graph, Substrate and SharePoint.
- **TLS 1.2:** api.flightproxy speaks TLS 1.2 only.
- **Other stacks:**
  - QtWebEngine 6.10.2 offers X25519MLKEM768.
  - SChannel (Windows 11 build 26200) and macOS 15.7.9 URLSession offer only X25519. These are for reference only: OST has no native Windows or macOS build.
- **Before and after are the same on the wire:** Microsoft decides.

Changes:

- `src/tls.rs` adds `offered_groups` (an in-memory handshake), `negotiated` and `probe`.
- `teams-cli tls-check` and a desktop startup log line report them.
- TLS 1.2 is now an explicit minimum in `token_hosts::shared_builder` and `trouter::websocket::tls_connector` (native-tls).
- Tests against local OpenSSL servers:
  - a server that accepts only the hybrid negotiates X25519MLKEM768 with OST's HTTP client;
  - a TLS 1.2 server on P-384 still works, as the fallback;
  - a TLS 1.1 server is refused.
- On Linux, OST keeps the system OpenSSL so that distribution crypto policies, FIPS mode and security updates apply.
- A Windows or macOS port should use rustls with aws-lc-rs and rustls-platform-verifier. This is documented.
<!-- SECTION:FINAL_SUMMARY:END -->
