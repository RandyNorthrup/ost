---
id: TASK-0575
title: >-
  Perf: opening OST group test holds ~250 MB more than other chats, and it
  varies by launch
status: Done
assignee:
  - '@claude-task0575'
created_date: '2026-12-06T04:50:00Z'
updated_date: '2026-12-06T22:44:00Z'
labels:
  - perf
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by the 0.5.0 scoreboard follow-up (TASK-0560, 2026-12-06). RAM after 20 chats went from 584 MB PSS (morning of 2026-12-05, #253's build) to about 820 MB; #253's own build now measures the same as main (807 vs 814 MB median, alternating launches), so it isn't a code regression. Nearly all of it comes from opening the chat "OST group test" alone (801-826 MB PSS against 566-576 MB for the 18 perf chats or the 1:1): six glibc arena blocks of 39-64 MB, live memory (malloc_stats: a worker thread's arena 152 of 176 MB in use, the main arena 306 of 340 MB), not mapped pictures. The chat's cached content is unchanged since 2026-11-20 (100 messages: 18 cards, 4 Giphy GIFs and a sticker, 3 pictures, 2 link previews, 5 file cards). The morning's 584 MB can't be reproduced, and with the QML loaded from a folder the same chat measured 733-1001 MB across launches.

Repro: a release + test-harness build, `--perf-test --perf-stay --perf-suite=chats20 --perf-chats20=19:ef213c7c46cf4036b11608300e96fee4@thread.v2` as ost-test1, then mem_breakdown.py and `sudo gdb -p <pid> -batch -ex 'call (void)malloc_stats()'` 6 s after chats20_incomplete. A heaptrack recording of exactly this (killed with SIGKILL 6 s after the open) is the next step; heaptrack_print on it ran over 50 minutes on linuxlt.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The allocation sites holding the extra ~250 MB after opening OST group test are identified (heaptrack or equivalent)
- [x] #2 The cause of the launch-to-launch variation is known
- [x] #3 The memory is reduced where it's waste, or the doc says why it's needed
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Reproduce on linuxlt (release + test-harness, spatest, OST group test alone).
2. Bisect content kinds (GIFs, cards) with QML-folder variants; heaptrack attached just before the open, SIGKILL after.
3. Fix the sites at the root; add a harness check for GIF memory.
4. Alternating before/after batch, n=5, bench.lock held only while timing; docs and TASK-0492 notes.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Repro (main c5d9b390, release + test-harness built on testpc2, linuxlt, spatest): OST group test alone 792-955 MB PSS 6 s after it shows.
- Bisect with QML from a folder (n=2 each, noisy +/-80 MB): no GIFs, GIF frame cache off, no cards each ~50 MB lower; none explained it. The GIFs weren't playing (old messages), so they held their files and first frames only.
- heaptrack attached just before the open (--perf-suite=idle,chats20, heaptrack -p after idle_sample; ptrace_scope set to 0 for the runs and back to 1), SIGKILL 6/20/40 s after: 105/151/128 MB live under teams_cli::api::app_details::catalog <- app_for_bot <- Backend::photo_for (BTreeMap clone_subtree of the pages' appDefinitions, serde_json page parsing, response bodies). Next site: 2 MB of Conversation.qml's compiled bindings. Files of 3.5 MB; heaptrack_print -F --flamegraph-cost-type leaked takes 0.3 s.
- Cause: each bot picture (2 bots in the chat; photo_for dedups by id+name only) downloaded the whole middle-tier catalog (definitionsv2, 4229 definitions, ~15 s) and kept it for the session as JSON values; requests at the same time each built their own copy.
- Variation: PSS every 2 s after the open rose 220-330 MB at 2-12 s depending on when the downloads ran; plateau 865-905 MB (copies on different arenas; one arena: 828-829); after the idle trim at ~30 s all launches 809-818 MB. A 6 s sample caught part or all of it.
- GIFs (PerfTest gifs, new): played through, the 5 kept 155 MB of 175 MB decoded frames (AnimatedImage cache=true over a sequential network reply); from the disk cache with cache off: 1.2 MB, all 5 still loop.
- Fix: bot_apps() reads pages straight into 4 fields and keeps a bot->app map (0.8 MB, 2127 bots); one download for all callers (tokio Mutex single-flight); catalog() single-flight and no page clone; link-app index built page by page; GIFs/stickers via backend.cardImage (disk cache) with cache: false. Tests: app_details net tests (shared download, first app wins, error not kept), mem_trim heap_in_use test; 104 teams-cli tests and 3 mem_trim tests pass on testpc2.
- Before/after (06:40-06:54 UTC 2026-12-06, bench.lock held only for the batch, linuxlt load 0.04-0.30, alternating launches, n=5; main c5d9b390 vs fix b75cd660, ec259c2b after rebase): OST group test alone 882 (829-900) -> 649 (647-655) MB PSS; chats20 878 (856-896) -> 647 (642-651) MB PSS, committed 907 -> 680, RSS 907 -> 676, private 863 -> 632. The 1:1 alone: 633-636 MB on both. heaptrack 20 s after the open: 168 -> 11 MB live.

- CI qmllint: PostBody.qml change added 2 unqualified backend reads; reverted it (a channel post shows its GIFs still, playing: false, so only one frame is ever decoded there).

- Codex (#275, P2): GIFs through cardImage inherited the card-picture limit (10 MiB, 30 s), so a bigger Giphy GIF would show blank. remote_image_file now takes its limits from picture_limits(url): Giphy media hosts and Teams' sticker CDN (https, no user info or port) get 100 MiB and 180 s (Giphy takes GIFs up to 100 MB), anything else the card limits. Unit test gifs_and_stickers_get_the_media_limit.

- Codex security review (#275, P2): picture_limits applied the 100 MiB limit inside remote_image_file, so any card image naming a Giphy host got it too. Now card pictures always keep 10 MiB / 30 s; a separate fun_media_file (Giphy media hosts and Teams' sticker CDN only, no credentials, its own cache file) has 100 MiB / 180 s, reached from QML through a new backend.funImage used only by the message GIF/sticker AnimatedImage. Tests: only_gif_and_sticker_hosts_are_fun_media, fun_media_files_come_only_from_their_hosts.

- Codex security review (#275, second P2): no aggregate limit on fun media. Now GIFs and stickers are kept in their own cache folder, fun-media (also swept), which stays within 200 MiB: the oldest files are deleted to make room before each download. At most 2 download at a time, each up to 40 MiB / 120 s (before this PR, QML loaded them straight from the network, held in memory, with no limit). Test the_fun_media_folder_drops_its_oldest_files_to_make_room.

- Final head 71df77f4 (release + test-harness, linuxlt, load 0.10-0.17): PerfTest gifs: the 5 GIFs and sticker load through funImage into fun-media (14 MB on disk), all loop, kept -0.1 MB; OST group test alone 645, 645 MB PSS 6 s after it shows (spot check, n=2).

- Codex (#275, P2): two downloads could both reserve the same free space. make_room now trims fun-media to FUN_MEDIA_ROOM_BUDGET = cap - 2 x 40 MiB (room for every download that may run at once), so the folder stays within 200 MiB; a compile-time assert keeps the budget valid.

- Codex (#275, P2): with more GIF data on screen than the budget, eviction could delete a shown GIF's file and every landed download would re-fetch it (a loop); QMovie also reopens the file by path each time a GIF starts over. Now each shown GIF pins its address (backend.pinFunImage from the delegate, released on destruction); make_room never deletes pinned files, and when the pinned files alone leave no room the download is refused (and backs off) instead. Tests: make_room keeps pinned files and reports no room; pins count places.

- Codex (#275, P2): the general cache sweeper could still delete a shown GIF's file after an hour. fun-media is out of disk_cache::SWEPT (it keeps to its own 200 MiB cap, which honours pins); the never-swept test lists it.

- Codex (#275, two P2s): (1) a GIF refused for lack of room never retried once pins were released: the refusal is now FunMediaNoRoom, which clears the fetch state (FetchMap::forget, no back-off) and flags a wait; releasing a pin then bumps emoticonsVersion so the pictures are asked for again. (2) Two account processes shared fun-media but knew only their own pins: each profile now has its own folder (fun-media, fun-media-<OST_PROFILE>). Tests: a_forgotten_fetch_starts_again_at_once, each_profile_has_its_own_gif_folder.

- Head with these fixes (release + test-harness, linuxlt, load 0.05, spatest): PerfTest gifs: 5 of 5 load from fun-media-spatest (14 MB), all loop, kept 0.4 MB.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Opening "OST group test" no longer holds ~250 MB extra, and the launch-to-launch spread is gone.

Cause (heaptrack attached just before the open, OST killed with SIGKILL after): 151 MB of the 168 MB still live 20 s after the open sat under app_details::catalog <- app_for_bot <- photo_for. Each bot's picture searched the middle tier's whole app catalog (4229 definitions), which was kept for the session as JSON values, and pictures asked at the same time each downloaded and built a copy of their own. The variation was when those downloads ran against when RAM was sampled, plus the freed copies left in several threads' arenas until the idle trim.

Changes:
- src/api/app_details.rs: bots' apps come from a bot-to-app map read straight from the catalog pages into the four fields it needs (0.8 MB), one download for all callers, kept for the session; catalog() shares one download between callers at once and no longer clones each page; catalog_pages() pages the catalog for both.
- src/api/link_unfurl.rs: the link-app index is built page by page (the full catalog isn't kept for it), one build for links unfurled at once.
- Conversation.qml: GIFs and stickers play from the disk cache (backend.funImage) with AnimatedImage's frame cache off; they still animate and loop (a channel post's GIFs, PostBody.qml, never play, so they were left as they were). Played through, the chat's 5 kept 155 MB of decoded frames before and 1 MB now.
- PerfTest.qml: a gifs step (gif_each, gif_kept_mb, looped); backend.heapInUseMb() (test-harness) and mem_trim::heap_in_use_mb().
- docs/perf/benchmarks.md (RAM rows and the TASK-0575 findings), tools/perf/README.md, raw runs in docs/perf/results/2026-12-06-task0575/.

Before/after, linuxlt, alternating launches, n=5, load 0.04-0.30, main c5d9b390 against the fix:
- OST group test alone, 6 s after it shows: 882 MB PSS (829-900) -> 649 MB (647-655); the 1:1 alone measures 633-636 MB.
- RAM after 20 chats: 878 MB PSS (856-896) -> 647 MB (642-651); committed 907 -> 680 MB.

Tests: new app_details net tests (one shared download, first app wins, an error isn't kept), a mem_trim test; app_details/link_unfurl/compose_apps/store_content tests and mem_trim tests pass.

Not changed: the full catalog is still kept for the session once the store's More like this, App permissions or the compose bar's apps ask for it.

- src/api/emoticons.rs, backend.funImage (Codex on #275): a message's GIF or sticker is fetched only from Giphy or Teams' sticker CDN through its own entry point, up to 40 MiB, 2 at a time, into a fun-media folder kept within 200 MiB (oldest first); card pictures keep 10 MiB.
<!-- SECTION:FINAL_SUMMARY:END -->
