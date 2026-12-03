---
id: TASK-0477
title: >-
  Review fixes batch 10: desktop QML/JS bugs (cart func, profile-card race,
  stale view loads, file:// paths, drive ids, room BLE/single-instance, meeting
  preview, config-page tab domains)
status: Done
assignee:
  - '@claude'
created_date: '2026-12-03T08:17:00Z'
updated_date: '2026-12-03T11:08:00Z'
labels:
  - review
  - desktop
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Overall review batch 10 (overall-verified.md): H9, H7a-d, M2a, M2b, M3a, H17, M7a-e, plus meeting attachment Preview safe-open and validDomains check on tabs added from an app's configuration page.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 H9: cart actions use f, not undeclared func; JS test
- [x] #2 H7a: profile card replies carry a generation; QML ignores a card whose id is not the person asked for
- [x] #3 H7b-d: stale channel/view loads dropped; compose-app request ids per instance
- [x] #4 M2a/M2b: MessageHost emoji target fallback and readers null guard
- [x] #5 M3a: one file_url_to_path() using Url::to_file_path at every file:// site
- [x] #6 H17: drive ids . and .. rejected
- [x] #7 M7: BLE scan RAII guard, single-instance socket read timeout and cap (skip parts fixed by #164/#167)
- [x] #8 Meeting attachment Preview uses the chat file safe-open rules
- [x] #9 Configuration-page new tab contentUrl checked against validDomains
- [x] #10 Tests for every fix
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Re-check every item on main 38cf3d4d (PRs #164/#167/#172 merged)
2. app_host.js: cart f, config-page setSettings domain check; Rust add_app_tab domain check (shared ensure_app_content_url)
3. Profile card generation + `for` tag, QML gate (profile_card.mjs); pinned banner per chat; channel files generation + QML gate; per-instance compose app request ids
4. MessageHost emoji fallback and readers guard
5. link_gate::file_url_to_path at every file:// site, QML sites pass URLs or decode
6. drive check_id . and ..
7. room_ble ScanGuard, scan task restart, room_remote re-check, single-instance Qt options and socket read cap/timeout
8. Meeting attachment Preview: link_gate::previewable_locally
9. Tests (Rust, node), harness live checks on linuxlt
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Re-checked on main 38cf3d4d. All items still present except M7 presenting (stop_injector on take back / release, numbered injector slot): fixed by #167 (TASK-0460), skipped.

- H9: cart actions used undeclared `func`; now `f`. node test + red check (fails with `func`).
- Config page new tab (#172 follow-up): app_host.js refuses a foreign setSettings contentUrl in every frame context; Rust add_app_tab checks it via tab_add::ensure_app_content_url (shared with saveTab).
- H7a: load_profile_card has a generation; late answers dropped; every card JSON carries `for` (the who asked); ProfileCard/HoverCard use only a card for their who (profile_card.mjs).
- H7b: pinned banners kept per chat (bounded map) so a late load of the chat left can't blank the open chat's banner.
- H7c: channel_files_load generation; ChannelFiles shows only answers for its channel or open folder (channel_files.mjs).
- H7d: Conversation and ComposeAppPanel use per-instance, per-request ids (request_ids.mjs); answers for another chat dropped.
- M2a/M2b: MessageHost emoji fallback to defaultBox with null check; Read by guarded.
- M3a: link_gate::file_url_to_path (Url::to_file_path, raw fallback for hand-built addresses) at all 22 Rust sites + camera_feed; breakout CSV, team picture, events branding size pass the URL; NewChat decodes.
- H17: check_id refuses . and ..
- M7: room_ble ScanGuard (room remote + Better Together), scan task restarts if asked during stop, room_remote second proximity check really checks; single instance ignores Qt options (release builds) and reads the socket with a 2 s timeout and 16 KiB cap.
- Meeting attachment Preview: only Office (chat files' rule) and viewer kinds (pdf, images, txt, csv, rtf, od*) open locally; others refused with a message.

Live checks on linuxlt (OST Test 3, harness build):
- --profile-card-race (ost-test1 / OST Test 2, six rounds opening one card then at once the other): all 6 PROFILERACE OK, 8 late answers dropped in the log.
- Store checkout (--store-devices-test --store-checkout) then marketplace.getCart/addOrUpdateCartItems/updateCartStatus/removeCartItems posted from the Client Store frame via CDP: each answered [null, cart] with the change; the Client Store page's own cart calls (APPHOST cart events) went through too. Cart emptied again afterwards.

Codex on PR #181: Save As decoded twice (QML decodeURIComponent + Rust), fixed by passing the dialog URL as is (27d7d455); file_url_to_path existence-based fallback could change a Save As destination, removed: a well-formed URL is always decoded (3c1e3124).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Review batch 10 (overall-verified.md H9, H7a-d, M2a/b, M3a, H17, M7) plus meeting attachment Preview and config-page tab validDomains. PR #181.

- H9: the device store cart marketplace actions referenced undeclared `func` and never answered; now `f`.
- Config page new tab: setSettings contentUrl must be on the app domains in every frame; Rust add_app_tab checks it again (tab_add::ensure_app_content_url, shared with saveTab).
- H7a: profile card generation + `for` tag; ProfileCard/HoverCard use only their person card, so chat/call/quick message cannot go to the person opened before.
- H7b: pinned banners per chat. H7c: channel Files generation + channel/folder check. H7d: per-instance compose app request ids.
- M2a/M2b: MessageHost emoji fallback and Read by guard.
- M3a: link_gate::file_url_to_path (Url::to_file_path) at every Rust file:// site; QML dialogs pass URLs.
- H17: drive ids . and .. refused.
- M7: BLE ScanGuard (room remote, Better Together), scan restart race, real proximity re-check, single instance ignores Qt options (release), socket read timeout + 16 KiB cap. Remote-control take back was already fixed by #167.
- Meeting attachment Preview opens only Office files and viewer kinds; others are refused with a message.

Tests: Rust (link_gate, backend stale answers, room_ble, main, tab_add, drive) and node (cart with red check, config setSettings, profile_card/channel_files/request_ids). Live on linuxlt as OST Test 3: profile card race 6/6 OK, cart actions all answered via CDP from the Client Store frame.
<!-- SECTION:FINAL_SUMMARY:END -->
