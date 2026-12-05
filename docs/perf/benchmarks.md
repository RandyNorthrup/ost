# OST against Teams: benchmarks

OST should be faster than Microsoft's Teams client wherever it can be. This page is the measuring stick. It defines each metric and how to rerun it (`tools/perf/`). It also holds the latest scoreboard and an analysis of where OST loses. TASK-0476 built it.

## Method

### Clients and machines

| Client | Machine | How it's measured |
|---|---|---|
| **OST** (linuxlt) | linuxlt: Ubuntu 26.04, 8 threads, 31 GB, KDE Plasma Wayland 1920x1080 | `ost-desktop --perf-test --perf-suite=…` (test-harness build). It writes `PERF` lines to stderr. `/proc` samples give RAM and CPU. |
| **OST** (testpc1 WSL) | testpc1: Windows 11 Pro 26200, 12 threads, 16 GB, 1024x768. OST runs in WSL Ubuntu 26.04 under WSLg. | Same as on linuxlt. WSLg adds a Wayland-over-RDP hop and software rendering, so these numbers favour Teams. Use them only for same-hardware sanity checks. |
| **Teams desktop** | testpc1, signed in as ost-test1 (new Teams `MSTeams_8wekyb3d8bbwe`, WebView2) | `tools/perf/teams_cdp.mjs` attaches to the WebView2 DevTools port (`WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=…`, set only while measuring). It drives the page and times it with in-page `Date.now()`, on the same clock as the launcher. Windows process counters cover `ms-teams` plus every `msedgewebview2` child it owns. |
| **Teams web** | linuxlt (the same hardware as OST), Chrome stable with its own `--user-data-dir`, signed in as ost-test1 at https://teams.cloud.microsoft | Same `teams_cdp.mjs`. RAM and CPU cover that Chrome instance's whole process tree. |

All three use ost-test1 and the same chats, channel, meeting and OneDrive data (`tools/perf/targets.json`).

### Rules

- **Runs:** at least 5 runs per metric and client. Report the median and p90 (nearest-rank). With 5 runs, p90 is the slowest run.
- **Load:** before every run, record the 1-minute load average on Linux, or the CPU % and free RAM on Windows. Don't run while a build or another agent's heavy job loads the machine: on Linux, the load must be under 1.5 (8 threads); on Windows, CPU must be under 15% over 10 s. The runners refuse otherwise (`--force` overrides it, and the result is marked).
- **Cold start:** the app isn't running.
  - On Linux, the page cache is dropped first (`sync; echo 3 > /proc/sys/vm/drop_caches`).
  - On Windows, the file cache can't be dropped without a reboot, and we may not reboot the test PCs. There, "cold" means every `ms-teams` and `msedgewebview2` process was stopped at least 60 s before.
  - For Teams web, cold means a new Chrome process with the profile already signed in. The HTTP cache is kept, as a returning user has it.
  - App data (tokens, local caches) is kept in all cases: this is a returning user's start, not a first sign-in.
- **Warm start:** the app is relaunched within 10 s of quitting, so the OS caches are hot. It isn't a restore from the tray.
- **Network:** all clients share the same LAN and internet link. Each run says when it was taken; Microsoft's service latency varies over the day, so compare rows taken in the same session.
- **Clock:** each metric is timed on one machine's clock. Cross-machine metrics (receive latency) correct for the measured clock offset.

### Metrics

Each metric starts at a **start** event and ends at a **stop** event. "Shown" means the content is in the UI model or DOM, and one frame has been presented after it: the QML `frameSwapped`, or the browser's `requestAnimationFrame` plus a `setTimeout(0)`.

| Id | Metric | Start | Stop | Notes |
|---|---|---|---|---|
| `startup_cold_chatlist` | Cold start to chat list | process launch (wall clock before exec) | the first chat-list row shown | |
| `startup_cold_interactive` | Cold start to interactive | process launch | the chat list is shown, and the chat open at start shows its messages | |
| `startup_warm_chatlist`, `startup_warm_interactive` | Warm start | relaunch | as above | |
| `chatlist_scroll_p50`, `chatlist_scroll_p90`, `chatlist_scroll_jank` | Chat-list scroll smoothness | a scripted scroll of the chat list, top to bottom, 4000 px/s | frame intervals during the scroll | `jank` is the % of frames slower than 25 ms. Lower is better. |
| `open_chat_1to1` | Open a 1:1 chat with long history | selecting the chat (click) | its newest messages shown | the 1:1 chat with OST Test 2; the chat is not open before |
| `open_chat_group` | Open a busy group chat | click | messages shown | `targets.json` `group_chat` |
| `scrollback_200` (`scrollback_all`) | Scroll back 200 messages | the first scroll to the top of the open 1:1 chat | the 200th message behind the newest is loaded and shown | repeated scroll-to-top, as a user would. No ost-test1 chat has 200 messages any more (the 1:1 with OST Test 2 has 55), so `scrollback_all` times scrolling to the oldest message instead |
| `send_delivered` | Send to delivered | Enter pressed in the compose box | the message shows as sent (Teams' "Sent" tick; OST's message has its server id) | text `OST perf <nonce>`, in the 1:1 chat; deleted afterwards |
| `receive_latency` | Another account's message appears | just before OST Test 2's send call (`tools/perf/ping.sh` on linuxlt, `teams-cli send`; the time is in the message) | the message shown in the open chat: the first frame after it's in the timeline (OST), or after its message node appears (Teams) | `OST group test` chat. One sender serves both clients at once. OST runs on the sender's machine, so it has no clock offset. Teams' page clock and the sender's are put on one clock by measured offsets (round trips, shortest sample; ±half its round trip) |
| `switch_teams` | Choose another team | click on a team in "Teams and channels" (collapsed) | its channel rows shown | the unified Chat and Teams view, which both clients show in this tenant; `targets.json` `switch_team` (OST Test Team, 5 channels). Both keep the channel list locally, so this times the UI, not the network. Before 2026-12-05: Calendar → Chat until the team rows were shown (Teams only) |
| `open_channel` | Open a channel | click on the channel | its posts shown | `targets.json` `channel` |
| `open_thread` | Open a post's thread | click on a post's replies | the replies shown | |
| `search_people` | People search | the last key of the query typed in the top search box | people suggestions shown | the query is `ost te`, so debounce counts in both clients |
| `search_messages` | Message search | Enter in the search box | the Messages results shown | query `perf` |
| `calendar_week` | Calendar week view | click on Calendar | this work week's events shown | |
| `join_meeting` | Join a test meeting | Join now (pre-join screen already open) | connected (in the meeting, call controls live) | `targets.json` `meeting`, organized by ost-test1, nobody else joins |
| `call_connect` | Start a 1:1 call | the call button | connected | the Teams echo bot ("Test call"), so nobody has to answer |
| `onedrive_root` | OneDrive root | click on OneDrive (then My files) | the root items shown | |
| `onedrive_folder300` | 300-item folder | click on the `OST perf 300` folder | its first page of items shown | made with `--suite seed300`, removed with `--suite unseed300` |
| `idle_ram_mb`, `idle_cpu_pct` | Idle resources | signed in, chat list shown, 10 min idle, window visible | PSS (Linux) or private working set (Windows) summed over the process tree, and average CPU over the next 60 s | |
| `ram_20chats_mb` | RAM after 20 chats | after opening 20 different chats, 1.5 s apart | as above | the same 20 chats on both clients, by id (`targets.json` `chats20`): each has messages and only test accounts. Before 2026-12-05 each client opened the first 20 chats in its own list |
| `call_cpu_pct` | CPU in a call | 30 s into the echo-bot call, camera off | average CPU over 30 s, summed over the tree (100% = one core) | |
| `install_mb`, `download_mb` | Install and download size | | the installed size on disk, and the installer download | |

Lower is better for every metric.

## Scoreboard

**Baseline of 2026-12-03:**
- OST release harness build of main `ccfd737f`, before #171 and #182. The `idle`, `send` and `chats20` rows used the same main plus this branch's harness changes, so the same app code.
- Teams desktop 26334.1702.5446.5646 on testpc1.
- Teams web in Chrome 156 on linuxlt.
- Raw runs: `docs/perf/results/2026-12-03/` (one JSON line per run, each with its load).
- Table: `tools/perf/summarize.py docs/perf/results/2026-12-03/*.jsonl`.

