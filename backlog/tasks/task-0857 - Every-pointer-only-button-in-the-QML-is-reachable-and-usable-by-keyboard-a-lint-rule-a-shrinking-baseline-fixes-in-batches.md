---
id: TASK-0857
title: >-
  Every pointer-only button in the QML is reachable and usable by keyboard: a
  lint rule, a shrinking baseline, fixes in batches
status: In Progress
assignee:
  - '@ci-agent'
created_date: '2026-12-17T02:42:00Z'
updated_date: '2027-01-01T03:25:00Z'
labels:
  - qml
  - lint
  - accessibility
  - keyboard
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OST's chat header call button (Conversation.qml's HeaderAction, a Rectangle plus a TapHandler) takes no keyboard focus: Tab never reaches it and Enter or Space does nothing, while Teams' equivalents are reachable by keyboard (found by the calls agent; TASK-0856 fixes the header itself). The pattern is likely widespread: any Item made into a button with a TapHandler or a MouseArea, instead of a Control. A static check finds them all, a baseline keeps the count from growing, and the fixes land in batches, shared components first.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 tools/lint has a check, with unit tests, that flags any QML object acting as a button (a TapHandler with a tap handler, or a MouseArea with onClicked/onPressed/onReleased) that is not a Control and lacks any of: activeFocusOnTab (or a FocusScope owner that forwards focus), Keys handling for Enter/Return/Space, Accessible.role (Button, MenuItem and the like) and Accessible.name
- [x] #2 A decorative or pointer-only object is exempt with a short justification comment the check reads; the exemption without a reason is itself a finding
- [x] #3 CI runs the check (tools/lint/lint.sh) against a per-file baseline that may only shrink, as qmllint's does
- [ ] #4 HeaderAction (Conversation.qml) is fixed here: TASK-0856 dropped its keyboard part; its hover tooltip stays TASK-0856's, coordinated with the calls agent (whoever lands second rebases)
- [ ] #5 Teams' keyboard model is measured first on a test PC (Tab stop order in the main window, chat header, hover bar, compose toolbar, chat list and calendar; which groups use the arrow keys, F6, Home/End) and written in the task
- [x] #6 A shared RovingGroup gives a group one Tab stop with Teams' arrow-key behaviour; the check accepts items inside it (or inside an enclosing object with roving focus) without a Tab stop of their own, still requiring their role and name
- [ ] #7 The count by file is reported, and the findings are fixed in batches, shared components first, each with a QML test asserting Teams' model for its region (the number of Tab stops through it, arrows within its groups, Enter and Space activating); the look and the mouse behaviour don't change
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Teams' keyboard model: the walk (UI Automation, focus keys only: Tab, Shift+Tab, F6, arrows, Home, End, Esc; no Enter, Space or typing) is booked on testpc1 (teams-testpc1 + acct-ost-test1) 2026-12-17 06:55-07:25 UTC (22:55 Pacific). testpc1's Teams auto-updated to 26334.1703 tonight, so this walk measures 26334, not the 26304 reference; the log records the version it read.

Walk 1 (testpc1, 2026-12-17 06:55-06:58 UTC, Teams 26334.1703.5459.7547, focus keys only). Chat view: Tab cycles 19 stops: app bar (one stop) > chat list header toolbar > filter toolbar > More filters > chat list tree (one stop) > the item's More chat options > Teams and channels (Jump to) > chat participants > tab list > chat header actions toolbar (one stop) > message list > compose box > formatting toolbar (one stop) > send toolbar > title bar: Collapse app bar, Back, Search, Settings and more, Profile; Shift+Tab reverses. F6 cycles chat list header > chat header > compose > search > app bar; Shift+F6 reverses. Chat list tree: Down/Up move and open, Home first item, End last, Right into the item's ··· button, Left back. Not measured yet (walk 2, 12:05 UTC): app bar arrows, message hover bar, compose toolbar arrows, calendar grid.

