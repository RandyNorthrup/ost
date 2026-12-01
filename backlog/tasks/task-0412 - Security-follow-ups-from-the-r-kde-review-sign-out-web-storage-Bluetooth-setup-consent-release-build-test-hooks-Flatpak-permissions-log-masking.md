---
id: TASK-0412
title: >-
  Security follow-ups from the r/kde review: sign-out web storage, Bluetooth
  setup consent, release-build test hooks, Flatpak permissions, log masking
status: In Progress
assignee:
  - '@t410'
created_date: '2026-12-01T06:48:00Z'
updated_date: '2026-12-01T06:48:00Z'
labels:
  - security
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A public static review of v0.2.1 (HEAD c6ff289) posted on r/kde raised five points. The v0.3.0 and v0.4.0 release notes do not answer them directly, although TASK-0313, TASK-0314, TASK-0315 and TASK-0317 worked on the same areas. Each point is checked again against current main and recorded as real (fixed here) or not real (with the evidence):

1. Web cookies and storage persist after sign-out.
2. The optional Bluetooth calling setup changes system D-Bus policy and can disable ModemManager.
3. A calendar test hook runs JavaScript supplied through local launch flags.
4. The Flatpak asks for network, Downloads and Secret Service.
5. Log masking is pattern-based.

Built so far (before this task): TASK-0313 per-profile web storage and a wipe on the restart after sign-out; TASK-0317 install-hfp-calls.sh lists changes, asks first, asks separately for ModemManager and --uninstall restores; TASK-0315 test-harness cargo feature with release builds refusing harness flags; TASK-0317 Flatpak --device=dri and justified finish-args; TASK-0314 scrub_secrets on every log event and PII masking on export.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Point 1 (sign-out web storage): result recorded with evidence; signing out or removing an account leaves none of that account's QtWebEngine cookies, local storage, IndexedDB, cache or service workers in any web profile OST uses, other accounts' storage is untouched, a test covers it, and a live sign-out of ost-test1 on linuxlt leaves the profile's storage folder gone or empty
- [ ] #2 Point 2 (Bluetooth calling setup): result recorded with evidence; nothing applies the D-Bus policy or ModemManager change silently (no package install script, no app start), the user sees every change and opts in explicitly, it can be undone with documented steps and a script, and SECURITY.md and PRIVACY.md describe it
- [ ] #3 Point 3 (test hooks): result recorded with evidence; every hook that runs caller-supplied JavaScript or exists only for harnesses is compiled out of or refused by release builds, CI and agent builds (agent-build.yml, wslbuild.sh, ghbuild.sh) keep the harness, and the release artifact is checked to have the hooks off
- [ ] #4 Point 4 (Flatpak permissions): result recorded with evidence; network, Downloads and Secret Service are each narrowed where possible without breaking sign-in, token storage or downloads, every remaining permission has a reason in the manifest, and the Flatpak is built and tested with a sign-in and a file download
- [ ] #5 Point 5 (log masking): result recorded with evidence; logs and exports mask e-mail addresses and UPNs, display names where logged, phone numbers, meeting join passcodes, file sharing tokens (?e=, tempauth, sig=, SAS), Authorization headers, refresh/ID/Skype tokens and client secrets in JSON bodies, and message bodies, using structured redaction of known secret fields as well as patterns, with unit tests
- [ ] #6 SECURITY.md, PRIVACY.md and docs updated; CHANGELOG entry under Unreleased
<!-- AC:END -->