| Metric | OST median (p90) | Teams desktop median (p90) | Teams web median (p90) | Winner | OST gap |
|---|---|---|---|---|---|
| `startup_cold_chatlist` | 30.48 s (30.48 s) n=1 | 9.57 s (12.35 s) n=8 † | 18.01 s (22.05 s) n=5 † | Teams desktop | +20.91 s (+219%) |
| `startup_cold_interactive` | 33.78 s (33.78 s) n=1 | 11.13 s (14.04 s) n=8 † | 20.29 s (25.50 s) n=5 † | Teams desktop | +22.65 s (+203%) |
| `startup_warm_chatlist` | 29.45 s (30.53 s) n=4 | 9.64 s (11.18 s) n=10 † | 5.26 s (5.61 s) n=5 † | Teams web | +24.18 s (+459%) |
| `startup_warm_interactive` | 32.46 s (33.25 s) n=4 | 11.18 s (12.71 s) n=10 † | 6.25 s (6.52 s) n=5 † | Teams web | +26.21 s (+419%) |
| `chatlist_scroll_p50` | 17 ms (17 ms) n=5 † | 26 ms (31 ms) n=5 † | 33 ms (50 ms) n=5 | OST | −9 ms (−35%) |
| `chatlist_scroll_p90` | 19 ms (20 ms) n=5 † | 31 ms (32 ms) n=5 † | 50 ms (67 ms) n=5 | OST | −12 ms (−39%) |
| `chatlist_scroll_jank` | 1.7% (2.5%) n=5 † | 55.6% (87.5%) n=5 † | 80.0% (83.3%) n=5 | OST | −53.9% (−97%) |
| `open_chat_1to1` | 1.39 s (2.32 s) n=5 † | 626 ms (10.01 s) n=5 † | 532 ms (972 ms) n=5 | Teams web | +857 ms (+161%) |
| `open_chat_group` | 1.79 s (2.39 s) n=5 † | 1.02 s (1.79 s) n=5 † | 636 ms (715 ms) n=5 | Teams web | +1.15 s (+181%) |
| `send_delivered` | 623 ms (690 ms) n=5 | 1.07 s (1.31 s) n=5 † | 2.66 s (3.32 s) n=5 | OST | −446 ms (−42%) |
| `receive_latency` | 4.48 s (5.05 s) n=6 † | – | – | – | – |
| `switch_teams` | – | 638 ms (723 ms) n=5 † | 2.10 s (2.60 s) n=5 | Teams desktop | – |
| `open_channel` | 3.00 s (3.94 s) n=5 † | 409 ms (850 ms) n=5 † | 342 ms (784 ms) n=5 | Teams web | +2.66 s (+777%) |
| `open_thread` | 2.46 s (3.13 s) n=5 † | 758 ms (1.09 s) n=5 † | 390 ms (483 ms) n=5 | Teams web | +2.08 s (+532%) |
| `search_people` | 847 ms (2.19 s) n=5 † | 517 ms (648 ms) n=5 † | 460 ms (550 ms) n=5 | Teams web | +387 ms (+84%) |
| `search_messages` | 765 ms (798 ms) n=5 † | 868 ms (971 ms) n=5 † | 661 ms (773 ms) n=5 | Teams web | +104 ms (+16%) |
| `calendar_week` | 171 ms (251 ms) n=5 † | 370 ms (1.33 s) n=5 † | 258 ms (297 ms) n=5 | OST | −87 ms (−34%) |
| `join_meeting` | 4.07 s (8.82 s) n=5 † | 1.56 s (12.11 s) n=5 † | 3.22 s (4.08 s) n=5 | Teams desktop | +2.52 s (+162%) |
| `call_connect` | 15.01 s (17.26 s) n=6 † | 6.07 s (6.47 s) n=5 † | 9.27 s (10.26 s) n=5 | Teams desktop | +8.95 s (+147%) |
| `onedrive_root` | 1.72 s (1.90 s) n=4 | 516 ms (546 ms) n=5 † | 591 ms (1.36 s) n=5 | Teams desktop | +1.20 s (+233%) |
| `onedrive_folder300` | 2.57 s (3.50 s) n=4 | 631 ms (753 ms) n=5 † | 1.08 s (1.16 s) n=5 | Teams desktop | +1.94 s (+307%) |
| `idle_ram_mb` | 2542 MB (2542 MB) n=1 † | 734 MB (740 MB) n=5 † | 1590 MB (1596 MB) n=4 † | Teams desktop | +1808 MB (+246%) |
| `idle_cpu_pct` | 2.3% (2.3%) n=1 † | 1.4% (5.4%) n=5 † | 2.8% (3.9%) n=4 † | Teams desktop | +0.9% (+62%) |
| `ram_20chats_mb` | 2558 MB (2558 MB) n=1 | 1139 MB (1243 MB) n=5 † | 2131 MB (2163 MB) n=5 † | Teams desktop | +1418 MB (+124%) |
| `call_cpu_pct` | 31.5% (42.4%) n=6 † | 26.4% (31.2%) n=5 † | 50.5% (64.5%) n=5 † | Teams desktop | +5.1% (+19%) |
| `install_mb` (.deb) | 179 MB (179 MB) n=1 | 372 MB (372 MB) n=1 | – | OST | −193 MB (−52%) |
| `install_mb` (AppImage) | 245 MB (245 MB) n=1 | 372 MB (372 MB) n=1 | – | OST | −127 MB (−34%) |
| `download_mb` (.deb) | 45 MB (45 MB) n=1 | 274 MB (274 MB) n=1 | – | OST | −229 MB (−83%) |
| `download_mb` (AppImage) | 245 MB (245 MB) n=1 | 274 MB (274 MB) n=1 | – | OST | −29 MB (−11%) |
| `first_frame` | 20.61 s (22.50 s) n=5 | – | – | – | – |
| `qml_ready` | 19.67 s (21.42 s) n=5 | – | – | – | – |
| `scrollback_all` | 696 ms (696 ms) n=1 † | 2.33 s (2.35 s) n=5 † | 2.28 s (2.78 s) n=5 † | OST | −1.58 s (−69%) |

How to read it:
- Each cell is the median, then the p90 in brackets, then the number of runs. Lower is better.
- "Gap" is OST minus the faster Teams client.
- **† means every run in the cell was taken on a loaded machine.** Neither machine was quiet enough to meet the load rule all day: linuxlt's load was 4–19 (other agents' builds and OST runs), and testpc1's CPU was 23–100% (WSL builds). A cell uses clean runs wherever a client has any, and loaded runs only where it has none.
- **OST's loaded runs:** the cold batch ran at load 6–8, and the receive and call run at 13.9.
- **Teams' loaded runs:** Teams web's first pass ran at load 7–9. Every Teams desktop batch was loaded; its startup ran during a WSL build at 85–97% CPU. Two cold starts taken at 30–48% CPU came out at 5.3 s and 6.2 s to the chat list.
- **Use the gaps as orders of magnitude, not as exact numbers.** Both sides lose about the same to load: Teams web's interaction metrics were 1.5–3x slower in its loaded pass than in its clean one.

Environment:

| | OST | Teams desktop | Teams web |
|---|---|---|---|
| Machine | linuxlt: Core i7-10510U (4 cores, 8 threads), 31 GB, Ubuntu 26.04, kernel 7.0, KDE Plasma Wayland, 1920x1080 | testpc1: Core i5-10500T (6 cores, 12 threads), 16 GB, Windows 11 Pro 26200, 1024x768 (window 1024x720). WSL holds 12 GB, so free RAM was often under 1.5 GB. | linuxlt, as OST |
| Client | `ost-desktop` 0.4.2 release + `test-harness`, Qt 6.10.2, profile `spatest` (ost-test1) | new Teams 26334.1702.5446.5646, WebView2 158 | Chrome 156.0.8078.79, its own profile, window 1600x1000, https://teams.cloud.microsoft |
| Driven by | `tools/perf/ost_bench.py` (PerfTest.qml) | `tools/perf/teams_desktop.sh` + `teams_cdp.mjs` (WebView2 DevTools) | `tools/perf/teams_web.sh` + `teams_cdp.mjs` |

