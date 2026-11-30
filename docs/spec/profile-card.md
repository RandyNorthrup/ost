# Profile card (live persona card) — Teams desktop behaviour (spec)

Measured on winpc 2026-11-10 by opening a colleague's card from their picture in a chat.

## Layout

- **Sheet:** 840 × 618, centred, just under the title bar (y 47.5), over a dimmed window.
- **Header (padding 24):**
  - The picture (100) with presence sits at 24.7, 24.7.
  - The name (24/32 bold) sits at 144.7, 42.7.
  - Actions are 44 × 32, one every 52 from 144.7, 74.7: Start a chat, Navigate to org chart,
    Start a video call, Start an audio call, and LinkedIn.
  - Close (24) sits at 800, 16.
- **Tabs** at 148.7 (44 tall, 14; the open one is semibold brand): Overview, Profile,
  Organization, LinkedIn.
- **Profile** (the LPC's Contact view, measured 2026-11-30): the same quick message and
  availability box as Overview, then "Contact information" with every entry in the same
  two-column cells (Email, Chat, Work phone, Mobile, Job title, Department, Company, Office
  location, Business address, as they're set), and no "Show more" link or Organization.
- **Overview:**
  - "Send a quick message" (739 × 32) with Send.
  - An availability box (773 wide, #E0E0E0 border, radius 4):
    - "Last seen {N hours} ago • Free at {time}" (14/19 semibold), or their status.
    - "Work hours: 8:00 AM - 5:00 PM" (12/16).
    - Then their local time: "{time} - Same time zone as you".
  - "Contact information" (14 bold) 20 under the box, then 12 under it Email, Chat
    (imAddresses) and Work phone in 374.3 × 54 cells, two columns 12 apart (remeasured
    2026-11-30): a 20 px #424242 glyph at 7, 17, the label (12 #424242) at 39, 9 over the
    value (14/20 brand) at 39, 25, and Copy (32 wide) at the cell's right on hover. Then
    "Show more contact information" (14 brand, 44 tall, 12 under), which opens Profile.
  - "Organization": "People reporting to {name} ({n})" with 122 × 156 tiles (a 56 px
    picture, the name 14 semibold, the job title 12 #424242), then "Show organization".

## Data

- **Profile:** Graph `GET /users/{id}`.
- **Organization:** `/users/{id}/manager` and `/users/{id}/directReports`.
- **Availability and work hours:** Loki's `/api/v1/schedule` (Teams sends it as a POST with
  `ConvertGetPost=true` and the headers in the body; `X-ClientScenario: Schedule`, a Loki
  token): `nextAvailability {utcDateTime, currentStatus, nextStatus}` and
  `workingHoursCalendar {daysOfWeek, startTime, endTime, timeZone {offset, name}}`.
  OST still asks Graph's `getSchedule` for them and you (the zone name to compare with yours
  when Loki doesn't answer).
- **The first line** is "{presence} • {next free}" (`presenceAndNextAvailabilityString`):
  - Presence (Teams' host `zt` with the rich availability panel on): Away, Be right back and
    Offline (and out of office while offline) read "Last seen {ago}" when they were seen in
    the last year, else the status. Ago (`Me`, whole units rounded down): "{n} m ago" /
    "{n} h ago" on the compact card, "{n} minutes ago" / "{n} hours ago" ("minute", "hour"
    for 1) on the full one, "Yesterday" from 24 to 48 hours, then the date, "Just now"
    under a minute. Available or Busy while out of office read just the status.
  - Next free (module 15713 `QL`; OST `api::profile::next_availability`): out of office →
    "Out of office until {date}" when Oof now, else "Out of office"; today not a working
    day → "Free on {next working day}"; before their hours (their zone) → "Free at {start}";
    after them → "Free on {next working day}"; in them, busy → "Free at {change}" ("Free on
    {next working day}" when the change is at or after their end), free → "Free until
    {change}" when busy or Oof next, else "Free all day". A moment today reads as a time,
    another day as the date without the year ("11/30").
  - Checked on winpc 2026-11-29/30 with OST Test 2 (Away, Mon–Fri 8–5 Pacific): Sunday
    9:11 PM "Last seen 2 hours ago • Free on 11/30"; Monday 12:08 AM "Last seen 9 minutes
    ago • Free at 8:00 AM" (compact: "Last seen 9 m ago • …").
- **The box** (the LPC RichAvailability panel): a 0.67 #E0E0E0 hairline, radius 4, padding 8
  by 10; the 16 px presence glyph (margins 2) and 12 to its right the first line (14/19
  semibold on the full card, 12/16 on the compact one) over "Work hours: …" (12/16); when the
  zone is known, 8 under a 1 px #E0E0E0 rule and a 20 px row: a 20 px #424242 clock and
  "{their time} - Same time zone as you" (12/16). Full card 772.7 × 89.3 at 28, 64 under the
  tabs; compact 304.7 × 86.3 at 13, 206.7.
- **Presence:** the presence service's getpresence: availability, lastActiveTime, note,
  calendarData.isOutOfOffice and workLocation.

## The compact card (hover)

Measured on winpc on 2026-11-12, hovering OST Test 2's picture and name in
the 1:1 chat header.

- Hovering a person's picture or name opens Teams' compact card about 640 ms
  after the pointer arrives (three in-page measurements: 621, 664 and 637 ms).
  It closes 500 ms after the pointer leaves both the trigger and the card
  (Fluent's popover `mouseLeaveDelay`; measured 350–450 ms through VNC).
  Clicking opens the full card.
- It is 340 wide and at most 446 tall (it scrolls), white with a 0.67 white
  border. Teams draws it in its own window, so its shadow is the system's.
  Its left is the hovered item's left and its top is 8 under it.
- The 72 px picture with its 24 px presence at 24, 29; the name 14/700
  #242424 at 116, 52.5.
- Five 44 x 32 buttons every 52 from 24, 106 with 16 px #616161 glyphs:
  Start a chat, Navigate to the org chart, Start a video call, Start an audio
  call, Find LinkedIn profile (the LinkedIn mark in #1177B3).
- "Send a quick message": 255.3 x 32 at 13.7, 163.3, #F3F2F1, radius 4, with
  Send (44 x 32) at 273.7.
- The availability box (remeasured 2026-11-30): 304.7 wide at 13, 206.7, as described
  under Data: "Last seen 9 m ago • Free at 8:00 AM" over "Work hours: 8:00 AM - 5:00 PM",
  a rule, then "12:08 AM - Same time zone as you" (86.3 tall; 38 with the status alone,
  as on 2026-11-12). The compact card abbreviates ("22 h"); the full one says "22 hours".
- What's under the box moves with it: "Profile ›" (12/700 #242424) 16 under it (25, 309
  that day); the email row 30 under that (312.7 x 32 at 1: a mail glyph at 25, the address
  12 px brand at 57, Copy at 290.7); "Show more" (12 px brand, 92 x 32) 36 under that.
- Then the sections under Show more (measured on winpc 2026-11-20, OST Test
  2's card from a message picture, TASK-0133): "Direct reports (n) ›" (12/16
  bold #242424, 115 x 22 with an 18 px chevron) at 24, 392; their 40 px
  pictures (Fluent AvatarGroup, each a person link) from 24, 422; then "Show
  organization" (12 px brand, 131 x 32) at 8, 466 (64, 94 and 138 under Show more;
  439, 469 and 513 on 2026-11-30 with the taller box). The heading and the link
  open the full card on Organization; a picture opens that person's card. A
  person without reports shows no Direct reports block. (On 2026-11-12 the
  sections loaded as placeholders and Badges said "Something went wrong".)
- Profile › and Show more open the full card on Profile; the org-chart
  button opens it on Organization; the LinkedIn button opens it on a
  LinkedIn tab (only a spinner that day).

## OST status

- **Availability (TASK-0406):** both cards word the box as Teams does (Last seen for Away
  too, Free on / at / until / all day from Loki's schedule), with work hours and their local
  time on the compact card as well (`AvailabilityBox.qml`); the Profile tab is Teams'
  (quick message, box, two-column Contact information). Different time zones keep OST's
  "{time} - {zone name}" wording: no test account works in another zone to compare with.
- **Compact card:** built (`HoverCard.qml`) with Teams' timing, from pictures that open
  profiles (messages, channel posts, the 1:1 header, the people pane), message senders'
  names and a 1:1 chat's title. It shows the hovered name and presence until the person's
  data loads. The LinkedIn button and the sections under Show more aren't in it yet.

- **Built:** the card from people's pictures and names in messages, channel posts and replies, the 1:1
  header and the people pane, with Overview, Profile and Organization.
  - It shows their status message and work location.
  - Chat, calls and the quick message open their 1:1 chat.
- **Not built:**
  - The LinkedIn tab and button (an embedded linkedin.com page).
  - Teams' full org chart layout on the Organization tab.
  - Opening from search results.

## Organization tab: Teams' org chart (TASK-0133, measured on winpc 2026-11-20)

- **Data:** Loki, not Graph: `POST https://nam.loki.delve.office.com/api/v2/graphql?
  operationName=useOrgExplorerQueryRef_OrganizationQuery` with a Loki token (Teams'
  lokiTokenResourceUrl `https://loki.delve.office.com/`, aud 394866fc…), headers
  `x-clientfeature: LivePersonaCard`, `x-clienttype: Teams`, `x-clientscenario:
  GetOrgExplorerV2`; variables `{personIds {aadObjectId, smtp}, directsToLoad 20,
  worksWithToLoad 25, …}`. The answer is multipart (`@defer`): `orgexplorer.
  personInFocusV2` with `managerChainTopToBottom`, `directs`, `workingWith` and
  presence. A manager set in Entra took about a day to reach Loki.
- **Layout** (the 750.67 area 40 in, under the #FAFAFA navigation bar with Home /
  Back to previous profile / Next profile):
  - each manager (top first): a 495.4 x 84 card 127.6 in (0.67 #E0E0E0, radius 4),
    the 48 px picture at 12.7, 18, the name 14/20 semibold, their reports count
    with a people glyph at the right (12 px #424242); linked down to the next;
  - the person in focus: 495.4 x 156.7 (the 64 px picture at 16.7, the name 16/22
    semibold at 92.7; under a #F0F0F0 line at 100, "View profile" 127 x 31.3 with
    a contact-card glyph, and "{n} report(s)" / "{n} direct" 10/14 semibold at the
    right when they have reports);
  - "People reporting to **{name}**" between rules, 16 under, then 369.3 x 85.3
    report cards in two columns (48 px picture, name 14 semibold, job title,
    location; a View profile glyph at the top right);
  - "**{name}** also works with" (your own card: "**You** work with") with an info
    button, then 128.6 x 140 tiles 12 apart.
  - A card or tile makes that person the one in focus; View profile opens Overview.
- OST: `api::profile::org_chart` (the query cut to the drawn fields), `ProfileCard`
  Organization, `--profile-org-test`.
