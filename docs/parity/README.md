# Teams desktop parity references

These are the references OST is built and checked against. The goal is to work
exactly like the Teams desktop app for Windows, natively.

- `docs/spec/*.md`: exact behaviour, read from the Teams client's own code
  (module ids cited) and from the live Windows app (winpc, test account
  ost-test1). These are authoritative.
- `docs/parity/*.md`: feature inventories from Microsoft's documentation
  (Microsoft Learn and Microsoft Support; each item has its source).
  Use them as checklists of what exists. Where an inventory and a spec
  disagree, the spec wins.
- `winpc-diff.md`: first side-by-side notes. These are observations only,
  each superseded by the spec for its area.

## Gap list audit (2026-12-08)

The three gap lists were written on 2026-11-06 and had gone stale. On 2026-12-08 every unchecked item was checked against main @ ca1ca45c:
- **Done:** checked, with a note naming the evidence (a Done task, a commit or file:line).
- **Partial:** annotated with what is built and what is missing.
- **Open:** annotated.
- **Dropped:** not applicable (Teams no longer does it, or the item was wrong), moved to a "Dropped" section at the end of its file with the reason.

Every partial or open item names the backlog task that covers it.

### Unchecked items before and after

| Area | File | P1 before → after | P2 before → after | P3 before → after | Total before → after |
|---|---|---|---|---|---|
| Chat list, header, messages and compose | [`gaps-chat-messages.md`](gaps-chat-messages.md) | 35 → 6 | 126 → 50 | 62 → 35 | 223 → 91 |
| Calls and meetings | [`gaps-calls-meetings.md`](gaps-calls-meetings.md) | 36 → 13 | 106 → 74 | 61 → 37 | 203 → 124 |
| Shell, Activity, Settings, Calendar, Files and apps | [`gaps-shell-calendar-files.md`](gaps-shell-calendar-files.md) | 32 → 6 | 121 → 39 | 61 → 28 | 214 → 73 |
| **All** | | **103 → 25** | **353 → 163** | **184 → 100** | **640 → 288** |

### What happened to each item

| Area | Priority | Done | Partial | Open | Dropped |
|---|---|---|---|---|---|
| Chat list, header, messages and compose | P1 | 29 | 6 | 0 | 0 |
| Chat list, header, messages and compose | P2 | 75 | 36 | 14 | 1 |
| Chat list, header, messages and compose | P3 | 27 | 13 | 22 | 0 |
| Calls and meetings | P1 | 23 | 12 | 1 | 0 |
| Calls and meetings | P2 | 31 | 55 | 19 | 1 |
| Calls and meetings | P3 | 22 | 24 | 13 | 2 |
| Shell, Activity, Settings, Calendar, Files and apps | P1 | 26 | 6 | 0 | 0 |
| Shell, Activity, Settings, Calendar, Files and apps | P2 | 82 | 24 | 15 | 0 |
| Shell, Activity, Settings, Calendar, Files and apps | P3 | 33 | 14 | 14 | 0 |
| **All** | | **348** | **190** | **98** | **4** |

The remaining partial and open items are grouped into 47 backlog tasks, one for each feature: TASK-0599 to TASK-0643, TASK-0645 and TASK-0646. Each task gives Teams' behaviour, its acceptance criteria, and the highest priority among its items. Two calls items stay with TASK-0354, which was already open.