Not measured, or measured differently:
- **`scrollback_200`:** no ost-test1 chat has 200 messages. The 1:1 with OST Test 2 had its history removed in November and holds 55. Teams' `scrollback_all` times scrolling back to that chat's first message. OST loads all 55 with the chat (its first page is 200 messages), so its scroll back costs no request: one run took 0.70 s, at load 18.
- **`switch_teams`:** both clients show channels inside Chat in this tenant (the unified view). Teams' number here times Calendar → Chat until the "Teams and channels" section is laid out. OST's harness measured the Teams app only in the separate-view layout, so it logged "n/a unified". Since 2026-12-05 the metric is choosing a team until its channels are shown, on both clients: see "Rerun: receive latency, switching teams and RAM after 20 chats".
- **`receive_latency`:** OST only, and loaded (load 13.9). Teams' side wasn't measured. Both are measured since 2026-12-05 (same rerun).
- **`ram_20chats_mb`:** each client opened the first 20 chats in its own list, and Teams desktop found only 18 chats with messages. Since 2026-12-05 both open the same 20 chats (same rerun).
- **`call_cpu_pct`:**
  - The echo bot hangs up after about 25 s, so CPU is averaged over 15 s (OST) or 20 s (Teams), starting 2–3 s after connect.
  - Neither PC uses a real camera: Teams desktop has none on testpc1, Teams web used Chrome's fake devices, and OST's camera stays off.
  - OST on linuxlt used the real microphone, which linuxlt allows.
