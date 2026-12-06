---
id: TASK-0572
title: 'Q25 audit: web page, packaging and CI low findings, second batch'
status: To Do
assignee: []
created_date: '2026-12-06T02:25:00Z'
labels:
  - security
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Low findings from the Q25 re-audit's round 2 and its preview, and plausible ones to verify, in OST's web views and injected scripts, QML, packaging and CI. docs/security/audit-2026-12-05.md lists each with its first verdict; TASK-0568 is the full list. Each item: fix it if confirmed, or record why it is rejected after checking.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 media_gate.js gates frames reached through window[n]/frames[n]/window.open, and the Media permission opens the gate only in frames on the app's valid domains (round 1 #13, round 2 #18)
- [ ] #2 OdspCopilotPane's subframes navigate only to https, about: and blob: (round 1 #19)
- [ ] #3 A page's own window.print() in a hosted app goes through the same gate as ostPrint (preview #19)
- [ ] #4 Custom emoji ids are validated before they reach a URL or HTML (round 1 #30)
- [ ] #5 VideoFilterHost keeps its socket address out of the page's globals, and the loopback servers check Origin (round 1 #29)
- [ ] #6 Tab, task-module and stage-view addresses: verified against what Teams accepts; frames outside the app's valid domains get no TeamsJS account answers or NAA tokens beyond Teams' (preview #1)
- [ ] #7 The AUR ost package's source archive is checked against a release-attested sum; the aur job's attestation check names the source ref and signer workflow (round 1 #26, preview #30)
- [ ] #8 Launchpad .dsc fallbacks are signature-checked and the signer container's base image is pinned by digest (round 1 #31)
- [ ] #9 The Flatpak's login1, NetworkManager, BlueZ, Downloads and PipeWire grants are reviewed against the features and their manifest comments say what each allows (round 1 #27)
- [ ] #10 fluid-loader.js has a recorded provenance (preview #30)
<!-- AC:END -->
