---
id: TASK-0572
title: 'Q25 audit: web page, packaging and CI low findings, second batch'
status: Done
assignee:
  - '@claude-q25-web2'
created_date: '2026-12-06T02:25:00Z'
updated_date: '2026-12-06T04:13:00Z'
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
- [x] #1 media_gate.js gates frames reached through window[n]/frames[n]/window.open, and the Media permission opens the gate only in frames on the app's valid domains (round 1 #13, round 2 #18)
- [x] #2 OdspCopilotPane's subframes navigate only to https, about: and blob: (round 1 #19)
- [x] #3 A page's own window.print() in a hosted app goes through the same gate as ostPrint (preview #19)
- [x] #4 Custom emoji ids are validated before they reach a URL or HTML (round 1 #30)
- [x] #5 VideoFilterHost keeps its socket address out of the page's globals, and the loopback servers check Origin (round 1 #29)
- [x] #6 The AUR ost package's source archive is checked against a release-attested sum; the aur job's attestation check names the source ref and signer workflow (round 1 #26, preview #30)
- [x] #7 Launchpad .dsc fallbacks are signature-checked and the signer container's base image is pinned by digest (round 1 #31)
- [x] #8 The Flatpak's login1, NetworkManager, BlueZ, Downloads and PipeWire grants are reviewed against the features and their manifest comments say what each allows (round 1 #27)
- [x] #9 fluid-loader.js has a recorded provenance (preview #30)
- [x] #10 The release job's licence check doesn't execute the AppImage (extraction without running its runtime, or isolated with no network and no secrets), with the same result
- [x] #11 prune-runs.yml matches a run to a pull request by its event and head repository before its branch name
- [x] #12 Task-module addresses verified against what Teams documents (a dialog's URL must be on the app's validDomains) and enforced for every dialog; the tab and stage-view remainder is TASK-0574 (preview #1)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Check out q25-lows-web; read each finding in the audit report.
2. Web/QML: media_gate.js realms + origin-gated allow script (WebApp.qml); OdspCopilotPane sub-frame schemes; onPrintRequested gate; custom emoji id validation + message_html; VideoFilterHost socket closure + loopback Origin/single connection; task-module URLs vs validDomains and foreign firstOrigin (verify Teams first).
3. Packaging/CI after #262 merges and a rebase: AUR source archive in sums + attestation flags; Launchpad .dsc gpgv or drop; signer image digest; Flatpak grant review; fluid-loader provenance record + CI check.
4. Tests for each (media_gate.test.mjs, Rust unit tests, QML/JS tests), fmt here, builds/tests on testpc2 or ghbuild.
5. One PR (two if packaging waits for #262), CI/CodeQL/Codex clean, DRY merge gate.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- #1 media_gate.js: windows reached through window[n]/frames[n] are gated as the DOM call that may have added them returns (Node/Element/Document/DocumentFragment/ShadowRoot/CharacterData/DocumentType/Range/table/select insertion methods and markup setters, with a frame-count and argument check so ordinary DOM work stays cheap), every gated window settles after any such call (methods borrowed across windows), and a capture-phase load listener plus a MutationObserver catch other ways in; window.open/document.open results are gated as returned. A window made by script ignores the view script's own allow call and goes by its maker's decision. __ostMediaAllow(key, rules) opens the gate only when location.origin passes the rules (app_host.rs device_origin_allowed in JS: valid domains with Teams' regex; Microsoft's apps: token_hosts' service domains/hosts/.microsoft). Backend media_allow_script(appId) bakes the rules from the cached facts; app_facts_lookup factored out of app_permission_for; WebApp whenMediaReady waits for the facts before loading (host page and plain pages). Tests: media_gate.test.mjs (origins incl. wildcard/port/http/look-alikes/MS, frames by index, frames[n], open(""), foreign page), token_hosts lists == redirect_allowed, media_origin_rules.
- #2 OdspCopilotPane: sub-frames only https, blob:https, about:blank/srcdoc (refusals log the scheme only). Main-frame rule unchanged.
- #3 Print: onPrintRequested/ByFrame now gated: hosted app frames send their document to app_host.js's ostPrint gate (app frame/nested, valid domains, 3 s gap, 32 MiB cap) from an isolated world; the host page never prints; plain pages print themselves or a same-origin frame over https, 3 s apart.
- #4 Custom emoji: from_id validates shortcut ([A-Za-z0-9_-], 1-100) and document id ([A-Za-z0-9-], 1-200); list entries' documentId/shortcut kept only when valid; picture() uses the same check; message_html removed (no callers).
- #5 Loopback sockets: new loopback_ws.rs (path 404, Origin must be the page's own 403, one connection at a time 409, 5 s handshake); filter (origin set by VideoFilterHost via videoFilterSocket(appOrigin)), Avatars (https://teams.cloud.microsoft), Cameo (https://teams.microsoft.com). VideoFilterHost passes the address into the shim's closure (no window.ostSocket). Clients already reconnect on close. ws tests send Origin and check 403/409.
- #6 Task modules: Teams documents "The URL's domain must be in the app's validDomains array" (learn.microsoft.com invoking-task-modules). app_host.js: startTask URLs must be on valid domains (the tab's own origin no longer counts); a dialog's own frame (frameContext task: bot/ME fetchTask, tab dialogs) loads only from valid domains or a Microsoft-owned launch's domains. Share to Outlook passes its page's host as its launch domain (Teams' own launch). LEFT (not changed, too risky without a live check): a tab's or stage view's first address outside the app's valid domains is still treated as the app's origin for getContext, authentication.getUser and non-nested NAA (backend SSO/joinedTeams/chatMembers already check valid domains). Office file tabs (staticviewer apps) and Calendar stage views may depend on it; needs Teams desktop measured with a tab whose contentUrl is off its app's validDomains (e.g. one created through Graph).
- #9 Flatpak: pipewire-0 shared :ro (connect() on a socket under a read-only bind mount verified with unshare); login1/NM/BlueZ comments rewritten (Flatpak grants a whole bus name; what OST calls: lock_watch GetSession + LockedHint/Lock/Unlock/PrepareForSleep; work_location reads only; room_ble discovery filter/start/stop + room beacon advertisement); all three kept (no portal). Downloads kept. threat-model/PRIVACY updated.
- #10 fluid-loader: PROVENANCE.md (sha256, packages, esbuild 0.28.2, build command, reproductions) and desktop/tests/fluid_loader_provenance.test.mjs (CI JavaScript tests). Rebuilt on testpc2 (Windows, Node 26.13) from the lock: sha256 97fc266e...7478 = committed.

- #7 AUR (after #262): the release job attaches ost-<version>-source.tar.gz (git archive of HEAD with prefix ost-<v>/, gzip -n; in SHA256SUMS/SHA512SUMS and attested); PKGBUILD ost downloads it from the release; update-aur.sh check_release_sums now fails for any source not in SHA256SUMS; the aur job verifies SHA256SUMS with --source-ref refs/tags/$GITHUB_REF_NAME and --signer-workflow <repo>/.github/workflows/release.yml. Not run end to end (no release.yml dry run allowed); the next release exercises it.
- #8 Launchpad fallback replaced: Ubuntu .dsc files are signed by individual uploaders (not in ubuntu-keyring), so gpgv against Ubuntu's keyring isn't possible. A version apt no longer carries is now fetched through apt from snapshot.ubuntu.com at its Launchpad publication time +2/6/24/72 h (Launchpad gives only the time; apt checks the snapshot's InRelease against ubuntu-archive-keyring and each file against Sources). Tried on testpc2 WSL (Ubuntu 26.04, apt 3.2.1): superseded zlib 1:1.3.dfsg+really1.3.1-1ubuntu3.1 fetched from the 20260831T141327Z snapshot; a bogus version refused. Signer container: ubuntu:26.04@sha256:a8417def3fc37c2d8cf513fe69ef871d415a45a27847779fae461c5047710edd (Docker Hub index digest, 2026-12-05); the workflow's top comment says why it is the exception to tags.

- #11 (round 3) Release licence check: check-package-licenses.sh ran ./app.AppImage --appimage-extract in the release job (release key, attestation token). New desktop/packaging/appimage-extract.sh reads the SquashFS at e_shoff + e_shentsize*e_shnum (where the runtime itself looks) with unsquashfs -o; checks ELF64 LE and the hsqs magic first. On v0.4.2's AppImage (testpc2): 1492 files, same list and contents as --appimage-extract (two files differ only in group-write mode, which the check doesn't read). The release job installs squashfs-tools. Other jobs that run --appimage-extract (ubuntu, bundled-sources, sbom, backfill) hold no key; left as they are.
- #12 (round 3) prune-runs.yml ctx(): pull_request(_target) events first (their PR number, else head repo:branch); refs/pull/<n>/(head|merge) taken as PR n only for event "dynamic" (CodeQL default setup) with head_repository == this repo (checked live: every dynamic run has this repo and refs/pull/<n>/head). Sample rows checked on testpc2: fork pull_request branch refs/pull/5/head -> its own head key; push of such a branch -> push branch; dynamic from another repo -> not a PR.
- Socket fix found by the tests: a refused handshake built a Busy it never took (then_some evaluated eagerly) and dropping it freed the holder's slot; now only a claimed slot makes a Busy; the Cameo test checks refused connections leave the slot held.

- AC for preview #1 narrowed to the task-module part, which is done; the tab/stage-view first-origin remainder moved to TASK-0574 (Teams must be measured first).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Second batch of Q25 low findings, all fixed except one documented remainder in #6.

Web pages and QML:
- Camera gate: windows reached through window[n], frames[n] or window.open are gated (DOM insertion hooks with a cheap frame check, load listener and mutation observer as backstops); the Media permission opens the gate only in frames whose origin is one of the app's (valid domains; Microsoft's service hosts for Microsoft-owned apps, the permission handler's rule). WebApp waits for the app's definition before loading.
- OneDrive Copilot pane: sub-frames only https, blob:https, about:blank/srcdoc.
- Native print requests go through the same gate as the print hook (hosted apps) or a same-origin, rate-limited rule (plain pages).
- Custom emoji ids validated before reaching a URL; message_html removed (unused).
- Loopback sockets (filters, Avatars, Cameo): page Origin required, one connection at a time, handshake timeout; filter socket address kept out of the page's globals.
- Dialogs load only from the app's valid domains (or a Microsoft-owned launch's), as Microsoft documents. Left: a tab's or stage view's first address outside its app's valid domains is still answered as the app for getContext/getUser/app-frame NAA; needs Teams measured first (notes).

Packaging and CI:
- Release attaches ost-<version>-source.tar.gz (in SHA256SUMS, attested); AUR ost builds from it; update-aur.sh refuses sources outside SHA256SUMS; aur job's attestation check names the tag ref and release.yml.
- Bundled-library sources for replaced versions come through apt from snapshot.ubuntu.com (signed indexes) instead of Launchpad's files unchecked; the signing container is pinned by digest.
- Flatpak: PipeWire socket read-only; system-bus grants documented as whole-service grants with what OST uses; all kept.
- fluid-loader.js provenance record, checked in CI; rebuilt from the lock with the same SHA-256.
- Release licence check unpacks the AppImage with unsquashfs instead of running it; prune-runs matches PR runs by event and repository first.

Tests (testpc2): node --test media_gate/app_host/fluid_loader_provenance (37 pass), qmllint (0 above baseline), cargo test custom_emoji/token_hosts/loopback_ws/ws_tests/media_gate/media_origin, clippy -D warnings; appimage-extract.sh vs --appimage-extract on v0.4.2; snapshot fallback with a replaced zlib version; prune ctx sample rows.

Not verified live: no OST run (benchmark quiet window), no Flatpak build, release changes run first at the next release.
<!-- SECTION:FINAL_SUMMARY:END -->