Stray, per the stray-message rule: testpc1's Teams was signed in as OST Test 3, not test1, while walk 1 held acct-ost-test1. Two Down presses in its chat list selected and so opened two of test3's unread group chats ('OST meet now check 3', 'OST group test'), which are probably marked read now. Nothing was sent or changed otherwise. Walk 2 holds acct-ost-test3.

Walk 2 (testpc1, 2026-12-17 12:05-12:06 UTC, Teams 26334.1703, acct-ost-test3 held) measured nothing: Teams wasn't the foreground window, so the keys never reached it. Stray, per the stray-message rule: about 40 Tab/arrow/Home/End presses, one Ctrl+3 and a few Esc went to whatever window had testpc1's console foreground then (no Enter, Space or typing). The walk now sends a key only while Teams is the foreground window (Alt-press unlock, GetForegroundWindow checked before every key) and stops otherwise.

Walk 3 (testpc1, 2026-12-17 14:30-14:31 UTC, Teams 26334.1703, acct-ost-test3 + teams-testpc1 held; Teams foreground checked before every key, no stray keys). App bar: Down / Up move between apps, Home the first (Activity), End the last (View more apps), Left / Right nothing, Tab leaves for the chat list header's More list options. Chat list: Tab stops Unread (Filter options toolbar), More filters, the tree's current item. Header: the item's More chat options, Teams and channels (Jump to), the participants list, the tab list, the chat actions toolbar (Find in chat first), the message list (its newest message), the compose box (Edit "Type a message"), the formatting toolbar (Show Formatting options first), Send (ToolBar "Actions for new message"), then the title bar. Formatting toolbar: Right / Left move (Show Formatting options, Emoji GIFs and Stickers, Attach files, Loop components, Actions and apps), End the last, Home the first, Esc stays; Send's toolbar: Right / Left stay on Send; Shift+Tab from Send goes back to the tool left, then the message. Calendar (the Outlook calendar): Tab cycles an event, the day's work plan button and More options.

Walk 4 (testpc1, 2026-12-17 14:33:08-14:33:49 UTC, same holds, no stray keys) settled wrap: the app bar goes round (End then Down: Activity; Home then Up: View more apps); the formatting toolbar doesn't (End then Right twice stays on Actions and apps; Home then Left stays). Message list: one Tab stop on the newest message, Up / Down between messages, Left / Right nothing, Tab to the message box, Shift+Tab from the box back to the list; Esc in the box goes back to the chat list's item. Calendar: from an event, Left / Right change days, Up / Down half-hour slots, Home / End go to the calendar view; F6 cycles search, app bar, calendar. Not measured: the message hover bar (TASK-0370 has its research).

