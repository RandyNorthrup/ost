---
id: TASK-1346
title: >-
  In other app languages 866 texts stay English although Teams has them: the
  list of Teams' text ids is out of date
status: Done
assignee:
  - '@ci-agent'
created_date: '2026-12-27T20:04:00Z'
updated_date: '2026-12-28T13:52:00Z'
labels:
  - desktop
  - bug
  - lint
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OST shows a text in the app language only when desktop/i18n/ids.json gives it a Teams string id. Texts Teams has no wording for are listed in desktop/i18n/untranslated.txt. Many texts added since stand in neither list, so they stay English in every other language and nobody notices.

Counted on 2026-12-27 at 89eff4106 with l10n.py's own reader and matching, against Teams 26334.1703's English texts:
- 7,780 texts in OST (QML and Rust), 5,927 with an id, 582 listed as untranslated.
- 1,282 in neither list. For 866 of them Teams 26334 has the English text, for 411 it has none, 5 name an id that isn't in that build.
- Most of the 866: ChatList 52, ComposeBox 46, SettingsView 46, CallWindow 43, AudioTestDialog 42, PaPane 30.
- 43 entries of ids.json belong to no text any more.

Not known yet: whether each of the 866 is translated; which id is right where one English text has several; whether all these ids exist in the build the app loads its translations from (teams_resources.json names 26304, not 26334). A wrong id is worse than English.

Rust texts that reach tr() through a variable (settings_search.rs, for one) are not seen by l10n.py's reader and are not in these numbers.

