---
id: TASK-0773
title: >-
  Sign-in: SSO through Microsoft's Linux identity broker on Intune-enrolled
  machines
status: In Progress
assignee:
  - '@shell-agent'
created_date: '2026-12-13T17:05:00Z'
updated_date: '2026-12-26T05:45:00Z'
labels:
  - sign-in
  - security
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
On an Intune-enrolled Linux device, Microsoft's identity broker (D-Bus com.microsoft.identity.broker1, /com/microsoft/identity/broker1, interface com.microsoft.identity.Broker1; methods getAccounts, acquirePrtSsoCookie, acquireTokenSilently, acquireTokenInteractively, getLinuxBrokerVersion, each taking ("0.0", correlation id, JSON)) holds the device's PRT. Edge, Siemens' linux-entra-sso and teams-for-linux (its ADR 012) use it: acquirePrtSsoCookie (ssoUrl with ESTS's sso_nonce) returns {cookieName: x-ms-RefreshTokenCredential, cookieContent} (cookieItems[0] on broker 2.0.2+, which also dropped D-Bus introspection). The browser sends it as a request header on main- and sub-frame requests to login.microsoftonline.com, so Microsoft signs the web profile in silently. For OST that would give the embedded web pages the Microsoft session a device-code sign-in lacks (issue #402), satisfy compliant-device Conditional Access (docs/security/hardening.md notes OST has no broker code today), and allow a silent sign-in with the PRT (acquireTokenSilently), as Edge does.

What is built is in the implementation notes (Built so far). Constraints: QML can't add request headers, so this needs a QWebEngineUrlRequestInterceptor in C++, in a plugin loaded only with the web views (OST doesn't link Qt WebEngine at start-up, TASK-0492). The broker's interface is undocumented by Microsoft and changed shape in 2.0.2. Testability gap: none of our machines has the broker (testpc2 WSL checked 2026-12-13); it needs an Intune-enrolled Linux test device, a tenant decision for Randy.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 With the broker present and an account registered, OST's embedded web pages are signed in to Microsoft without a prompt (PRT SSO header on login.microsoftonline.com requests, following sso_nonce)
- [ ] #2 With the broker present, OST signs in silently with the device's account (no embedded sign-in, no device code)
- [x] #3 Without the broker, nothing changes (no D-Bus errors surfaced, no start-up cost; Qt WebEngine still loads lazily)
- [x] #4 Both broker response shapes (2.0.1 and 2.0.2+) are handled; tested with a D-Bus mock
- [ ] #5 Checked live on an Intune-enrolled Linux device (the ost-intune VM on the MacBook, enrolled since 2026-12-13, until the trial ends on 2027-01-12)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Rust (desktop/src/web_sso.rs): one look at the session bus when a web page is first wanted (NameHasOwner, ListActivatableNames); without the broker stop for the run (no call, no plugin, no error). With it: getAccounts, the account with OST's address (first sign-in: the only one), acquirePrtSsoCookie with ssoUrl both inside authParameters (3.x) and beside them (2.0.1); read cookieItems[0] or cookieName/cookieContent; checked to be the PRT header with JWT characters; refreshed every 25 min.
2. C++ plugin (desktop/src/websso_plugin.cpp): QWebEngineUrlRequestInterceptor adding the header to main/sub-frame https requests to login.microsoftonline.com only; built by build.rs as libost-websso.so against Qt WebEngine, carried inside ost-desktop (include_bytes), loaded by webengine.cpp from a sealed memfd only once the broker gave a cookie.
3. QML: Main.qml webAppsProfile makes a WebSso lazily (warm, renewal, sign-in), WebProfile.shared() attaches its profile.
4. Tests: zbus peer-to-peer mocks of the bus (no broker / bus without answers / broker startable) and of brokers 2.0.1, 3.x and an error; pure tests of requests, parsing, account choice, header safety and Debug redaction.
5. Docs: docs/desktop.md, docs/security/hardening.md, unsafe-audit.md.
6. Live: ghbuild, then an AppImage in the Intune-enrolled Ubuntu 24.04 VM (ost-intune on the MacBook) as ost-test3.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far (2026-12-17, PR #572): the embedded web pages' single sign-on through the identity broker.
- Rust (web_sso.rs): one look for the broker on the session bus; getAccounts then acquirePrtSsoCookie (as Teams desktop's client, then Edge's), both answer shapes (2.0.1 top level, 3.x cookieItems), account by OST's address; the cookie fetched again before it leaves the store (its lifetime less 30 s) and within ~2 s of a sign-in using it; a refresher generation so an old refresher's result never comes back after an account change or sign-out.
- C++ plugin libost-websso.so: the PRT SSO cookie in the profile's store, host-only for https://login.microsoftonline.com, Secure, HttpOnly, session only (not a header: headers follow redirects); taken out after its sign-in request, at its lifetime, on sign-out; Qt 6.11's OnlyPersistentCookies set as the profile is held, before any page loads.
- Tests: D-Bus peer-to-peer mocks of no broker, a mute bus, brokers 2.0.1 / 3.x / a refusal, another user's device; the redirect test (--websso-redirect-test) shows the credential reaches only the sign-in host.
- Live: the Intune-enrolled Ubuntu 24.04 VM (broker 3.0.2) as ost-test3, 2026-12-14 and 2026-12-15 against real ESTS with Chromium's net log: Microsoft's page showed "Pick an account: OST Test 3, Signed in", one click, no password, the app signed in; the cookie went only to login.microsoftonline.com.
Open: AC #1 shows Microsoft's account picker ("Signed in", one click) rather than no prompt at all; AC #2 (OST's own sign-in silently through acquireTokenSilently, no device code) is not built; AC #5 covers the web pages only so far.

2026-12-26 (coordinator): #5's text corrected: the enrolled device exists (ost-intune, since 2026-12-13; it goes when the Intune trial ends on 2027-01-12, clean-up from 2027-01-05), so no decision is waited for; the description's "a tenant decision for Randy" is out of date for the same reason. Priority high while that deadline runs: #2 built and #1's parity answer, then #5 on the VM, before 2027-01-05.
<!-- SECTION:NOTES:END -->