Built so far (#693): tools/lint/qml_keyboard.py, a check (with 55 unit tests) that finds every QML item made into a button with a TapHandler or a MouseArea, rather than a Control, and names what it lacks for the keyboard: Tab focus, Enter and Space, an accessible role and name. Items inside a keyboard group (a roving group, an object that takes focus and moves it with the arrows, or one marked `// keyboard-group:`) need only their role and name; `// keyboard: <why>` exempts a decorative or pointer-only one, and an exemption without a reason is a finding. It runs in tools/lint/lint.sh's qml part against a per-file baseline (tools/lint/qml-keyboard-baseline.json, 1873 in 291 files with main's counts) that fails above and gives a notice below, and in the merge loop's PR check on the merged tree; CONTRIBUTING.md documents it. Teams' keyboard model, walked on testpc1 (Teams 26334.1703, walks 1, 3 and 4 above), is written here for the batches. Still to do: the fix batches (AC #4, #6, #7: batch 1 RovingRow / RovingColumn with the message box's toolbars, batch 2 the app bar, then the chat list, the chat header's HeaderAction and the hover bar, whose model is still to be measured, AC #5).

Batch 1 (branch task-0857-roving-group, on #693): RovingGroup.qml (orientation, wrap, Home / End, the item left remembered, one Tab stop, Enter / Space pressing the item, the focus kept in place when a Repeater makes its items anew) with tst_roving_group.qml; the keyboard check follows a Component used by id as delegates to where it is used, and runs in 16 s instead of 72 s; the compose box's toolbars (single-line, multiline, post) and Send are RovingGroups, ToolButton32 takes Enter / Space / press action with Fluent's focus outline, the message is a Tab stop and Tab / Shift+Tab leave it instead of typing a tab (tst_compose_toolbar_keys.qml walks the real ComposeBox). Baseline 1873 -> 1872.

Follow-up for a later batch: Shift+Tab from the chat's message box should land on the newest message (Teams, walk 4); batch 1 sends it to whatever precedes the box in the focus chain. Pointing it at Conversation's message list needs Conversation.qml, which open PRs #425, #494, #496 and #703 touch.

Batch 1 redesigned (coordinator, 2026-12-17 16:00 UTC: nothing slower than main): no RovingGroup wrapper. The Row or Column that already holds the items becomes the group (RovingRow.qml, RovingColumn.qml; the behaviour in roving.mjs), so a toolbar gains no object; Send (and Cancel / Done) are Tab stops of their own beside the tools' group. The first two benches (wrapper FocusScopes): +1.7 % and +1.1 % of ComposeBox creation; the redesign is re-benched 19:05 UTC.

Header hand-over, read 2026-12-25 21:00 UTC on testpc1 (Teams 26334.1708.5530.6563, a group chat's header): Shift+Tab from the header's tab list goes to "Name group chat", Tab to "Meet now" in the "Chat actions" toolbar. In OST, with only the chat pane open, the focus chain after the tab strip is the message list, the compose box and its toolbar; none of the header's buttons is in it, so a call can't be started from the header by keyboard except by shortcut. Not measured yet: whether Teams' "Chat actions" toolbar is one Tab stop with the arrow keys. #4 stays open until the header's buttons can be reached by Tab in a chat, a channel and a pop-out, with a test for each.

2026-12-25 (ci, clean-up): the unfinished work is on two local branches, to go as one PR before the next feature release, after #996 and the stack that follows it (owner: ci): parked/task-0857-presstap2 (e7db416b6; rebase on main without 1bfc95438, which is main's ee622bae0; then 98d1602e4, the ruff format of test_qml_keyboard.py, from archive/branches-1225/parked-0857.bundle): the app bar on RovingColumn, Enter and Space for plain buttons with Fluent's focus ring, PressTap and five dialogs, one FocusRing only while the keyboard is in use, the keyboard mode as keyborg, and the bench results; then parked/task-0857-b-inline's 8 commits on top: batch B (4fd3c9d77, 651320bb3, notes 2b0439713), the meeting body keeping Tab (1079ad7d6), and walks 5, 6 and 7 (6c38a4add, f4993a34e, 224212de4, 237deae96), which are measured evidence for AC #5 (Teams' keyboard model on a test PC). task-0857-press-keys, task-0857-presstap and task-0857-app-bar were superseded (presstap's two commits range-diffed against presstap2's ca6f9e439 and 5358d878c: only rebase context and a branch name in a note differ) and are kept in that bundle.

The formatting bar's More options belongs to this task too (compose agent, 2026-12-26): like the bar's other buttons, it is a Rectangle with a TapHandler (FormatBar.qml, 11 findings in the keyboard baseline) and can't take the keyboard. Read back over AT-SPI on linuxlt (2026-12-26 13:55 UTC), it is a push button menu without the focusable state. Teams: the formatting toolbar is one Tab stop with the arrows inside and no wrap (walk 4 above), and More options is one of its items.

Format bar batch (2026-12-26, ci; branch task-0857-format-bar on #1060's head): FormatBar.qml's 11 findings fixed and taken out of the baseline. The buttons and More options are one RovingRow (ToolBar "Message formatting"): one Tab stop, Left / Right stopping at the ends, Home / End, Enter / Space through the accessible press action, back in on the button left. Discard is a Tab stop of its own after the bar, before the box: test-infra's compose walk (testpc1, 2026-12-25 ~13:00 UTC, the caret in a code block) put Shift+Tab from the box on newMessageCommands-discard-draft in a toolbar of its own, and compose3's list of the bar's 24 controls has no Discard. The popups (More options, Highlight, Font color, Font size, Rich style, Insert link, the table grid and menus) open by keyboard on their first stop; arrows, Enter / Space; Esc, Tab or Shift+Tab close them, the focus back on their button (Qt's Popup does that itself). Opened by the mouse they take no focus. Fluent's outline and the tooltip on keyboard focus. roving.mjs gains gridStep, RovingRow homeEnd. tst_format_bar_keys.qml: 14 cases with real keys.
Not measured in Teams' bar yet, so each is a switch set as Fluent's toolbars do it: Home / End (keysHomeEnd), wrap (keysWrap), the tooltip on focus (tipsOnFocus), the focus after Enter on Bold (keysKeepFocus: off, the box as a click) and after a pick (pickKeepsFocus), and whether the second entry lands on the button left; nor F6 or Tab from inside the bar, nor Shift+Tab from the box with plain text in it. A keyboard walk of Teams' bar on testpc1 is booked for 2026-12-27 02:30-03:00 UTC to settle them.

Format bar hosts (2026-12-26, ci, coordinator's reading of the PR): the share dialog's message, an event's description and an event email's body are Tab stops now, keep their selection while the bar has the focus (persistentSelection: a TextEdit drops it, so Bold by Enter bolded nothing there) and are left by Tab / Shift+Tab with no tab character typed, as the compose box is. Discard in the compose box gives the focus back to the message. tst_format_bar_hosts.qml (three hosts, the real components) and a test in tst_compose_toolbar_keys.qml; each red with its fix taken out.

Calendar batch (owner calendar, 2026-12-26, from the sweep of the meeting form's TapHandlers in #1043's review): two child tasks of this one (their parent_task_id), answering an invitation, the recurrence dialog and the suggestion lists by keyboard as by mouse (high, its #1 and #2 before the next feature release), and Outlook's event page by keyboard as by mouse, the page a work account gets for any event opened from the calendar. (Not named by id here: task_refs refuses a parent's line naming its children, which come later.)

The title bar's clear button (search box, 2026-12-27): it is one of TitleBar.qml's pointer-only buttons in the baseline. Code for its keyboard exists already, written with Gemini Neon along with the search box's own fixes and left out there because that task doesn't ask for it: a Tab stop while the button shows, Enter and Space, the accessible press action, a focus ring, and the box's "leave" handlers (Go to, slash commands, suggestions) no longer firing when the focus moves from the box to its button. Patch: ~/.cache/ost-agents/agy/out/n0945/TASK.patch on the laptop, TitleBar.qml's part (the clear button and every `clearButton.activeFocus` condition). To check before using it: the focus ring should be the shared FocusRing, Teams' own Tab order around the box isn't measured, and its test has to be written (the patch's own copies Main.qml's history).

Round a (2026-12-27): ten files of teams, channels, Help and personal accounts, 77 findings, all out of the baseline: ChannelNotifyDialog, ChannelModeration, ChannelMenu, MembersView, TeamSettingsView, HelpView, ManageChannel, ManageTeam, PersonalPeopleView, PersonalEventPage. Each has a test file tst_…_keys.qml. New shared parts for the next rounds: cell_rows.mjs (rows with buttons in them as one Tab stop, found again when the rows are made anew), FocusFollow.qml (a view scrolls to what the keyboard's focus reaches, and stays put while a button is pressed) and desktop/tests/KeyTestCase.qml.
- When the row, person or button under the keyboard goes, the focus moves on by itself, and never onto a button that acts at once (unblock, remove, call): a second Enter, pressed as nothing had happened yet, would do that to somebody else.
- Radios: in Teams all three groups here are radio groups where an arrow chooses. The notification dialog's do so too, as nothing is written before Save. The two for who may post (Moderation, the General channel) are written at once here, so arrows move and Enter or Space chooses.
- Not read in Teams yet: the order of the stops on these pages, the tables of people and channels, where the focus goes after a row goes. One reading on a test PC is asked for; #7 stays open for it.
- Still mouse only here: Dropdown.qml (the notification dialog's desktop preference) and DatePickerField.qml (an event's dates), both in the baseline, and links inside a Text (Help, the notification dialog, Delete channel), which the check doesn't see. For the next round.

Round j (2026-12-27): six files, 57 findings, all out of the baseline: CreateTeamDialog, CreateChannelDialog, CreateTeamPage, GroupPictureDialog, EmojiPanel, FunPicker. Each has a test file tst_…_keys.qml. New shared part: RovingGrid.qml with grid_keys.mjs, a grid of choices as one Tab stop, kept on its item when the items are made anew (rounds before had rows and columns only).
- Arrows choose where Save, Create or Done follows, and for Create team's three ways. A team type closes its page at once, so arrows move there and Enter chooses.
- When a GIF, sticker or emoji goes with new results the focus is on the search, and a category or a pack opens on Back: a second Enter never sends one.
- The emoji catalogue is compared as text before it is read again: each picture that landed made every emoji anew, and the keyboard lost its place.
- Mended with it: Change group picture's Emoji page had only its first category; a renamed channel of a template lost the caret after each letter; Create a team "From scratch" on the page had neither Close nor the question before it is discarded; Create a channel's type list stayed open after its dialog.
- Not read in Teams yet: every stop order and group here; whether the arrows go on from one emoji section to the next; the Menu key on an emoji; where the focus goes after a pack, category or tab opens, or an item goes; what Esc does in Create a team once something is typed (here it closes without a question, and from the type page too).
- Still mouse only here: Create a team's Privacy list (Dropdown.qml) and the two links inside View Terms.

Built so far (#1200): round e, part 1 (2026-12-27): five files, 26 findings, all out of the baseline (1714 to 1688): RecapWindow, RecapCard, AudioRecapPlayer, RecapShareDialog, RecapTemplateNameDialog. Each has a test file tst_…_keys.qml. The Meeting Recaps page (MeetingRecapsView, 40 findings) is built and tested too and follows in a PR of its own, as several open PRs change that file.
- On the recap window's rows of pages the arrows only move, Enter or Space chooses: choosing one loads something or asks Copilot. When what has the keyboard goes, the focus goes to the page's pill, never onto a template card, which asks Copilot at once.
- In Share recap access the mark stays with the person when more people come in. Opened from a chat's menu, the dialog gives the focus back when it closes: on Qt 6.10 it was on nothing before.
- Not read in Teams yet: the stop order and the groups here. No screen reader and no right-to-left layout tried, nobody has used it in the running app yet.
- What was found on the way but isn't a matter of the keyboard has a task of its own, added with the PR.

Round b (2026-12-27): thirteen panels, dialogs and cards, 75 findings, all out of the baseline: AppLinkCard, BannerImageDialog, ClipEffectPanels, CopilotUpsellView, LobbyToast, MeetingAppsPane, MeetingInfoPane, OutlookAcceptableTimes, OutlookEditorSettings, PersonalCloudPicker, PhoneAudioDialog, RoomHome, RoomRemotePane. Each has a test file tst_…_keys.qml; tst_panels_outline_contrast.qml checks the outline on light fills in High contrast.
- A second Enter never acts by accident: an app card that is collapsed or removed leaves the keyboard on the message box, not on Send; when the meeting whose Join has the keyboard goes from room mode's home, it moves to the cast icon, not to the next meeting's Join; a toast that shows somebody else first takes it off Admit and Deny.
- Closed by keyboard, Meeting info, Room Remote and the meeting's Apps give the focus back to what had it.
- Not read in Teams: the order of the stops in these places, and what a room's console does by keyboard. #7 stays open for it.
- Still mouse only here: the clip drawer's own Back and Close, links inside rich text, and moving the picture in Add a background image, which is by dragging only.

Built so far (#1226): round g (2026-12-27): six files of people, teams and files, 69 findings, all out of the baseline: CommunitiesView, YourTeams, HoverCard, DetailsPane, PeopleView, PeoplePane. Each has a test file tst_…_keys.qml. Written by a cloud agent, read, corrected and drilled by the finisher.
- When the row under the keyboard goes: in the roster and the teams the focus goes to the row in its place, on what does nothing dangerous; from a contact to the views, from an invite to the tabs, as their first button acts at once. Enter on a person's row of the roster does nothing.
- An open menu whose rows change with your rights (a person's in the People pane, its More actions) keeps its rows by what they do: the focus stays on its own, and when that goes the menu shuts. By number, Enter could have become "Remove from meeting".
- The roster and a file's activity keep their rows in place (keyed_rows.js): a reply being typed survives the next read. Such lists are copies of people: the scan of QML copies finds them now (backend_identity_mask_tests.rs), and a test hides and shows a roster's names while its rows stay.
- Add to contacts: the mark stays with its person when another answer comes in (mark_key.mjs).
- Questions before deleting open on Cancel when asked by keyboard.
- Not read in Teams yet: the order of the stops here, what Enter does on a roster row, whether a person's card opens by keyboard. The reading is asked for; #7 stays open for it.
- Still mouse only: a person's card opens on hover only, so the keyboard gets into it only from its message box; Dropdown.qml (Accept's team) has no list by keyboard, the arrows choose in place.
- Runs on Ubuntu 26.04: 27 December 2026 (with main aa9513c17, round a and the mark that stays with its person), 1293 desktop, 4771 engine and 156 ost-vfx tests, all 205 QML files, clippy both ways, qmllint and the keyboard check clean, and two faults put into the name-copy scanner red as predicted; 28 December, rebased on main 1c6bd9828, 1606 desktop tests and clippy both ways clean, the 12 QML test files concerned green on Qt 6.11.2 and 6.10.2.

Built so far (#1285): round k (2026-12-28): four files, 41 findings, all out of the baseline: BreakoutTab, ChannelMeetingsPane, FindPane, OutlookFormPane. Test files: tst_breakout_tab_keys, tst_channel_meetings_keys, tst_find_pane_keys, tst_outlook_form_pane_keys.
- A channel's Meetings pane: the filters are one Tab stop, and so are the meetings; Up and Down go from meeting to meeting, Left and Right along a meeting's Edit, Chat and More.
- In the Organizer filter and Find's From filter, Enter takes the person marked, also when the search's answers have changed the list since.
- The event form's Graphics pane and Accessibility checker, opened by keyboard, have the keyboard; Esc and Close give it back to the button.
- The Email reminder dialog has round k's keyboard in place of the first version: the reminders are one Tab stop, the calendar's arrows go on into the next month, and after Remove the keyboard is on the next reminder's Edit, never on another Remove (tst_outlook_email_reminder_keys).
- Fixed with it: in a big chat Find's From list ran off the window; a menu destroyed while it was open logged errors.
- 53 test files pass on Qt 6.10 and 6.11.
- Not read in Teams yet: the order of the stops here. Not tried by hand in the running app. #7 stays open for it.

Built so far (#1673): round h (2026-12-31): the Store and the pages around apps, seven files, 53 findings, all out of the baseline (1386 to 1333): StoreView, ManageAppsView, TeamAppsView, AppPermissionsDialog, AgentStore, PlaylistPicker, ConfirmDialog. Each page has a test file tst_…_keys.qml.
- Cards in rows are one Tab stop, the arrow keys move along them, up and down by a row (CardGrid.qml, card_grid.mjs).
- An app's details take the keyboard along: a page opened with it starts on its Back, and Back returns to the button it was opened from.
- A confirmation dialog: Tab reaches Cancel, the button that does it and a check box; an Enter typed as it comes up answers nothing. Orca reads its question, no other screen reader was tried.
- Outlines are shown on a row under the mouse as well, and in High contrast.
- Checks: all 395 QML test files on Qt 6.10.2, 143 Node test files, the 19 QML files concerned on 6.11.2, qmllint with nothing above the baseline, CI and Coverage green at 2256085efc.
- Not done: the pages by hand in the running app; Teams' own order of the stops on these pages hasn't been read. #7 stays open for that and for the rest of the baseline.

Built so far (#1662): round d (2026-12-31): sixteen cards, menus, pickers and small pages, 37 findings, all out of the baseline (1426 to 1389): ChatRequestView, QuoteCard, ChatNotifyFlyout, DraftsView, ScheduledMeetingCard, ChannelCalendarTab, CallHealthPane, CaptionsSettingsMenu, OtherDeviceBanner, PeopleTagPicker, SharePeoplePicker, VoicemailTransferPicker, SearchPreview, SearchCombobox, LoopCommandingSurface, PlansPage. Each has a test file for its keys, 92 tests in all.
- The three people pickers keep their mark on the person when more suggestions come in (mark_key.mjs). Before, Enter could take whoever had moved into the marked row: a chat could be shared with, or a call forwarded to, somebody not chosen.
- FocusFollow takes a margin now (a menu's rows: none). In a channel's calendar the arrows follow what is drawn in a right-to-left language too.
- Found on the way, with tasks of their own: a click on the text of a searchable list doesn't open it; Loop's toolbar takes Left and Right the wrong way round in a right-to-left language.
- Not compared with Teams yet, no screen reader in use, and nobody has used it in the running app; #7 stays open for it.

Teams' keyboard, walks 5 to 7 (2026-12-23 and 24, a test PC and a test account, Teams 26334.1708.5530.6563, 1920x1032, focus keys only). They are on main only now; until then they lay on the unfinished branch that the note of 2026-12-25 names.

- Main window, from a channel's row: the row's More channel options; the channel header (team picture, name, the Posts tab, Meet now); the newest post (one stop); Post in channel; the title bar (Collapse app bar, Back, Search, Settings and more, profile); the app bar (one stop); the list header (More list options); the filter pills (one stop); More filters; the tree (one stop, the selected row). 17 stops round the window.
- F6 from there goes round four places: the view's tab bar, Search, the app bar, the list header. None is inside the message list or the compose box.
- A menu (Shift+F10 on a channel's row): the first item takes the focus; Down and Up go round at both ends; Home and End go to the first and last; Left and Right do nothing on an item without a submenu; Tab closes the menu and goes to the row's More channel options.
- The tree of chats, teams and channels: Down goes row by row, through See all channels, See all your teams and the Communities section, and stops at the last row. It doesn't go round.
- Settings (Ctrl+,): the focus starts in Find in settings; the left navigation is one stop; each switch is a stop of its own. Up, Down, Home and End on a switch scroll the page, and the focus stays.
- Files: Create or upload, each navigation link a stop of its own, the recent-file card, the filter tabs, Filter by name, Select all rows, then the title bar. Tab didn't reach the rows of the list in 20 stops.
- More apps: it opens with the focus in Search apps; Tab goes to the grid of apps (one stop), the next Tab leaves the flyout for Collapse app bar. From there the arrows did nothing and Esc didn't close it.
- Your profile: a menu. It opens on "Available, change status"; Tab, Shift+Tab, Down and Up go item by item, Home and End to the first and last (Add another account), Esc back to the profile button.
- New meeting (Outlook's form): it opens in Add title, then Invite required attendees, Response options, the date and time, Open scheduler, Add a room or location, the Teams meeting switch, Event body. In the body Tab and Ctrl+Tab stay (the editor takes them); Shift+Tab leaves it for the field before, F6 for Search. OST's body had no key out but Esc then; since 829ba3eb40 Shift+Tab leaves it too.
- A message (Up from the newest): one stop that holds its text, its options and the bar of reactions. Left and Right don't move into the bar, Tab goes to the message box, Shift+F10 opens no menu, Esc goes to the chat's row in the list.

Not measured: whether Enter on a message opens its bar, which is what #5 still lacks; the arrows among the filter pills (UI Automation read Unread after every key); whether a disabled button of a toolbar keeps its stop; whether Space acts on the key's way up, and whether a held Enter repeats; the Apps store, Meet now's dialog and the call bar.
<!-- SECTION:NOTES:END -->
