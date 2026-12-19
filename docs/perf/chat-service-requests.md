# OST against Teams: chat-service requests

This page compares how many requests OST and Teams desktop send to the chat service for the same account doing the same things. It also counts CSA, the second source of the chat list.

TASK-0849 (issue #671) set the goal. OST drew HTTP 429 throttles (Retry-After up to 180 s) on an account where Teams desktop drew none. So OST should send no more requests than Teams in each situation, or explain why it sends more.

## Method

### Clients

- **Account:** OST Test 2, one client at a time. Teams desktop is stopped while OST runs, and OST is quit while Teams runs.
- **Teams:** new Teams desktop on testpc2. Each run records its version and WebView2's.
  - Its network log comes from the WebView2 DevTools port: `record-launch` from the launch, `record` otherwise.
  - Duplicates from the service worker are dropped.
- **OST:** a test-harness build in testpc2's WSL. The build's tree is named with each run.
  - The measured OST logs each request at debug (`RUST_LOG=…,teams_cli::api::client=debug`).
  - A first OST signs in a fresh profile. The measured OST then starts from that profile, as a returning user's start.

### What is counted

Counted:
- the chat service (`*.ng.msg.teams.microsoft.com`; for Teams, `/api/chatsvc/<region>/`);
- its aggregator (`chatsvcagg`);
- CSA.

Not counted: Graph, the middle tier, presence and the rest. The tables mention them where they differ.

### Scripts

The compose agent's scripts, kept outside the repository:
- `cmp849.py` classifies OST's log;
- `teams_net849.mjs` records Teams;
- `run849.sh` runs the burst;
- `cold893.sh` runs the cold start;
- `ac849.sh` and `ac849b.sh` run start-up, opening ten chats and idle.

## Start-up

### 2026-12-19, warm start

- **Run:** 09:25 UTC on testpc2.
- **Teams:** 26334.1703.5459.7547 (WebView2 159.0.4402.72).
- **OST:** a test-harness build of main 827168e43 plus two open PRs:
  - #740 (TASK-0879, 10cb924b8);
  - #764 (TASK-0893, 7001536bf).
- **Window:** the first 120 s of each client's start.

| Requests | OST | Teams 26334 |
|---|---|---|
| Chat list: CSA, aggregator, chat service | 3 + 9 older slices | 0 |
| Unread read-back: the chat service's list | 1 + 4 older slices | 0 |
| CSA start-up sync (`discover`, `discover/events`, `updates` ×2) | 0 | 4 |
| `48:` streams (saved, threads, mentions, reminders, notifications) and the notifications conversation | 10 pages, 1 conversation | 0 |
| Threads (group chats' properties) | 5 | 0 |
| Conversations, read horizons, rcmetadata, user properties | 1 conversation, 1 rcmetadata, 1 properties | 3 conversations, 1 read horizon |
| **Total** | **36** | **8** |

Neither client drew a 429.

**Teams** read no conversations list at all. Its own store holds the chats, the activity feed and the badges between runs. CSA's delta (`teams/users/me/updates`, with the token it kept) brings them up to date.

**OST** read the whole list again: the first slice, then 9 older ones. It kept those slices only in the process, for ten minutes.
- OST's first list read also fell through CSA and the aggregator before the chat service answered.
- The unread read-back read the list once more (pageSize 100, 4 older slices).
- OST read every `48:` stream at start.

Follow-ups:
- TASK-0908 keeps the older slices across starts.
- TASK-0902 takes the start's unread state from the CSA sync.
- TASK-0909 reads the `48:` streams when they're shown, as Teams does.

### 2026-12-18 and 19: cold start (a fresh sign-in)

TASK-0893 (#764) measured this. Before it, a fresh sign-in sent 33 requests in its first 6.5 s and drew a 429. Most of them were four missing `48:` streams, asked twice each, and bot chats read one by one.

With #764 (2026-12-19 05:20 UTC, testpc1, OST Test 1):

| Start | First 15 s | First 120 s | 429s |
|---|---|---|---|
| The sign-in itself (fresh profile) | 15 | 15 | 0 |
| The next start from that profile | 4 | 15 | 0 |

## Opening ten chats in a row

(The 13:20 UTC re-run's results go here: the ten chats from Teams' own first ten rows, opened 6 s apart.)

## Idle for ten minutes

### 2026-12-19, 09:25 UTC run

A chat was open (your own notes) and nothing happened.

| Requests in 10 minutes | OST | Teams 26334 |
|---|---|---|
| Chat service and CSA | 30 (the open chat's read horizons, one every 20 s) | 0 |
| Others | 10 (the user call store, `api.userstore.skype.com` through flightproxy, once a minute) | 6 (Teams' own service and telemetry) |

- **The read-horizon poll:** `Main.qml` re-checked the open chat's read horizons every 20 s while your newest message there was unseen. Since #726 the open chat applies read receipts from the push, so TASK-0907 (#778) removes the timer.
- **The call store read:** it is the calls area's once-a-minute check for "You're in a call on another device". It is followed up separately.

(The 13:20 UTC re-run, with TASK-0907, goes here.)

## The scripted burst (receiving)

A second OST (OST Test 3) sends a fixed five-minute script into the 1:1 chat that the measured client has open. The script holds:
- four texts and a file;
- two edits;
- three reactions, one of them taken back;
- two deletes;
- a read receipt;
- a last text.

| Run (UTC) | Client | Chat service + CSA requests |
|---|---|---|
| 2026-12-17 15:00 | Teams 26304 | 6 (all read-horizon writes) |
| 2026-12-17 15:00 | OST main 32adb6b4 | 215 |
| 2026-12-17 15:00 | OST with #694 | 161 |
| 2026-12-17 19:05 | OST with #726 | 86 (one 429, Retry-After 180 s) |
| 2026-12-17 21:38 | OST with #726 and TASK-0879/0880/0881/0882 | 30 |
| 2026-12-18 17:58 | the same, with that day's fixes | 9 |
| 2026-12-18 23:55 | the same, before #726's delete fix | 9 (7 horizon writes, 2 page reads after the deletes) |

What took each step down:
- **#726, in-place pushes:** the open chat applies pushed messages, edits, deletes, reactions, files and read receipts without reading its page again. This includes the service's delete push, which names its message in `skypeeditedid`.
- **TASK-0879 (#740), suggested replies from the push:** no timed reads after a message.
- **TASK-0882 (#733), chat-list rows from the push:** no list read after an edit, a reaction, a delete or a file.
- **TASK-0880 (#732):** the re-read of a chat with no members listed is kept.
- **TASK-0881 (#741):** opening a chat makes one shared thread read.

With #726's delete fix the burst comes to 7, all read-horizon writes for messages you read. Teams' 6 were the same kind of writes.

## Throttles

| Run | 429s |
|---|---|
| Burst, 2026-12-17 19:05, OST with #726 | 1 (Retry-After 180 s) |
| Cold start before #764 | 1 |
| Every run on this page since #726's in-place pushes and #764 | 0 |
| Teams, every run | 0 |
