# OST against Teams: chat-service requests

This page compares how many requests OST and Teams desktop send to the chat service for the same account doing the same things. It also counts CSA, the second source of the chat list.

Since TASK-1010 the chat list comes from the chat service only: the CSA and aggregator requests counted below are from before it.

TASK-0849 (issue #671) set the goal. OST drew HTTP 429 throttles (Retry-After up to 180 s) on an account where Teams desktop drew none. So OST should send no more requests than Teams in each situation, or explain why it sends more.

## Where OST stands

These are the latest runs, all for OST Test 2 against Teams 26334.1703.5459.7547. The burst used Teams 26304 and a second sender.

| Situation | OST | Teams | What's left |
|---|---|---|---|
| Start-up, warm, first 120 s | 36 | 8 | TASK-0908, TASK-0909, TASK-0902 |
| Opening ten chats | 89 (about 15 of them the harness's second selects, #796) | 11 | TASK-0916, TASK-0917 |
| Idle, 10 minutes | 0 | 0 | none (TASK-0907) |
| Receiving the 5-minute burst | 9 (7 with #726's delete fix) | 6 | none |

No run on this page has drawn a 429 since #726 and #764.

## Method

### Clients

- **Account:** OST Test 2, one client at a time. Teams desktop is stopped while OST runs, and OST is quit while Teams runs.
- **Teams:** new Teams desktop on testpc2. Each run records its version and WebView2's.
  - Its network log comes from the WebView2 DevTools port: `record-launch` from the launch, `record` otherwise.
  - Duplicates from the service worker are dropped. A request logged twice, from the same target to the same millisecond, is counted once. In `record` mode the recorder attached to some targets twice until 2026-12-19, and the first count of the 13:20 opens (22) had each Teams request twice.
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

### 2026-12-19, 13:20 UTC re-run

- **Machine and clients:** testpc2, Teams 26334.1703.5459.7547.
- **OST build:** main 69272b56f plus three open PRs: #740 (TASK-0879, 8960e91fc), #764 (TASK-0893, 683049127) and #778 (TASK-0907, 3536daa55). It was built on linuxlt; build id 2bd993ea740a4616523f7fde1c04bd4588a7a7e3.
- **The chats:** the first ten rows of Teams' chat list, without your own notes, opened by name: Teams 6 s apart, OST 10 s apart.
  - The last name, "OST TEST compose pane check", also begins the ninth, "OST TEST compose pane check 2", which came first in both lists. So both clients opened nine chats and then opened the ninth again.
  - Teams' second open of it read nothing. OST's read the chat again, a whole round.
  - The scripts now pick the row of that exact name first.
- **Window:** counted from the first open to the end of the last one's requests.

| Requests | OST | Teams 26334 |
|---|---|---|
| Read horizons (GET) | 13 | 5 |
| Your read written (PUT consumptionhorizon) | 5 (the unread chats) | 5 (3 chats) |
| Message pages | 13 | 1 |
| The conversation (`/conversations/{id}`, and again with `?view=…`) | 22 | 0 |
| rcmetadata | 13 (6 chats answered 404) | 0 |
| Thread | 13 | 0 |
| Drafts (`/v1/users/ME/drafts`) | 10 (404 each time) | 0 |
| **Total** | **89** | **11** |

No 429 on either side.

**Teams** opens a chat from its own store. It read the read horizons of 5 of the ten chats and wrote your read in 3 of them. It read a page for only 1 chat ("OST meet now check 3"), and no thread, rcmetadata or conversation.

**OST** reads each chat afresh on every open:
- the conversation twice;
- the page, the read horizons, rcmetadata and the thread;
- the drafts list, which this account doesn't have.

Opening the open chat again read it all again. Three chats also ran their open round a second time. That came from the measuring harness, not the app.
- The harness's remote-control `js` command ran its expression as a QML binding, so `selectChat(…)` ran again when what it read changed.
- Each second select came right after "rc-js: Binding loop detected for property objectName" in the log.
- #796 makes the command run once, and #800 (TASK-0916) makes a second select of a chat that is still opening read nothing more.
- So about 15 of the 89 requests (3 rounds of 5) were the harness's.

Follow-ups:
- TASK-0916 (#800): nothing re-asked that answered 404, one conversation read, and a second select of a chat that is still opening reads nothing. Its re-measure (2026-12-19 17:00 UTC, nine chats, the harness rounds still in) was OST 62, Teams 8.
- TASK-0917: opens from a kept store, as Teams does.

## Idle for ten minutes

### 2026-12-19, 09:25 UTC run

A chat was open (your own notes) and nothing happened.

| Requests in 10 minutes | OST | Teams 26334 |
|---|---|---|
| Chat service and CSA | 30 (the open chat's read horizons, one every 20 s) | 0 |
| Others | 10 (the user call store, `api.userstore.skype.com` through flightproxy, once a minute) | 6 (Teams' own service and telemetry) |

- **The read-horizon poll:** `Main.qml` re-checked the open chat's read horizons every 20 s while your newest message there was unseen. Since #726 the open chat applies read receipts from the push, so TASK-0907 (#778) removes the timer.
- **The call store read:** it is the calls area's once-a-minute check for "You're in a call on another device". It is followed up separately.

### 2026-12-19, 13:20 UTC re-run, with TASK-0907

This run used the same build as the opens, with your own notes chat open.

| Requests in 10 minutes | OST | Teams 26334 |
|---|---|---|
| Chat service and CSA | 0 | 0 |

The read-horizon poll is gone. The call store read (others, above) is the calls area's to remove.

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
| Every run on this page since #726's in-place pushes and #764 (the burst, the cold start, both AC runs) | 0 |
| Teams, every run | 0 |
