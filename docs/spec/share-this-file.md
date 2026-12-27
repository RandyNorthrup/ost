# Teams' "Share this file"

Opened from Share in a search file card's ··· (Grid view). Measured on winpc 2026-11-11
(Teams 26288), 1280 x 720 CSS px; layout notes are in `desktop/qml/ShareFileDialog.qml`.

## What it does

- **Add recipients** is Teams' forward-dialog people picker. It calls Substrate's
  `POST /search/api/v1/suggestions?scenario=peoplepicker.newChat` with People, Chat,
  Channel and Team requests (`api::search::recipients_body`) on every keystroke. It lists the
  results in the reply's `LayoutHints.BestMatchSuggestions` order. Teams also lists
  Microsoft 365 groups (with their address); OST leaves those out.
- **A person's second line** is Teams' `description`. It is the sign-in name before "@" in
  capitals (`OST-TEST2`), written `(ALIAS) Job title` when there is a job title. A guest
  shows their e-mail instead. A channel's second line is its team.
- **One conversation:** Teams' dialog shares to one destination: a chat or a channel alone, or
  people together (their 1:1 or group chat). Once something is picked its picker offers no more
  chats or channels, and says nothing about it; no text of Teams' for this is known. OST says it
  in its own words when all a search finds can't join the picks: "A chat or channel can only be
  shared to by itself", under the picker, until the search or the picks change. While somebody is
  offered it says nothing. The backend refuses such a mix too, before anything is sent (TASK-1070).
- **Access check:** picking a person runs SharePoint's `CheckPermissions`
  (`{"recipients":[{"email":"i:0#.f|membership|<upn>"}]}`, reply `hasAccess`). Anyone who
  can't open the file puts "The recipient can't access this item" and Give access under the
  card head. Teams keeps the bar after a link is chosen; the link only reaches them when the
  message is posted.
- **A picked chat's or channel's members** (TASK-1082). Teams' dialog doesn't check them; the
  file card it posts does (Teams 26334). OST checks here, once the chat or channel is picked and
  before anything is posted, with one check per pick (`api::share_members`):
  - The roster as it is now: a chat's own, the team's for a team or standard channel, a private
    or shared channel's own. You and bots are left out. Up to 100 people are looked up in Graph
    (`$batch`, 20 at a time) for their sign-in names, then asked about with `CheckPermissions`,
    30 at a time (Teams' `checkAccessRecipientsLimit`).
  - While it runs the bar says "Checking permissions ..."; Share works meanwhile. A
    check that fails says nothing. Someone the directory doesn't know (deleted, or of another
    organization) isn't counted.
  - When some can't open the file: "Some people can't access this item." and Give access, which
    lets those people view the file, no more, whatever the link chosen lets people do
    (`driveItem/invite` with `objectId`, `roles: ["read"]`, `requireSignIn` and no mail). Teams'
    card opens its permission dialog from Give access instead. A refusal, or a partial success, says
    "Permissions not granted" and keeps Give access.
  - Teams gives access to 100 people at most (`inviteApiUserPayloadLimit`). In a bigger chat, only
    the first 100 are asked about, and after Give access the bar says "Only 100 people in this
    chat will get access. Others will have to request access."
  - Nobody is asked about while the link lets them in: anyone's link, or "People currently in this
    chat" for a chat. With the organization's link only guests count.
- **The link line**, and Give access for picked people, open OneDrive's Link settings on its own
  (no Back). An extra choice, "People currently in this chat", sits third, with no line under
  it. Apply sets the card's link line:
  - "People with existing access can use the link" (the starting choice)
  - "Anyone with the link can edit / view"
  - "People in <org> with the link can …"
  - "Specific people with the link can …" (this chat, and people you choose)
- **Share** first makes the chosen link with `ShareLink`. For this chat the body is
  `{"linkKind":6,"role":2,"restrictShareMembership":true,"scope":2,…}`; SharePoint reuses
  the file's existing chat link if there is one. Share then posts one message to the picked
  chat or channel, or to the person's 1:1 or group chat. The message is the note
  (`<p>…</p>`) plus a `properties.files` entry carrying the link's `shareUrl` / `shareId`
  (`api::files::shared_record`, the record Teams sent). Nobody is added to the link: the
  chat service ("p2p") opens it to the chat. With existing access, the record carries the
  file's own address.
- **When it fails** the dialog stays open, with what Teams' toast says under the preview: "Quick
  Share Failed"; a screen reader hears "Failed to share the file". Copy link says what the card
  in place of Teams' link settings says: "Couldn't copy link. Try again later." What SharePoint
  answered isn't shown; the log has its status and error code (TASK-1248).
- **··· ▸ Share outside Teams** closes this dialog and opens OneDrive's share dialog
  (`docs/spec/onedrive-share.md`).
- **Format** (left of Emoji; "Show / Hide Formatting option") puts Teams' formatting bar at
  the top of the message box. It is the compose box's bar: 458 for its buttons, with no
  Discard, at 6.67, 9.67. The box and the dialog grow by 20.67, and the message is sent
  as formatted HTML.

## Not yet in OST

- Teams lists you ("OST Test 1 (You)") among the people. The suggestions service doesn't
  return you to OST, so OST doesn't.
