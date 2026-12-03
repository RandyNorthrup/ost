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
| `scrollback_200` | Scroll back 200 messages | the first scroll to the top of the open 1:1 chat | 200 more messages than at start are loaded and shown | repeated scroll-to-top, as a user would |
| `send_delivered` | Send to delivered | Enter pressed in the compose box | the message shows as sent (Teams' "Sent" tick; OST's message has its server id) | text `OST perf <nonce>`, in the 1:1 chat; deleted afterwards |
| `receive_latency` | Another account's message appears | OST Test 2's send call (`teams-cli send`, wall clock) | the message shown in the open chat | clock offset corrected |
| `switch_teams` | Switch to Teams/channels | click on Teams (or the Teams section in the unified view) | the team list shown | |
| `open_channel` | Open a channel | click on the channel | its posts shown | `targets.json` `channel` |
| `open_thread` | Open a post's thread | click on a post's replies | the replies shown | |
| `search_people` | People search | the last key of the query typed in the top search box | people suggestions shown | the query is `ost te`, so debounce counts in both clients |
| `search_messages` | Message search | Enter in the search box | the Messages results shown | query `perf` |
| `calendar_week` | Calendar week view | click on Calendar | this work week's events shown | |
| `join_meeting` | Join a test meeting | Join now (pre-join screen already open) | connected (in the meeting, call controls live) | `targets.json` `meeting`, organized by ost-test1, nobody else joins |
| `call_connect` | Start a 1:1 call | the call button | connected | the Teams echo bot ("Test call"), so nobody has to answer |
| `onedrive_root` | OneDrive root | click on OneDrive (then My files) | the root items shown | |
| `onedrive_folder300` | 300-item folder | click on the `OST perf 300` folder | all 300 items listed (or the first screen of them plus the total count) | made by `tools/perf/seed.sh`, deleted afterwards |
| `idle_ram_mb`, `idle_cpu_pct` | Idle resources | signed in, chat list shown, 10 min idle, window visible | PSS (Linux) or private working set (Windows) summed over the process tree, and average CPU over the next 60 s | |
| `ram_20chats_mb` | RAM after 20 chats | after opening 20 different chats, 1.5 s apart | as above | |
| `call_cpu_pct` | CPU in a call | 30 s into the echo-bot call, camera off | average CPU over 30 s, summed over the tree (100% = one core) | |
| `install_mb`, `download_mb` | Install and download size | | the installed size on disk, and the installer download | |

Lower is better for every metric.

## Scoreboard

(filled in by the baseline run)

## Where OST loses and why

(filled in by the baseline run)

## Rerunning

See `tools/perf/README.md`.