- **`install_mb`, `download_mb`** (remeasured 2026-12-05 after TASK-0550, from the main build in PR #249's reproducible-build run; MB here are 2^20 bytes, as on Teams' side; raw lines in `docs/perf/results/2026-12-05/sizes.jsonl`):
  - **.deb** (Ubuntu 26.04): 45 MB to download, 179 MB installed (dpkg's Installed-Size). Both leave out the distribution's Qt 6, QtWebEngine and FFmpeg packages it depends on. On a bare `ubuntu:26.04` container, installing it with its dependencies downloads 312 MB and uses 1069 MB of disk, more than Teams. On a desktop that already has Qt 6 (KDE Plasma) most of that is already installed.
  - **AppImage** (self-contained, any distribution): 245 MB to download. It runs in place from that one file, so it also takes 245 MB on disk. Unpacked (the tarball's install script, or `--appimage-extract`), it takes 753 MB.
  - Before TASK-0550 the AppImage was 277 MB (0.4.2), bigger than Teams' 274 MB. It now leaves out Qt parts OST never loads (QtTest, three unused Controls styles, five unused QML modules, the NMEA position plugin and Chromium's DevTools front end: 21 MB unpacked, while main's own binary grew by about 5 MB since 0.4.2). It also uses zstd level 22 with 1 MiB blocks instead of level 15 with 128 KiB, which saves most of the 32 MB. The AppImage runtime reads only zlib and zstd. Reading the five largest files through the mounted image took the same time as before (about 1.0 s for both, linuxlt at load 2–3).
  - Teams' installed size leaves out the shared WebView2 runtime.
- **`chatlist_scroll_*`:** the chat lists are only about 830–920 px taller than their viewports, so each run covers few frames. OST scrolled 5 times, Teams once.
- **OST under WSL on testpc1:** not run. testpc1 was building all day, and WSLg's software rendering would only add a handicap. The linuxlt rows are the OST numbers.

### Rows that need a rerun after in-flight work

| PR / task | Changes | Rows |
|---|---|---|
| #171 TASK-0455 chat list speed (merged after this baseline) | names and presence batching, one chat-list parse, no wait on the sign-in renewal | `startup_*`, `chatlist_scroll_*`, `ram_*` |
| #182 TASK-0457 conversation open speed (merged) | one request round per open | `open_chat_*`, `open_channel`, `open_thread` and the searches: rerun below. `scrollback_*`, `send_delivered`: not yet |
| TASK-0470 OneDrive speed (in progress) | OneDrive loading | `onedrive_root`, `onedrive_folder300` |
| #173 TASK-0468 caching and downloads (open) | follows Graph's nextLink | `onedrive_folder300`: OST lists only the first 200 of the 300 items today |
| #176 TASK-0467 Trouter lifecycle (open) | the push channel | `receive_latency` |
| #178 TASK-0473 call lifecycle (open) | call setup | `call_connect`, `join_meeting` |

Rerun with `tools/perf/README.md`'s commands once they merge.

### Rerun: opening conversations and search (2026-12-03 afternoon, TASK-0493 to TASK-0496)

The six interaction rows OST lost, measured again on main after #171, #182, #187 and #189, then with the fixes of TASK-0493 to TASK-0496.

| Metric | OST before | OST after | Teams desktop | Teams web | Winner |
|---|---|---|---|---|---|
| `open_chat_1to1` | 531 ms (2.02 s) | **272 ms** (304 ms) | 626 ms (704 ms) | 462 ms (581 ms) | OST, −190 ms (−41%) |
| `open_chat_group` | 609 ms (1.00 s) | **119 ms** (126 ms) | 551 ms (822 ms) | 444 ms (558 ms) | OST, −325 ms (−73%) |
| `open_channel` | 962 ms (1.24 s) | **206 ms** (238 ms) | 368 ms (668 ms) | 395 ms (478 ms) | OST, −162 ms (−44%) |
| `open_thread` | 1.25 s (1.37 s) | **333 ms** (423 ms) | 394 ms (416 ms) | 449 ms (667 ms) | OST, −61 ms (−15%) |
| `search_people` | 463 ms (640 ms) | **50 ms** (52 ms) | 529 ms (717 ms) | 472 ms (713 ms) | OST, −422 ms (−89%) |
| `search_messages` | 707 ms (7.46 s) | **499 ms** (635 ms) | 583 ms (731 ms) | 740 ms (1.21 s) | OST, −84 ms (−14%) |

How it was measured:
- Each cell is the median of 5 runs, then the p90 (the slowest run).
- **OST before** is main `1beddc40` (release + `test-harness`). **OST after** is this branch.
- Each OST run is a cold launch (page cache dropped) on linuxlt as ost-test1 (`spatest`), with `--perf-suite=chats,channel,thread,search`.
- Before and after ran in alternation, one launch each, so both saw the same load. linuxlt's 1-minute load was 0.45–0.99 (batch `ab3`, 12:25 UTC), under the 1.5 limit.
- The after build had one unmeasured launch first. It filled the new timeline cache, as any earlier session of a returning user does. Teams' own caches were warm too.
- **Teams desktop:** testpc1, Windows 11, 5 runs per metric at 18–24% CPU, 09:57–10:07 UTC.
- **Teams web:** Chrome on linuxlt, 5 runs per metric at load 1.0–2.3, 11:05 UTC. The same day it was 0.44–1.2 s at load 2–8, and 0.8–2.3 s at load 11–17.
- **`search_messages`:** the search itself is one Substrate query (`searchservice/api/v2/query`, 470–670 ms), the same one Teams sends.
- **Two more A/B batches agree** (same before and after builds, except where noted):

  | Metric | `ab1`, load 1.1–2.6: main → branch | `ab2`, load 2.3–8.6: main → branch |
  |---|---|---|
  | `open_chat_1to1` | 690 → 203 ms | 811 → 266 ms |
  | `open_chat_group` | 757 → 165 ms | 825 → 318 ms |
  | `open_channel` | 1.07 s → 234 ms | 1.05 s → 510 ms |
  | `open_thread` | 1.44 s → 339 ms | 1.28 s → 732 ms |
  | `search_people` | 511 → 51 ms | 576 → 122 ms |
  | `search_messages` | 753 → 688 ms (built before the search request moved ahead of the view switch) | 651 → 567 ms |
- Raw runs, each with its load: `docs/perf/results/2026-12-03-opens/`.

The behaviour harnesses gave the same results before and after:
- `--open-perf` with `--open-perf-keyed --open-perf-own`: delegates kept, the reaction shown and the scrolled view kept, your message sent, edited and deleted, and the "Last read" line in view.
- `--post-view-test`: the post view and its pop-out.
- `--search-test=ost te`: the same suggestions. Only the service's order of two files differed.
- `--search-steps=focus|type:perf|enter|esc`: the same states.

### Rerun after TASK-0491, TASK-0492 and TASK-0505: start-up, memory and idle CPU (2026-12-03, evening)

**Builds and runs:**
- **Before** is main `294dd1b9`, which already has #171, #185, #189 and #190.
- **After** is #203.
- Both are release + `test-harness` builds.
- They ran on linuxlt, profile `spatest` (ost-test1), with linuxlt's build lock held for the start-up and RAM batches.
- **Start-up:** the two builds alternated run by run, 5 runs each.
- **RAM after 20 chats:** 5 runs each.
- **Idle:** 5 runs each, from the first pass (below). The two builds idled side by side; an idle app's own CPU and RAM aren't changed by another idle app.
- **The first pass** used an earlier build of #203 that still made the sign-in view (with its web view) at start, alternating with the same main. Its idle rows are in the table; the final build only makes less at start. The rest of that pass agrees with the table: cold 8.05 s → 2.18 s, warm 15.4 s → 1.70 s, 20 chats 1206 → 1040 MB.
- **The final build's own idle runs were dropped:** they ran during its start-up batch, and the batch's other ost-test1 instances sent it pushes.

**Teams desktop:** 26334 on testpc1, the same day.
- Startup ran at 19–75% CPU, because WSL builds were running.
- Idle was measured in two passes.
- Every Teams cell is loaded (†).

**Raw runs:** `docs/perf/results/2026-12-03-evening/`.

| Metric | OST before | OST after | Teams desktop | Winner |
|---|---|---|---|---|
| `startup_cold_chatlist` | 8.24 s (11.52 s) n=5 | 1.99 s (2.04 s) n=5 | 6.11 s (8.67 s) n=5 † | OST |
| `startup_cold_interactive` | 8.27 s (11.59 s) n=5 | 2.06 s (2.11 s) n=5 | 7.06 s (9.84 s) n=5 † | OST |
| `startup_warm_chatlist` | 12.88 s (18.09 s) n=5 | 1.56 s (1.60 s) n=5 | 8.19 s (14.58 s) n=5 † | OST |
| `startup_warm_interactive` | 12.93 s (18.16 s) n=5 | 1.62 s (1.66 s) n=5 | 9.21 s (15.49 s) n=5 † | OST |
| `qml_ready (cold)` | 4.21 s (4.24 s) n=5 | 1.57 s (1.64 s) n=5 | – | – |
| `first_frame (cold)` | 4.55 s (4.58 s) n=5 | 1.86 s (1.92 s) n=5 | – | – |
| `qml_ready (warm)` | 3.62 s (3.69 s) n=5 | 1.23 s (1.25 s) n=5 | – | – |
| `first_frame (warm)` | 3.88 s (3.96 s) n=5 | 1.45 s (1.47 s) n=5 | – | – |
| `idle_ram_mb` | 889 MB (1140 MB) n=5 | 667 MB (683 MB) n=5 | 232 MB (759 MB) n=10 † | Teams desktop |
| `ram_20chats_mb` | 1206 MB (1269 MB) n=5 | 1081 MB (1096 MB) n=5 | 1139 MB (1243 MB) n=5 † (baseline) | OST |
| `idle_cpu_pct` | 1.24% (2.06%) n=5 | 0.13% (0.42%) n=5 | 2.20% (10.93%) n=10 † | OST |

Loads (linuxlt 1-minute load average): before cold 0.2–0.3, warm 0.2–0.6, 20 chats 0.3–0.9, idle 0.1–7.1; after cold 0.2–0.4, warm 0.1–0.4, 20 chats 0.1–0.5, idle 0.2–6.2.

How the numbers moved, and why:
- **Start-up: from 8.2 s (cold) and 12.9 s (warm) to the chat list, down to 2.0 s and 1.6 s.** Teams desktop takes 6.1 s and 8.2 s.
  - **Main.qml is made in 1.6 s instead of 4.2 s** (`qml_ready`, cold), which meets TASK-0491's 3 s goal. The qmlprofiler of main showed creation of views nobody sees at start: SettingsView (236 ms), CalendarView and its MeetingForm (209 ms), the two PostThreads (184 ms), the call window (112 ms), the sign-in web view (90 ms), NewChat, ManageTeam, ManageChannel and the Store; and in every conversation view, 14 message popups and 4 attach pickers. They are now made on first use (`LazyView` in Main.qml, `<name>Now()` in MessageHost and CloudAttach). The call and pre-join windows and Calendar are made in the background 3 s after the chat list is in, so a call, a join and Calendar still open at once.
  - **The chat list shows right after the first frame** (0.1 s later). The list kept from the last run (`chat-list.json`, the same account only) shows until the service's list replaces it, as Teams shows its cached list. Before, the list came 3–14 s after the first frame: 13 conversation pages, then about 30 group-chat member reads, 4 at a time (60 `threads/…` requests in a warm run, about 5 s; the after build made none). Those members and their names are now kept by roster version (`chat-names.json`), so a start whose rosters haven't changed makes none of those reads.
  - **"Interactive" equals "chat list" for OST** because no chat is open at start in these runs (`open_at_start 0`). For Teams, it includes the chat it reopens.
- **Idle CPU:**
  - **Most of OST's old idle number was the benchmark itself.** PerfTest's 10 ms wait poll ran for the whole 10-minute idle measurement, 100 wake-ups a second plus the JS garbage collection they caused. Its pauses are now one-shot timers.
  - **The app's own idle cost was the account hub,** which re-read and re-parsed every account's files every 5 s (about 40 ms of GUI thread each time, with other accounts on the device). The account list did the same every 10 s. Both now read only when those files change.
  - **What's left at idle:** Calendar's 30 s clock, presence and chat pushes, and QtWebEngine's helpers.
- **Idle RAM and RAM after 20 chats:**
  - The baseline's 2.5 GB was gone before this work: #189 and #190 had made menus, pickers and secondary conversations lazy and closed leaks.
  - The views and popups made on first use, and the media players now made on their first sound (a media player opens the media backend and its file when it's made), take the rest off the start.
  - On linuxlt, ost-desktop's heap at idle is mostly QML objects and decoded pictures (heaptrack: 278 MB and 114 MB at 150 s, before).
- **Idle RAM: still a loss on this metric, and why.** Teams desktop's idle number is its private working set, and Windows trims that. Over the two idle passes it swung between 130 and 760 MB (median 232 MB) while its private bytes, the memory it holds, stayed at 1.2–1.3 GB. Windows and Teams trim an idle app's working set (testpc1's WSL held 12 GB). OST's number is PSS (resident memory). Linux doesn't trim a running app's resident set, so the two aren't the same kind of number:
  - Against Teams' untrimmed working set (630–760 MB in pass 2) and the baseline's 734 MB, OST's 667 MB is about level.
  - Against what Teams holds (private bytes, 1.2–1.3 GB), OST's anonymous memory (about 430 MB in ost-desktop, plus about 60 MB in its QtWebEngine helpers) is under half.
  - Getting under a trimmed 230 MB would take OST paging its own heap out. That isn't a saving, so it isn't done. TASK-0492's first criterion stays open until the metric compares like with like (private memory on both sides).
  - The sample now logs Teams' private bytes too.
- **Teams' RAM after 20 chats wasn't re-measured.** `teams_cdp.mjs open20` opened only 18 of ost-test1's chats with messages: most rows in the list now show no message nodes in Teams. The cell uses the baseline's 1139 MB (the same Teams version).

What the harness does differently now (see `tools/perf/README.md`):
- A benchmark run (only `--perf-*` flags) doesn't make the harness's ~400 timers. A release build has none of them.
- PERF `chatlist` counts the kept list's rows once they're drawn.
- PERF `lazy_made` lists the views made on first use that exist at that moment: `[]` in every run after the change.

### Rerun after TASK-0515 and TASK-0492 (part 2): message rows and idle memory (2026-12-03, night)

**Builds and runs:**
- **Before** is main `672581a6` (#203 merged) plus the new PerfTest steps; **after** is the TASK-0515/0492 branch. Both are release + `test-harness` builds.
- linuxlt, ost-test1 (`spatest` and the default profile). Loads are given with each batch.
- **Rows and scrolling:** the two builds alternated, 3 launches each, `--perf-suite=switches,convscroll` (PerfTest's new steps; `tools/perf/rows_report.py` reads their logs). Load 0.2–0.6.
- **Idle memory:** the two builds idled side by side for 10 minutes, 3 times (900x900 windows, visible; the two profiles swapped each time), then `tools/perf/mem_breakdown.py`. Load 0.0–0.3. Single runs at 1400x1000 agree: 752 MB PSS before, 631 MB after.
- **Teams desktop:** 26334 on testpc1, signed in since 12:40 that day, sampled at 00:24 and 02:31 UTC (`teams_desktop.ps1 -Action sample`, which now logs the whole working set too). testpc1's CPU was at 18% from builds.
- **Raw runs:** on linuxlt in `~/ost-build-rowmem/runs` (not kept in git; the numbers below are all of them).

**Message rows (TASK-0515):**

| Metric | Before | After |
|---|---|---|
| One message row (delegate) made, ms (ost_perf, 3 x 51 switches, 1617 rows) | 5.77 overall; median switch 6.83, p90 7.36 | 2.13 overall; median switch 1.93, p90 3.50 |
| A switch's rows made (14 rows, median) | 70 ms | 22 ms |
| From the rows to their first frame (median) | 19 ms | 11 ms |
| Chat switch to its messages shown (`switch_p50` / p90, 50 a launch) | 124 / 159–163 ms | 81 / 101–105 ms |
| Scrolling the 1:1 with OST Test 2 (55 messages, 10 passes at 4 px/ms): p50 / p90 / p99 frame | 17 / 20 / 26–27 ms | 17 / 20 / 23 ms |
| Frames over 25 ms while scrolling | 1.0–1.8% | 0.3–0.4% |

Why a row cost 6 ms, and what changed:
- **A row made every part a message can have, then hid most of them.** qmlprofiler of 20 switches (`OST_QML_DEBUG=1`, `tools/perf/qtd_summary.py`) showed per row: MessageStatusIcons twice, each with two ToolTips (popups) on shadowed FluentSurfaces; a QuoteCard with two RectangularShadow effects; the suggested-actions row, the agent statements and command cards (each read ECS settings; OdslCards parsed the people-names JSON once a row); two avatars (the sender's and the thread line's); the selection layer, the see-more box and about 15 FluentIcons that each rendered their SVG.
- **Now a row makes what it shows.** Each of those parts is made by a Loader only for rows that show it, the tooltips on hover. The delegate's own QML time over the 20 switches fell from 575 to 270 ms. Most of what is left is the message text itself: its TextEdit and rich-text binding, about 0.35 ms a row.
- **Behaviour is the same.** Captures of the 1:1 and group chats, light and dark, two launches of each build: every before/after pair matches within the noise between two launches of the same build (presence badges, the pointer's hover bar). The conversation harnesses (`--open-perf` with `--open-perf-keyed --open-perf-own`, `--find-test`, `--kb-dialog-test`, `--menu-keys-test`, `--calendar-test`) print the same lines with both builds.

**Idle memory (TASK-0492), medians of the 3 side-by-side runs, MB:**

| | OST before | OST after | Teams desktop |
|---|---|---|---|
| Processes | ost-desktop, 2 zygotes, 2 renderers | ost-desktop, 2 zygotes | ms-teams x2, WebView2 x8 |
| Resident, shared pages included (RSS; Teams: working set) | 1069 | 892 | 210–304 |
| PSS (Teams: n/a) | 704 | 628 | – |
| Private resident (USS; Teams: private working set) | 583 | 553 | 110–162 |
| Private, committed (anonymous + swap; Teams: private bytes) | 495 | 446 | 988–999 |

Where OST's idle memory goes (after, ost-desktop at 10 min, one run): the malloc heap 255 MB (`[heap]`) and other anonymous mappings 107 MB; the binary's pages 108 MB and Qt WebEngine's library 32 MB (file-backed, clean); the QML JS heap 33 MB; the two WebEngine zygotes 29 MB PSS together. heaptrack (an idle run killed at 6 min) counts 161 MB of live heap allocations: mostly QML objects and bindings, compiled QML units, and 23 MB of decoded pictures. The rest of the heap is free space glibc can't return, because live blocks sit in the same pages: `malloc_trim` at 10 minutes returns only 10–20 MB.

What was freed:
- **The web pages nobody sees (their two renderers held 68 MB PSS, 160 MB RSS).** Every start made the sign-in view, web page included, before the backend had read the stored credentials (its LazyView saw "not signed in" for a moment); it now waits for the start. The silent renewal's web view was kept after each renewal; it now closes 5 s after the renewal ends. With neither, no renderer process runs at idle. The shared web profile is made when the first view takes it.
- **glibc's free pages and arenas (about 30 MB).** Large blocks (256 KB and up: decoded pictures, network buffers, message pages) are always mapped on their own, so freeing one returns it; at most 4 arenas instead of 8 a core. 30 s after the start or the last switch, and when the window is hidden or minimized, the JS heap is collected and the free pages are returned (`malloc_trim`, off the GUI thread; `OST_MALLOC_DEFAULTS=1` turns the limits off for comparison).
- **Smaller rows:** fewer objects alive for the open conversation (above).

How it compares with Teams:
- **Teams' working set is trimmed; its committed memory isn't.** After hours idle, Windows has trimmed Teams to 110–160 MB of private working set while it holds 990 MB of private bytes. Linux doesn't trim a running app's resident set, so OST's resident numbers stay at what it uses.
- **Like with like, committed private memory:** OST holds 446 MB, under half of Teams' 990 MB. OST's whole resident set (892 MB, its shared libraries included) is also below what Teams holds privately.
- **On the scoreboard's metric (PSS against Teams' private working set) OST still loses:** 628 MB against 110–160 MB here, 232 MB in the evening rerun. The remaining resident memory is the QML objects and heap OST uses, its binary and libraries' code, and Qt WebEngine's zygotes (started by the silent renewal at every start). Matching a trimmed working set would take paging OST's own memory out, which saves nothing. TASK-0492's first criterion stays open until the metric compares committed private memory.

### Rerun after TASK-0492 (part 3) and TASK-0518: no web engine at idle, pictures, the heap (2026-12-04, night)

**Builds and runs:**
- **Before** is main `cb9a3db5` (#213 merged); **after** is the TASK-0492/0518 branch. Both are release + `test-harness` builds.
- **Idle memory, measured as #213 did:** the two builds idled side by side for 10 minutes, 3 times (900x900 windows, visible; ost-test1 in the default profile and `spatest`, swapped each round), then `tools/perf/mem_breakdown.py`. Before each round the branch ran once on its profile if that profile's config lacked the refresh token's end (main's saves drop the new field), as any start after a sign-in records it. linuxlt, load 3.8–7.7 (1-minute averages at the rounds' starts and ends: other agents' builds).
- **Teams desktop:** testpc1, ost-test1, signed in since 12:40 the day before, sampled 6 times between 05:02 and 06:40 UTC with `teams_desktop.ps1 -Action sample`. Two samples saw 31–32% CPU in Teams (another session was using it).

**Idle memory, medians of the 3 rounds (MB; the process tree):**

| | OST before | OST after | Teams desktop |
|---|---|---|---|
| Processes | ost-desktop, 2 zygotes | ost-desktop | ms-teams x2, WebView2 x8 |
| Resident, shared pages included (RSS; Teams: working set) | 909 | 677 | 153–568 (median 273) |
| PSS (Teams: n/a) | 613 | 522 | – |
| Private resident (USS; Teams: private working set) | 559 | 494 | 62–359 (median 136) |
| Private, committed (anonymous + swap; Teams: private bytes) | 454 | 396 | 1132–1154 (median 1143) |

Each round on its own (before → after, RSS / PSS / private / committed): 900 / 602 / 548 / 445 → 677 / 522 / 494 / 388; 1082 / 786 / 733 / 630 → 668 / 514 / 486 / 396 (main's `spatest` round, a larger heap); 909 / 613 / 559 / 454 → 683 / 529 / 502 / 396.

Where it went (ost-desktop's mappings, before → after): `[heap]` 221–227 → 217–221 MB, other anonymous mappings 131–137 → 101–106 MB (pictures and the web engine), libQt6WebEngineCore 24 → 6.5 MB; the binary (108–111 MB) and the QML JS heap (33–43 MB) as before.

What changed:
- **No Qt WebEngine at idle (its two zygotes: 26 MB PSS, 125 MB RSS, 20 MB committed; and 18 MB of libQt6WebEngineCore's pages in ost-desktop).** Every start ran the silent renewal of the browser sign-in in a web view, which started Qt WebEngine and its zygote processes for the session. A single-page app's refresh token lasts 24 hours and redeeming it doesn't extend it, so Teams on the web renews over HTTPS with it and only falls back to its hidden frame when it has ended or Azure AD wants an interaction. OST does the same now: it keeps when the token ends (Azure AD's `refresh_token_expires_in`), renews over HTTPS until an hour before then, and only then, or when a refresh is refused, signs in again silently in the web view; the sign-in page shows only when that needs the user. Making the shared web profile's `WebEngineProfilePrototype` alone started the zygotes too, so it's made by the first view that takes it. Chromium's zygotes stay for the rest of the session once a web page has been opened (they can't be stopped while the web engine may make another page).
- **Pictures nobody sees (20 MB decoded).** A run with every Image logging its decodes found 47 pictures of 200x200 px or more, all in hidden items: empty-state illustrations of views made at start or by the preload, dialogs' artwork, and the share tray's 13 background thumbnails, of which it shows one. Those Images now load their source only while shown.
- **The heap isn't fragmented.** glibc's own counters (`malloc_stats` through gdb) after the 10 minutes: the main arena holds 229–239 MB with 0.1–3 MB free in both builds; all arenas 13–15 MB free of 340–380 MB (4%). #213's "half the heap is free space" came from heaptrack's count of a run stopped with SIGTERM: OST closes its window and frees its QML first, so "leaked" was what survived that teardown. A run killed with SIGKILL counts 319 MB live at 60 s (peak 322 MB). What the heap holds is QML objects, bindings and their captures, the compiled QML type data, and decoded pictures. `ost_mem` debug lines now log the heap in use, its free space and the mapped blocks at each trim.

How it compares with Teams:
- **Committed private memory:** OST 396 MB against Teams' 1143 MB, about a third.
- **OST's whole resident set (677 MB) is below Teams' private bytes alone.**
- **On the scoreboard's metric (PSS against Teams' private working set) OST still loses:** 522 MB against a working set Windows trims to 62–359 MB. TASK-0492's first criterion stays open until the metric compares committed private memory.

### Rerun after TASK-0497 and TASK-0498: starting a call, joining a meeting, call CPU (2026-12-04)

| Metric | OST before | OST after | Teams desktop | Winner |
|---|---|---|---|---|
| `call_connect` | 11.98 s (12.94 s) n=5 | **2.22 s** (2.89 s) n=5 | 3.20 s (4.86 s) n=6 | OST, −0.98 s (−31%) |
| `call_cpu_pct` | 8.4% (9.3%) n=5 | **6.5%** (10.0%) n=5 | 13.5% (18.0%) n=5 | OST, −7.1 points (−52%) |
| `join_meeting` | 835 ms (1.16 s) n=5 | **608 ms** (1.04 s) n=5 | 1.80 s (4.63 s) n=5 | OST, −1.19 s (−66%) |

Each cell is the median, then the p90 (nearest rank), then the number of runs. Every cell is loaded (†): neither machine met the load rule.

**Builds and runs:**
- **Before** is main `333457b6`; **after** is the TASK-0497 branch on the same code plus main's test-only fix `708b890c`. Both are release + `test-harness` builds.
- **OST:** linuxlt, profile `spatest` (ost-test1), cold launches. Before and after alternated launch by launch.
  - Call rows: 23:16–23:41 UTC, suite `chats,channel,calendar,onedrive,call`, so the push channel is up when the call starts, as for a user. Load 4.6–7.5 (before) and 3.0–8.1 (after), from other agents' builds and OST runs.
  - Join row: 23:43–23:55 UTC, suite `chats,channel,calendar,onedrive,join`, with no test call before it (see the harness fix below). The pre-join screen is open 8 s before Join now, so the preheat is up. Load 2.3–6.4 and 1.6–6.3.
- **Teams desktop:** 26334.1702.5446.5646 on testpc1, ost-test1, the same evening. Calls 22:20–22:44 UTC, join 23:56–00:00 UTC. Windows CPU was 17.6–28.3% before each run, with no WSL build running (Teams itself and the Windows desktop). One call run never connected and isn't counted. The CDP driver found Teams' call UI already connected when it first looked, so its call times are upper bounds by up to one poll.
- **No camera on either side.** Teams' test call and OST's both start with the camera on when there is one. testpc1 has no camera, and linuxlt has one, so OST ran with `OST_CAMERA_DEVICE=/dev/video99` (a camera that isn't there). With linuxlt's camera on, OST's call CPU was 20.3% in one run: the camera's capture, colour conversion, denoising and H.264 encoding. That can't be compared with Teams on this PC.
- Raw runs: `docs/perf/results/2026-12-04-calls/`.

**Where the 12 s went, and the fixes (TASK-0497).** The calling log of a before run (times from the call button):

| Step | Before | After |
|---|---|---|
| Echo chat looked up (`GET threads/…`) | 0.17 s, before anything else | alongside the call's media preparation |
| `POST …/epconv` sent | 0.41 s | 0.22 s |
| 201 Created; the bot invited | 1.22 s | 1.29 s (the service's own 1.07 s) |
| `callAcceptance` through the push channel | 1.78 s | 1.69 s |
| Invite's HTTP answer (202) | **10.04 s; the call waited for it** | 2.48 s, logged only |
| Acceptance acknowledged (`POST …/acknowledgement`, 0.35 s) | before the media | alongside the media |
| Microphone, then speaker opened (0.1 s each) | one after the other | together |
| ICE: the first path answered → "connected" | **+0.60 s, a fixed wait for a better path** | at once when the best-ranked path answered |
| DTLS-SRTP | 0.29 s | 0.23 s |
| Participants (`getAllParticipants`) | waited for, under the call lock | after the call shows connected |
| Connected | 11.76 s | 2.08 s |

- **The invite's answer:** the echo bot's acceptance comes through the push channel about 0.4 s after the invite, but the invite's own `202 Accepted` takes up to 8.8 s. The invite is now sent as its own task. The call goes on when the acceptance comes. If the invite fails before an answer, the call fails with its error and leaves the conversation. If it fails after the bot answered, that is logged: the acceptance is the service's word, and the call's own events end it if the service ends it.
- **ICE:** when the processor offers relay candidates, OST waited 600 ms after the first answer in case a better-ranked path answered. It now stops as soon as the path that answered is the best-ranked one.

**Joining a meeting (TASK-0498).** From Join now, OST sends the preheated call's endpoint state (0.22 s) and shows the meeting. It used to wait for two more requests first: the endpoint metadata `PUT` (now sent without waiting for it, still after the join) and `getAllParticipants` (now asked for once the call is shown, and applied if it's still the same call). The baseline's 4.07 s was taken at load 7–19, when the preheat often wasn't up by Join now. Today's main took 835 ms.

**Call CPU (TASK-0497).** Camera-less, OST's call is the microphone's audio processing (WebRTC AEC3, noise suppression) and Opus encoding (`perf record`: `celt_encode_with_ec`, `silk_*`, `MatchedFilter`), about 6% of one core. The baseline's 31.5% included the camera.

**The harness:**
- A new `meeting` step schedules "OST perf meeting" (no invitees, starting in 5 minutes) unless this week has one, and logs its join link (`PERF meeting_url`) for `--perf-meeting` and the Teams runs. `unmeeting` deletes it.
- After the test call, the call isn't over until its device-check report is closed, so a `join` after a `call` in the same launch was refused (`join_meeting timeout state ended`, on main too). The harness now closes the report as its Close button does.

### Rerun: receive latency, switching teams and RAM after 20 chats (2026-12-05, TASK-0546 to TASK-0549)

These three rows had holes:
- `receive_latency` had one loaded OST sample and no Teams number.
- `switch_teams` was "n/a unified" for OST.
- Teams' `ram_20chats_mb` couldn't open 20 chats.

The harness now measures all three on both clients (`tools/perf/README.md`), and the metric table above has the new definitions.

**Builds:**
- **OST before** is main `1d69fc30` plus this harness (PerfTest.qml only), a release + `test-harness` build.
- **OST after** adds #252 (TASK-0546: a pushed message is shown from the push), built the same way:
  - two sessions at `e99fb63a`, after its first review fixes;
  - one session at `16a8007d`, after its second review round. The fixes after it (`5e55fe90`) only recount the "Last read" line and keep the Seen marks when a pushed message is drawn, a pass over the timeline in memory.

  The receive path is the same in both.
- The `switch_teams` and `ram_20chats_mb` rows ran on the after build only: #252 doesn't change either.
- Both ran on linuxlt as ost-test1 (profile `spatest`), with linuxlt's build lock held.
- **Teams desktop** is 26334.1702.5446.5646 (WebView2 158) on testpc1, as ost-test1.

**Load:**
- linuxlt's 1-minute load was 0.00–0.45 for every OST run, and 1.44 for the final session (rule: under 1.5).
- testpc1 never got under the 15% CPU rule. Two `sshd` processes there each used a whole thread all day (12 threads: 17%). They had run for days and weren't ours to stop.
- So every Teams run was forced at 17.5–22% CPU, with no WSL build running (vmmemWSL used 0.0 s of CPU in each 10 s check). Its cells are marked †.

**Raw runs:** `docs/perf/results/2026-12-05/`, one file per build. Each line says its session.
- `ost-after.jsonl` and `teams.jsonl`: the after column and Teams' column. `tools/perf/summarize.py ost-after.jsonl teams.jsonl` gives them; Teams' receive pings there are the same 18 OST timed.
- `ost-before.jsonl` and `teams-receive-with-before.jsonl`: the before column, and Teams' 6 pings from the before session it shared.
- `ost-after-first.jsonl` and `teams-ram20-same-session.jsonl`: runs left out (see below).

| Metric | OST before | OST after | Teams desktop | Winner |
|---|---|---|---|---|
| `receive_latency` | 1.96 s (3.12 s) n=18 | **1.25 s** (1.94 s) n=18 | 1.44 s (1.98 s) n=18 †, the same pings as OST after | OST: faster on 15 of the 18 pings, by a median 268 ms (−13% on the medians) |
| `switch_teams` (unified: a team chosen to its channels shown) | – | **17 ms** (19 ms) n=25 | 89 ms (262 ms) n=5 † | OST, −72 ms (−81%) |
| `ram_20chats_mb` (the same 20 chats) | – | **584 MB** (587 MB) n=5 | 1579 MB (1716 MB) n=5 † | OST, −995 MB (−63%) |

**`receive_latency`:**
- **Method:** one sender, OST Test 2 on linuxlt (`ping.sh`, 6 pings 15 s apart a session), so OST and Teams desktop timed the same messages at the same time.
  - Before: 3 sessions with the before build, Teams in the third.
  - After: 3 sessions with the after build, Teams in all three.
  - Teams' clocks were put on the laptop's with round trips of 2–3 ms (error at most ±3 ms). Over a session the offsets drifted by at most 2 ms; testpc1's clock was 1.16 s behind.
- **Compare the same pings, not medians across sessions.** The service's speed changes from session to session by more than the gap between the clients.
- **Where the time goes:** a message's id is the time the service stored it, on the service's own clock, so these splits are good to a few tens of ms.
  - From the sender's start to the service storing the message took 0.2–2.9 s (median 0.9–1.0 s). Most of that is `teams-cli` starting up and getting its tokens. Both clients pay it alike, and it is why the totals vary so much from ping to ping.
  - After the service stored the message:
    - OST before (the push, then a fetch of the chat's page): median 1.17 s.
    - Teams desktop: median 0.41 s in the after sessions (n=18) and 0.66 s in the before session (n=6).
    - OST after: median 0.15 s. The push reaches OST about 0.1–0.4 s after the store; showing it takes about 25 ms (`shown from the push` in the log).
- **Same pings, before:** OST was slower on all 6 pings Teams also timed, by a median 0.52 s. On those 6: OST 1.96 s, Teams 1.68 s.
- **Same pings, after:** OST was faster on 15 of 18, by a median 268 ms. The three it lost were by 16–85 ms.
- **A first build of #252,** before its review fixes, timed 6 pings alone at a median 0.89 s. The service was quicker in that session. Those runs are left out of the table.

**`switch_teams`:**
- Both clients show channels inside Chat in this tenant. So the honest equivalent of "switch to a team" is choosing a team in "Teams and channels": its header row, collapsed first, until its channel rows are shown. The team is OST Test Team, with 5 channels.
- Neither client fetches anything for this: both keep the channel list. So it times the UI.
- Teams' click is a real input event, timed from the `pointerdown` the page saw. OST's harness sets the team's open state directly, as its other steps call the backend directly (`selectChat`), timed to the next presented frame.
- **The old Teams number isn't comparable:** 638 ms, timed from Calendar → Chat until the section was laid out.

**`ram_20chats_mb`:**
- **The same 20 chats:** both clients now open the 20 chats in `targets.json` `chats20`, by id. They are:
  - the 1:1 with OST Test 2;
  - `OST group test`;
  - `OST perf chat 1` to `18`: group chats with OST Test 2 and OST Test 3, one message each, made with `--suite seedchats`.

  Before this, Teams desktop found only 18 chats with messages in ost-test1's list, and OST opened the first 20 in its own list.
- **One run is one fresh launch.** OST ran 5 cold launches. Teams was restarted before each of its 5 passes (`FRESH=1`) and given 90 s to settle.
- **The same Teams session gives more.** Opening the 20 chats 5 times over in one long-running Teams session gave 1423–1707 MB, growing with each pass (private bytes 1.9–2.2 GB).
- **The units aren't the same:** OST's number is PSS over its process tree. Teams' is the private working set over `ms-teams` and its WebView2 tree. See TASK-0492 for how they compare. Teams' private bytes after a fresh pass were 1767–1942 MB (median 1805 MB).

## Where OST wins

- **Chat-list scrolling.** OST presents a frame every 17 ms (p90 19 ms), with 1.7% of frames over 25 ms. Teams desktop takes 26 ms (p90 31 ms) with 56% over 25 ms; Teams web takes 33 ms (p90 50 ms) with 80% over. Qt Quick's scene graph has no layout or style pass on scroll.
- **Send to delivered.** OST takes 623 ms, against Teams desktop's 1.07 s and Teams web's 2.66 s. OST shows the message as delivered once the POST returns its server id. Teams waits for its own pipeline to confirm.
- **Calendar week.** OST takes 171 ms, against Teams web's 258 ms and Teams desktop's 370 ms. OST preloads the week at sign-in, so switching to Calendar only draws it. Teams' Calendar is outlook.office.com in an iframe.
- **Scrolling back to a chat's first message.** OST took 0.70 s, against about 2.3 s for both Teams clients. OST had one run, taken at load 18. OST's first page already holds the chat's 55 messages; Teams pages them in as you scroll.
- **Opening a conversation and searching (since TASK-0493 to TASK-0496).** A chat opens in 0.12–0.27 s, against 0.44–0.63 s for Teams. A channel opens in 0.21 s, against 0.37–0.40 s. A post's thread opens in 0.33 s, against 0.39–0.45 s. People suggestions show in 50 ms, against 0.47–0.53 s. Message results show in 0.50 s, against 0.58–0.74 s. See the rerun above.
- **Starting a call and joining a meeting (since TASK-0497 and TASK-0498).** The echo-bot test call connects in 2.22 s, against Teams desktop's 3.20 s, using 6.5% of a core against 13.5%. Join now on a meeting connects in 0.61 s, against 1.80 s. See the rerun above.
- **Receive latency (since TASK-0546).** On the same 18 messages, OST showed each a median 268 ms sooner than Teams desktop. That is 1.25 s against 1.44 s from the sender's start, and 0.15 s against 0.41 s from when the service stored it. OST shows the pushed message itself; it used to fetch the chat again. See the rerun above.
- **Choosing a team (unified view).** OST shows a team's channels in 17 ms, against Teams desktop's 89 ms. Both keep the channel list locally.
- **RAM after the same 20 chats.** OST holds 584 MB (PSS), against Teams desktop's 1579 MB (private working set), each measured after a fresh start.
- **Download and install size.** OST's Ubuntu `.deb` is 45 MB to download and 179 MB installed, without the distribution's Qt (with all of it on a bare Ubuntu 26.04: 312 MB and 1069 MB). Teams' MSIX is 274 MB to download and 372 MB installed, without WebView2. OST's self-contained AppImage is 245 MB to download and runs in place (277 MB before TASK-0550).

## Where OST loses and why

Each loss has the evidence behind it and a backlog task ("Perf: beat Teams on …", TASK-0491 to TASK-0499). Request timings come from `RUST_LOG=…,ost_net=debug`. `tools/perf/explain.py <run log>` lists each measurement's requests, slowest first.

### 1. Startup: 30 s to the chat list, against Teams' 5–10 s (cold and warm) (TASK-0491): now won

**Now 2.0 s cold and 1.6 s warm, against Teams desktop's 6.1 s and 8.2 s.** See the rerun above for the before and after. The baseline's analysis follows.

- **Most of the start is creating Main.qml.** It takes 19.7 s on a quiet machine (`qml_ready`, median of 5) and 30–60 s on a loaded one.
- **The profile is all QML object creation.** `perf record` of a start (2026-12-03, release build) puts 53% of CPU in `libQt6Qml` (`QQmlObjectCreator::createInstance`, `setupBindings`, `setPropertyBinding`, and the V4 interpreter), 10% in QtCore and 6% in QtQuick. OST's own Rust code takes 0.6%.
- **Main.qml builds the whole app up front.** It is 24,361 lines with 712 top-level objects, 438 of them Timers, mostly the harness's. Every dialog, view and test timer is created at start, not when first used. During start, FunPicker already fetches a remote GIF (`perfect.gif` errors in the log), and about 19 QtWebEngine renderer processes are running before the chat list shows.
- **The baseline then needed about 10 more seconds for the chat list,** with 156 requests logged before it showed. #171 (TASK-0455, merged after this baseline) targets that part, and these rows need a rerun.
- **Cold and warm starts take the same time.** OST's start is CPU-bound in QML, not bound by disk or network.
- **The QML is compiled ahead of time.** qt-build-utils runs qmlcachegen on every .qml file (bytecode, plus C++ for the functions it can type), and the app loads Main.qml from the module's resource path, where those compiled units are found. Only the `.mjs` modules are compiled at run time, and they're cached on disk after the first start.

### 2. Memory: 2.5 GB at idle, against 0.73 GB (Teams desktop) and 1.6 GB (Teams web) (TASK-0492)

**Now 522 MB PSS at idle (396 MB committed private memory, against Teams desktop's 1143 MB of private bytes) and 1081 MB after 20 chats.** See the reruns above, including how Teams desktop's own number moves with Windows' working-set trimming. The baseline's analysis follows.

- Ten minutes idle, the ost-desktop process alone holds 2.41 GB PSS, 2.22 GB of it anonymous memory (`/proc/<pid>/smaps_rollup`).
- The 19 QtWebEngine children add 9–14 MB each.
- This is the same cause as the startup: the whole QML tree and its JS heap are alive whether used or not.
- After 20 chats OST is at 2.56 GB, against Teams desktop's 1.14 GB.
- Idle CPU is a small loss: 2.3% against 1.4%.

### 3–6. Opening a chat, a channel and a post's thread; people and message search (TASK-0493 to TASK-0496): now won

The baseline lost these rows by 0.4–2.7 s. #182, #187 and #189 brought them to 0.48–1.4 s. TASK-0493 to TASK-0496 then won them all; the rerun above has the numbers. What was still slow on main, from `RUST_LOG=ost_net=debug,ost_perf=debug` and `qmlprofiler` (`OST_QML_DEBUG=1`):

- **Every first open of a session waited for the service.** The benchmark opens each conversation once per launch. #182 shows a conversation's messages from its last visit at once, but only within one session. So each open still waited for the newest page (`…/messages`, 380–780 ms, sometimes behind 429s on `threads/…`), and for its event names (about 100 ms in the group chat).
  - **Fix:** each conversation's newest 100 messages are kept on disk (`timeline_cache.rs`), and a first open shows them at once while the page loads again, as Teams shows what it keeps in IndexedDB.
  - The files are per account and profile, owner-only and atomic. They hold at most 64 conversations and are deleted on every sign-out path. A file is only read by the account and the exact build that wrote it.
- **A posts channel built the chat layout's rows too.** Conversation's hidden `ListView` ran `annotate()` and made 18 message delegates for every posts channel, about 180 ms. The Threads pane worked out thread starters for every chat and channel (about 50 ms). Neither is made now outside its own layout.
- **A post's thread fetched its replies again before showing them.** It made the request rounds one after another: replies, then saved marks and pins, then pictures one at a time.
  - **Fix:** the post and its replies that came with the channel's page (or the thread kept on disk) show at once.
  - The thread loads in one round, with pictures 8 at a time.
- **Drafts on the critical path.** The open chat's scheduled messages (`users/ME/drafts`, 330–390 ms) are now asked for once its messages are in.
- **People search waited for the service.** It needed the 150 ms debounce plus the suggestions request.
  - **Fix:** your top people whose name or address starts with the typed words show at once, as Teams' local people store answers first. The service's groups replace them.
- **Message search had a second request round.** After the Substrate query, every result's whole message was read from its conversation (6 at a time) before anything showed.
  - **Fix:** the service's rows show at once, then again with whole messages.
  - The query also starts before the view switches to the results page.
- **What was already fine:**
  - The connection and the Substrate token were warm before Enter: the focused box's zero-query suggestions use the same host and token.
  - The first page size made no difference once the kept messages show first, so `PAGE_SIZE` stays 200 (scroll-back needs no request for most chats).

### 7. Starting a 1:1 call (echo bot): 15 s, against Teams desktop's 6 s (TASK-0497): now won

**Now 2.22 s, against Teams desktop's 3.20 s the same day; call CPU 6.5% against 13.5%, both without a camera.** See the rerun above. The baseline's analysis follows.

The calling log of the run with `teams_cli::calling=info` (12:03 UTC):
- **12:03:31.79:** `POST …/epconv`.
- **12:03:32.52:** 201 Created. OST invites the echo bot (`POST …/conv/…`).
- **12:03:32.92:** the `callAcceptance` event arrives through the push channel.
- **12:03:41.06:** OST receives the invite POST's `202 Accepted`. Only then does it log "call placed; waiting for the answer" and, 5 ms later, "callee answered".

**OST waits 8.1 s for the invite's HTTP response, although the call was accepted 0.4 s after the invite.**

Call CPU is a small loss too: 31% against 26% (one core = 100%).

### 8. Joining a meeting: 4.1 s, against Teams desktop's 1.6 s and Teams web's 3.2 s (TASK-0498): now won

**Now 608 ms, against Teams desktop's 1.80 s the same day.** See the rerun above. The baseline's analysis follows.

From Join now to connected, OST makes 27 requests. Among them are several `flightproxy … userstore` lookups (about 220 ms each) and an Outlook token mint (211 ms), on top of the media setup.

This hasn't been profiled beyond the request log. #178 (TASK-0473, call lifecycle) touches this path.

### 9. OneDrive: My files 1.7 s, against 0.52 s; the 300-item folder 2.6 s, against 0.63 s (TASK-0499)

- My files is a chain of sequential Graph requests: `/me/drive`, then `/me/drive/root` twice, then `root/children`, often after a SharePoint token mint. That adds up to about 1 s of round trips before any row.
- Another 0.7–2.5 s passes between the last response and `drive_busy` clearing, which is client time.
- **OST lists only the first 200 items of the 300-item folder:** it doesn't follow `@odata.nextLink`. #173 (TASK-0468) fixes that, and TASK-0470 is speeding up OneDrive.

### Receive latency: 4.5 s, and Teams not measured (TASK-0546, TASK-0547): now won

**Now 1.25 s, against Teams desktop's 1.44 s on the same 18 messages.** OST was faster on 15 of them, by a median 268 ms. After the service stored a message, OST showed it in a median 0.15 s, against Teams' 0.41 s. See the rerun above. The baseline's analysis follows.

- A message from OST Test 2 reached OST's model 3.0–5.0 s after the send (median 4.5 s, at load 13.9).
- The push itself arrived 1.2 s after the send (`chat push chats=1 new=1`).
- OST then fetched the chat's newest page again (`…/messages`, 290–560 ms) and rebuilt the timeline, which took another 3.4 s. The pushed message wasn't applied directly.
- **The fix (TASK-0546, #252):** a new message the push carries whole is parsed as a page's is and added to the open chat's timeline, without a fetch. The push's `resource` is the message exactly as a page lists it. Edits, deletes, read receipts and anything else still fetch.

## Rerunning

See `tools/perf/README.md`.
