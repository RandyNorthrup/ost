---
id: TASK-1348
title: >-
  Texts for which Teams has more than one wording: each place gets the Teams id
  of its own place
status: In Progress
assignee:
  - '@ci-agent'
created_date: '2026-12-27T20:35:00Z'
updated_date: '2026-12-31T12:30:00Z'
labels:
  - desktop
  - bug
  - qml
  - rust
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams often has several string ids with the same English text whose translations differ. OST gives one id to a text (its English and its second argument), so every place that shows the text gets the same translation. Where Teams uses two ids for two places, one of them reads wrong in other languages, or the text has no id yet and stays English.

Found in TASK-1346 by reading Teams' own code for 157 such texts: 100 have one right id. 57 have none yet and stay in tools/lint/text-ids-baseline.txt: 45 stand at two or more places that need different ids, 12 aren't settled by the code.

The rows ids.json already had were partly chosen by a rule of l10n.py, not by looking at the place. The same kind of rule was wrong for 33 of 89 texts in TASK-1346, so some of these rows can be wrong too. Nobody has checked them.

An id is right when Teams' code asks for it at the place that OST's text stands for. Teams' translations stay out of the repository and out of pull requests; ids and OST's own English may be named.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The 45 texts whose places need different ids have a second argument in QML or Rust and a row per place in ids.json; they are out of the lint's baseline
- [ ] #2 Each of the other 12 undecided texts has its id, or is named in the notes with the reason why it has none
- [ ] #3 The rows ids.json had before TASK-1346 whose English has several ids in Teams are counted, and each is compared with the id Teams' code asks for at that place
- [ ] #4 The wrong ones among them are corrected, with the old and the new id in the notes
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Portion 1 (2026-12-28): 52 of the 57 undecided texts. Read in Teams 26334's code, the translations taken from the build the app loads (26304). Every row was compared in its 62 languages: no text missing, no placeholder missing or extra, no leftover tag (88 rows, 5,456 of 5,456), but for "Request access", see below.

Several ids, one per place (35), each named in the code as the second argument: "Call back" activity:kb7iz4dsi, calling:k24aw1bbh; "Clear filter text" activity:k6xrbr099, simpleCollab:kaml9yg1b; "Upgrade" framework:k1bcnngye, meetingOptions:k549odpe, premiumBenefits:k1jagupom; "Open privacy settings" calling:k7i01ka16, calling:kdxeuo2zy; "%1 %2 - %3" autosuggest:k70tpqct7, search:k7s07q8w2; "Leave channel" teamsAndChannels:k2ys3v6m8, teamsAndChannels:ka1wnkiw7; "See read" simpleCollab:k1ivbwsd0, simpleCollab:k3r2dzysl; "You won't see posts from the" discoverSurface:k373dst3, discoverSurface:ksjmnekd; "Call for" calling:k1jc8sxpz, calling:k5lz85z6g; "Link copied to clipboard" contacts:k8gh7vtlb, virtualConsumerEvents:k4n2phzbb; "Block this person?" contacts:kcr59srgj, messaging:kqqwsvf0; "When you block someone, they can't see …" contacts:k6ua0oq6j, messaging:k9oniq71o, virtualConsumerEvents:kbjokgy5h; "To delete this person, go to Settings > …" contacts:k8wfolyko, messaging:kaj2brzwp, virtualConsumerEvents:k197n69l5; "Don't show posts from %1" discoverSurface:k6q349s12, discoverSurface:k9k6ol0k8; "Saving your settings" calling:k914ajfjc, calling:ka9l1ee40; "Intelligent call delegation is ready to …" calling:k1mx6dsw2, calling:k4d0cyc53; "Finish" calling:kboskw0qr, calling:kdydi4svz; "Manage column view" jana:k3nmvuf4n, jana:kcccvkqyg; "Remove reminder" activity:kbx9m23e6, messaging:ky6l63oa; "Edit reminder" activity:k6iw3261p, messaging:kcaql7wek; "Try again later." messaging:k3b97m367, messaging:kdwbrz6gr; "(External)" messaging:k2zs4t471, peoplePicker:k4imp09fo; "Sync" contacts:k6n5p5c60, x.odsp.fb.o:4999.K; "Type a chat or channel" autosuggest:k96lbvm4g, messaging:k8fcupuzv; "Set your status to available" autosuggest:k963hmr6t, messaging:k3c1l7pb8; "Set your status to away" autosuggest:ka40wqd40, messaging:kce1ryr23; "Set your status to be right back" autosuggest:k68ekj1ha, messaging:k2tifkay5; "Set your status to busy" autosuggest:k9gkm95tb, messaging:kbqlhhjre; "Set your status to do not disturb" autosuggest:k6lw5kurq, messaging:k3700m48l; "%n members" channels:k5v6d7209_mf, teamsAndChannels:k9ag36v5v_mf; "Photos" extensibility:k2xihtnxr, x.odsp.fb.o:4334.p, x.odsp.fp.i:902.l; "Change profile picture" contacts:k58wxe50x, people:kcc1wsqr8; "Find a contact" contacts:k3wsharul, jana:kd1scwjgo; "Edit name" contacts:kbqr1s8nw, people:kb3g1k4uz; "Manage how people can find you" framework:k9mfpr29r, people:k4ek12lv2.

One id after all (14): "Meet" virtualConsumerEvents:kdsatkg2m; "Your microphone is unmuted" calling:ka1z3igbh; "%1 filter" search:kdpo9qyj9; "Share channel" teamsAndChannels:k1byvwddd; "Sync contacts" people:ka2zmdaan; "Focusing" nova:kagp5rk1; "Completed" simpleCollab:k7q33gz6j; "Status unknown" livePersonaCard:k9k4iznav; "We've run into an issue" contacts:k8dpxjz5w; "Go to conversation" activity:k988vwnsx; "Blocked users" people:k7h7rcij2; "Now chatting with %1" messaging:k4q38ll9c; "Request access" extensibility:kaexeevs1; "New activity" framework:kcu0xfwu0. "Meet": the app rail's entry has the app id of the page that names itself so. "Share channel" and the menu's "Leave channel": Teams' menu builder that serves the list row and the channel's header. "Your microphone is unmuted": the call window's own announcer (calling_mic_unmuted), as its mic button. "Focusing": the profile menu's word, since OST shows it only as your own status. "Request access": the app page's own id; it has no translation in any language yet, so it stays English until Teams has one. "New activity": the word of a badge without a count.

Built as Teams builds them (2): a custom date range is joined with " - " by Teams' code in every language, so it is no text to translate; a call to merge is a list entry with the header "Call with" (calling:k2xbdayse) and the call's name. "Organizer filter" is "%1 filter" with "Organizer" in it, so it is off the lint's list too.

Stays English (1): "Assign" (the key of a shortcut): Teams' two ids are for seats and for homework.

Still open, all in calendar pages another branch is changing (5): "Remove from calendar", "Open meeting chat", "Add a title", "RSVP", "%1, %2 - %3".

Found on the way: "Your microphone is muted", when announced, had the id of a notice's title (calling:k3sj8ulve); the announcement is calling:k5x0kstf2 now, the notice keeps the old one.

Built so far (#1645): portion 1, 52 of the 57 undecided texts, with their rows in ids.json. Portions 2 and 3 (texts that had another place's id) are built and follow in a pull request of their own; the calendar pages come last.
<!-- SECTION:NOTES:END -->
