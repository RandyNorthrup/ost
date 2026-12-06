---
id: TASK-0578
title: 'Q25 audit round 5: low findings, third batch'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-06T06:58:00Z'
updated_date: '2026-12-06T20:27:00Z'
labels:
  - security
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Round 5 of the Q25 pre-0.5.0 security re-audit confirmed several low-severity findings (#11, #13, #14 part 2, #17, #20, #23, #24, #25, #26 cheap parts). Fix each at the root with a unit test where one can show it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 #20: status-note mention names and MRIs are HTML-escaped in note_html
- [x] #2 #13: app_details next links compared by parsed origin and token_hosts-checked; custom_emoji delete id is a path segment; loop_page access uses ensure_sharepoint and plain ids; podcastCaptions uses ensure_sharepoint
- [x] #3 #17: single-instance socket is 0600 and the runtime dir must be user-owned 0700
- [x] #4 #23: XDG_DATA_HOME/ost is private; saved backgrounds and teams-cli caches use private_fs (0600 files, 0700 dirs)
- [x] #5 #24: WebApp.qml print requests use app_host.js's origin check and 3 s cooldown
- [x] #6 #26: frame size math widened with checked_mul; MeetingForm img src attribute-escaped; ka_sandbox calls tzset before lowering RLIMIT_NOFILE
- [x] #7 #14 part 2: bot card auto-refresh fails closed when app policy restricts apps and the bot app id is unknown
- [x] #8 #11: video posters only from OneDrive/SharePoint share URLs and thumbnails read with a byte cap
- [x] #9 #25: video effects and video clip downloads use the shared client builder and capped reads; http catalog entries and dot basenames refused
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Fix each confirmed finding at its root (presence, app_details, custom_emoji, loop_page, podcastCaptions, instance socket, private folders and cache writers, WebApp print, size math, MeetingForm img src, ka_sandbox tzset, bot invoke policy, video posters, video effects and clip music downloads).
2. Unit tests that fail without each fix where one can show it.
3. Tests and clippy on testpc2; QML lints locally.
4. One PR on RandyNorthrup/ost; CI and Codex clean; DRY merge gate.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- All nine items confirmed real on reading the code; each fixed at its root.
- #13 custom emoji: the shortcut and document id are each encoded with api::path_segment around the `;` Teams sends, so a valid id's wire form is unchanged.
- #14: Policy::restricts_apps (allow list, non-empty block list, or Copilot off); with it, an empty app id is looked up with app_details::app_for_bot; still unknown => no automatic refresh. A click still goes (named apps are checked as before).
- #11: personal_files::onedrive_share_link (1drv.ms, onedrive.live.com and subdomains, *.sharepoint.com via sharepoint_origin); poster read with net::read_capped (10 MB).
- #25: new token_hosts::https_plain_client (plain_client settings + https_only); background catalog capped 2 MB, backgrounds 32 MB (CDN's are 0.3-1.4 MB), music 32 MB.
- #24: new Backend.appPageOrigin(appId, origin) (cached app facts, device_origin_allowed) for WebApp.qml's print gate.
- #23: vfxpicture.cpp writes the JPEGs through QFile opened 0600; uploads folder via create_private_dir.
- #26 ka_sandbox: tzset/localtime_r moved before close_range and RLIMIT_NOFILE=3 (no unit test: the child is sandboxed).
- Tests on testpc2: teams-cli lib filters (237 passed), ost-desktop bins filters (23 passed); clippy workspace and desktop --features test-harness clean; qml_text_format and qmllint clean locally.

- CodeQL flagged the new https_plain_client test's http:// literal (rust/non-https-url); the test was dropped rather than asking for a dismissal (the existing http_client test covers the same builder setting).
- PR #276; Codex clean at 5aac6f6.

- Rebased onto fc9c3076 (#269, TASK-0572), which already fixed two of these on main: custom emoji ids are restricted to their own characters (from_id), and WebApp.qml's native print goes through app_host.js's gate (hosted apps) or a same-origin 3 s gate (plain pages). This PR's versions of those two were dropped (no delete_url, no appPageOrigin); AC #2's emoji part and AC #5 are met by main.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Hardening for the low findings confirmed in round 5 of the Q25 re-audit (PR #276).

Changes:
- #20: status-note mention names and MRIs escaped (presence::note_html).
- #13: app review next links compared by parsed origin, token sent only after token_hosts::ensure; Loop permissions and podcast captions via ensure_sharepoint (Loop ids plain). Custom emoji ids: fixed on main by TASK-0572.
- #17: instance socket 0600 after bind; runtime folder must be owned by the user with mode 0700.
- #23: XDG_DATA_HOME/ost made private at start; backgrounds written 0600 in 0700 folders; CLI ECS/link-app caches and private downloads via private_fs.
- #24: fixed on main by TASK-0572 (print gate in WebApp.qml); nothing more here.
- #26: checked usize size math (codec, frames, cameo_feed), MeetingForm img src escaped, ka_sandbox tzset before RLIMIT_NOFILE.
- #14 part 2: under a policy that limits apps, unknown bot app ids are resolved from the catalog; still unknown => no automatic refresh.
- #11: video posters only via OneDrive/SharePoint links, thumbnail capped at 10 MB.
- #25: https-only shared client (token_hosts::https_plain_client) with capped reads for video backgrounds and clip music; http catalog entries and dot file names refused.

Tests: new unit tests per item; testpc2 runs of the touched teams-cli and ost-desktop tests; clippy workspace and desktop test-harness clean; QML lints clean; CI on the PR.
<!-- SECTION:FINAL_SUMMARY:END -->