Order: first a lint check, so that no new text is missed; then the two points about the ids on paper; then the missing ids are added, without changing one that is there (decided 2026-12-27: a full `l10n.py gen` would take another id for 44 texts that have one).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A lint check in CI fails for a text that is in neither ids.json nor untranslated.txt; the texts missing today are named one by one in a baseline that can only shrink; tests cover it and it was seen red
- [x] #2 Written in the notes: which Teams build the app reads its texts from, and how many of the ids found exist there
- [x] #3 Written in the notes: how many of the missing texts have several ids whose translations differ, how each was settled, and the list of those left undecided; none is guessed. (The rule tried first was dropped: it was wrong for 33 of the 89 texts it decided. Each text was settled at its place in Teams' code.)
- [x] #4 Pages in German and in one right-to-left language are looked at in the running app
- [x] #5 Rust texts that reach tr() through a variable are counted and are in one of the lists
- [x] #6 Written in the notes, id by id: what becomes of the 8 ids of ids.json that Teams 26304 (the build the app reads) lacks, and of the 14 texts whose id is gone or reads differently in German in 26334
- [x] #7 The texts Teams' main tables have no wording for (410 on 2026-12-27) are searched once in Teams' other bundles (OneDrive, Loop, the recorder), counted and listed
- [x] #8 The missing texts that have a Teams id settled by the rule or by Teams' own code are in ids.json, no id that was there is changed and the build the app reads stays the same; the baseline names only the texts left undecided
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. A lint that names every text in neither list, with a baseline that only shrinks (#1209).
2. The missing texts whose Teams id is settled get it (#1228).
3. Rust texts behind variables and Teams' other bundles.
4. A look at the running app in German and in a right-to-left language.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The build (#2): the app loads its texts from the Teams build that desktop/i18n/teams_resources.json names, 26304.1207.5384.858 (62 languages, 41 files each). The ids were found in Teams 26334's English texts; 7 of the texts found have an id 26304 doesn't have, and stay on the lint's list. An id the loaded build lacks is skipped: English, no error.

The lint (#1): tools/lint/text_ids.py, in lint.sh py. Seen red with a new text in MeetView.qml, with a known text taken out of the baseline, and, on main itself, with four texts another pull request had just brought. It named 1,277 texts when it began.

Several ids (#3): of the texts with an id in Teams, 157 have several whose translations differ. A rule (the component that the text's own file takes most of its other texts from, at least twice as often as the next) decided 89 and left 68. All 157 were then looked up in Teams' own code: which id it asks for at the place that OST's text stands for. For 33 of the 89 the rule was wrong: 8 have another id, 21 have places that need different ids, for 4 the code gives no usable id. So the rule was dropped. 100 of the 157 have their id now; 57 stay on the lint's list:
Two places, two ids (45): "Call back", "Clear filter text", "Meet", "Upgrade", "Remove from calendar", "Open meeting chat", "Open privacy settings", "%1 %2 - %3", "Leave channel", "See read", "You won't see posts from the", "Link copied to clipboard", "Block this person?", "When you block someone, they can't see your status and …", "To delete this person, go to Settings > People > Blocked …", "Don't show posts from %1", "Saving your settings", "Intelligent call delegation is ready to answer your calls.", "Finish", "Manage column view", "Sync contacts", "Completed", "Remove reminder", "Try again later.", "(External)", "Sync", "Type a chat or channel", "Set your status to available", "Now chatting with %1", "Add a title", "%n members", "Set your status to away", "Set your status to be right back", "Set your status to busy", "Set your status to do not disturb", "We've run into an issue", "Photos", "Change profile picture", "RSVP", "Go to conversation", "Edit reminder", "Find a contact", "Edit name", "Blocked users", "Manage how people can find you".
Not settled (12): "Your microphone is unmuted" (Teams has two announcers, one id each); "Call with %1" (the code names none for our place, a list of calls to merge); "%1 - %2" (the code names none for our place); "%1 filter" (the code names none for our place); "Share channel" (the channel menu exists twice in Teams, chat list, context menu); "Call for" (only a harness mode uses it, for two kinds of call); "%1, %2 - %3" (the code names none for our place); "Focusing" (five components have it, OST shows it in all of them); "Status unknown" (the profile card names none in the code); "Request access" (Teams' own id for this place is English in every language); "Assign" (the code names none for our place); "New activity" (the code names none for our place).

Added (#8): 804 rows, no line of ids.json changed for it, same build. The list goes from 1,277 to 473: 409 have no text in Teams' main tables, 57 are undecided, 7 have no id in the build. Every new row was compared with all 62 languages of the build: no text missing, no placeholder missing or extra, no leftover tag (804 rows in 62 languages, 49,848 of 49,848).

Found on the way, in rows that were there before:
- messaging:k1gpt16py, k8x71szs5 (Bosnian), k5hlqlh91 (Italian), k69ip80jz (Maltese), kajtcnui4 (Hindi): the translation has the tag for a name around the wrong word, so OST showed the tag and no name. The loader leaves such a text in English now. In Teams' other bundles no row lacks a placeholder (483 files).
- messaging:kbsi59914, k77q4cs63, k1as6clxi: OST's texts named their placeholder ("{{duration}}"), a translation has it as %1, so "%1" stayed on screen in every language but English. Fixed; a test asks every row for %1, %2 and so on.
- messaging:kdn021txs (Hindi, Norwegian, Slovak, Thai, Turkish), channels:k7eiln3ne (Norwegian), extensibility:kcsg0cxni (Welsh): the translation has a placeholder the English text doesn't have, so OST shows English there. Left so.
- ids.json has 660 rows from Teams' other bundles (ids that begin with "x."), so the app can read those already.

Built so far (#1209): the lint check, tools/lint/text_ids.py, with its baseline (#1).
Built so far (#1228): the ids of 804 texts, the loader's check for a translation that lost a name, and the reasoning's time in every language (#2, #3, #8).
Built so far (with this record): 105 texts from Teams' other bundles and the work plan's place button (#7), Rust texts behind variables in the lint (#5), four corrected ids and the list of ids that Teams' newer build changes (#6). Still to come: the look at the running app (#4).

Teams' other bundles (#7): the 409 texts that Teams' main tables lack were searched in the other bundles Teams loads (75,113 English texts: OneDrive's file list and file picker, Outlook's calendar, Planner, Loop, the profile card, town halls, the player, the recorder, the camera, Teams Rooms). WebView2's own texts weren't searched. 119 are there word for word, 9 differ only in a capital or the last mark, 281 are nowhere and stay on the lint's list.

Settled, 106: 63 have one wording there, 42 have several and got the id their place asks for, 1 took Outlook's sentence (the place button of a day's work plan now also says the hours). The places were read in Outlook's calendar code (2,222 scripts) and OneDrive's (3,096). Read only from the texts around it: the four buttons of a For you card and "Folder upload" (their module isn't in those scripts), and the four texts of the profile card. Same sentence, but another place than OST's: "Choose an account" (Outlook's account choice), "Last modified %1" (a suggested file's tip), "Please do not provide any personal or sensitive information." (OneDrive's report form), "Previous week" (a chart's back arrow). "Open event" isn't used in the scripts. All 106 were compared in the 62 languages of the loaded build: no text missing, no placeholder missing or extra (6,572 of 6,572). The list goes from 473 to 367.

Left in English, 22, with what there is:
Whole sentences in Outlook where OST joins two pieces (CalendarView.qml, peekPerson): "%1 is following", "%1 tentatively accepted", "You're the organizer" and the lines made of them. Outlook's event card has x.owacal: G3XHL, Vc89sb (accepted), Gf4EFe (tentatively), GtTZcc (declined), nO0wlc (following), AAK4jd (no answer), jt5DAe (%1 of %2 accepted), InBgk, jW4uG, tEm85, GeSgNe, F6zdOc (the one invited).
Several wordings, and no code that names our place: "1 minute ago", "1 hour ago", "1 day ago" (x.odsp.fb.o:14333 oneMinuteAgoText, oneHourAgoText, oneDayAgoText, a date library's; x.owacal s$v1Hc, UDO7Md, kXtv1 and others); "%1h %2m" (x.odsp.fb.o:5758.c, x.owacal:sBFhN); "Canceling…" (x.odsp.fb.o:8249.f, x.owacal:VP9n6b); "Created %1" (x.owacal:KNu1ue, sNRFPd); "Expanded" (x.owacal:akpeKe, vfPFuc, x.odsp.fb.o:11057.o); "Uploading" (x.owacal:ERjnnb); "information" (x.odsp.fb.o:8514.infoButtonAriaLabel, x.owacal:dso8o); "Folders" (x.odsp.fb.i:1146.i; the pill itself says "Folder" in Teams' code, x.odsp.fb.o:4334.k).
Another place or another sense: "Chat with" (x.owacal:_VhKj; OST's is the first half of a heading), " channel." (half a sentence), "Channel Calendar" (x.roomremote:extensioncatalog_tabChannelCalendarName), "Forwarding…" (x.owacal:pFoA0 is a settings page), "PIN" (the hits are the verb), "Presenters from your org" (x.ve:k8nc8tic7, a label with a colon), "sent by %1" (x.owacal:d_o8cc, a sentence of its own).
Can't be used: the thanks after a report (x.roomremote:reportConcernTYDialogText_label has a link tag around its placeholder, which OST would show), "Today, %1" (only in Planner's bundle, which the app doesn't load).
Also seen: "+1 more event" would have x.owacal:ENVMB if the 1 were a placeholder (CalendarView.qml).

2026-12-28, #5 (Rust texts that reach tr() through a variable). Counted with the lint's own reader: four files have a tr() without a text in it. The settings' search index has 239 texts, all in a list already. failed_actions.rs and two calls in backend_chat.rs had 36 in no list; Teams has no wording for them, so they are in untranslated.txt now. Five of the search's headings were in no list either and have their id now (autosuggest, "Suggested messages" and so on). desktop/i18n/l10n.py reads all of these where they are written, and tools/lint/text_ids.py fails for a tr() of a variable it can't follow (seen red in a test).

#6, the 8 ids that Teams 26304 lacks. Seven are in Teams 26334 with the same English, so they get their translation when the build the app reads is raised, and stay as they are: calling:k59i43jis, calling:kdzubbgcr, chatList:k94kt28j2, chatList:k711uvhd7, calling:km795ahq, auth:kdgtq4yd1, auth:k2ho0aria. The eighth, virtualEvents:k9r23xlck ("Theming"), is in neither build: corrected to virtualEvents:k29x6dltk (event_theming_nav_title). Three more texts named an id neither build has at that place and are corrected: "Speaker" (calling:k9kmjq4tb, devices_title_speakers), "(You)" in the search's people (cut-off id), "We didn't find any matches." in the chat list (simpleCollab:k8nu2ki13).

#6, the ids that change in 26334: 27, not 14. 14 are gone there, 13 read differently in German. Nothing changes for a user while the app reads 26304; both lists are for the day the build is raised.
Gone, with an id of the same English, German and French in 26334:
extensibility:k8m3ktpln "%1 apps" -> teamsAndChannels:k8zjf0ti3
virtualEvents:k8wc3xn20 "Add a background image" -> webinar:k2fndvnme
chatList:k89zu534n "Be right back" -> 6 such ids, first desktop:k8do3pd8m
messaging:k15mf0zlo "Comfy" -> framework:k27y30axi, settings:kdcjd5vdc
messaging:k1rm7ejxr "Compact" -> framework:k2jba15qx
teamsAndChannels:k2bx5tpy1 "Get email address" -> channels:k1wg9ezty, teamsAndChannels:k54rxtrn3
messaging:k20jzofs8 "Just now" -> livePersonaCard:k5ly2dogc
calendar:k1ngrnvll "Meeting with %1" -> calling:kdws7npvr, meetingFlyout:k31c586w, svFlyout:k3wopouoe
virtualEvents:kcx3yokg5 "Presenters" -> 9 such ids, first broadcast:k7yz33pbr
files:k7gb89edx "Reset zoom" -> calling:kdh3a1sl3, framework:k3dupa0p0, lightbox:kcnte0wqb
messaging:k6e7f19sz "Stop transcription" -> calling:k7kijoa02, meetingCollaboration:k1dd4vf4k
calling:k9br3ov6a "Today" -> 4 such ids, first calendar:kchvit6yr
chatList:k8oky1565 (the note that your status message is showing) -> presence:k719st7r6
livePersonaCard:kaizvwslp (the same note) -> presence:k47ys67d4
Which one is right where there are several is read at the place in Teams' code when the build is raised.
Other German in 26334, the id stays: podcast:k16zjnflc, calling:kbui3zdhb, calling:k9qx8olwl, feedback:kadql8pc3, calling:k1y9gz2u1, framework:k5644ea7n, nova:k2mjpkpv, calling:kbjlgk6c8, calling:kdx8zg3pb (better or first translations of the same English); calling:kdnwuns27, calling:k3yy0bti0, calling:k2v3hxs42, calling:k952tp0sp (Teams changed the English too: "Call Monitor" became "floating window" and "Minimized meetings", so OST's English is to be looked at then).

#4: looked at in the running app on 2026-12-28, 13:43 to 13:46 UTC, on linuxlt (KDE Plasma, 1920x1080), without an account, in German, Polish and Arabic: Settings (General and Privacy), People, Meet, the plans page, the keyboard shortcuts, the report about a person, and a meeting's recap with and without a recording. 20 pictures for each language. The build was main of 2026-12-28 00:45 UTC with work that wasn't merged yet on top: the texts of TASK-1346, OneDrive's filter field (TASK-1313) and the recap window's pills and High contrast colors.
- The texts are translated. English is left where it has to be: OST's own sentences (Teams has none for them), "Topics" in Arabic (Teams' own Arabic has it in English), and "Meet", "Upgrade" and "Find a contact", which are among the texts left open above.
- Arabic is laid out from right to left on every page, the recap window and the dialogs included.
- The recap's pills never overlap in any of the three, with and without a recording, whichever is chosen.
Faults seen, none of them in the choice of a text; each gets a fix of its own:
- Longer words run out of their place: on the plans page over the card's edge (all three languages), in the shortcuts window "Apply" (German), in the report a reason (Polish), and there the link comes close to the buttons (German).
- In Arabic the hint of an empty field stands at the left end, while the icon and the cursor are on the right: the search on People, the filter in the shortcuts window, the details box of the report. The search in Settings is right.
- The low quotation mark that German, Polish and 14 more languages open a quotation with is drawn too far left, on the word before it. That comes from OST's font: the glyph's stored box, wrong already in Selawik, covers only the second of its two strokes.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
804 of the texts that stayed English in other app languages now come from Teams' own translations, and so do 106 more from Teams' other bundles. A lint check (tools/lint/text_ids.py) fails for every new text that is in neither list, texts in Rust included, so the list can't go out of date again. 57 texts whose place needs two ids or can't be settled stay named in its baseline (#1209, #1228 and #1241). Looked at in the running app in German, Polish and Arabic.
<!-- SECTION:FINAL_SUMMARY:END -->
