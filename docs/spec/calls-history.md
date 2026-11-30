# Calls app: header and History

What the Calls app's header and its History list show, and how a call with
a phone number appears there. OST draws them in `desktop/qml/CallsView.qml`.
The rows come from the call log stream (`48:calllogs`), read by
`src/api/chat.rs` (`call_history`, `call_records`).

The figures were measured in Teams 26304 with ost-test1, on 2026-11-29: the
desktop app on winpc (at 1.5x), and the same build's web client read over
CDP. Sizes are px at 1x.

## Header

- The emblem: 28 x 28, radius 3, brand fill (#5B5FC7), with the 20 px filled
  call glyph in white. It sits 20 in and 16 down in the 61 px header (Teams'
  `--vr-header-avatar-size`).
- "Calls": 18/700, line height 24, starting 16 after the emblem (a 12 gap,
  then the title's 4 padding).
- The **Personal** tab: a box 75 wide from 127. Its text is centred, and the
  3 px indicator (51 wide) sits at the header's bottom.

## History heading

- An accordion button 17 in from the pane, 36 tall. In its 20 px icon slot,
  CaretDown 20 filled (open) or CaretRight 20 filled (closed) is drawn at
  12. The triangle starts 25 into the pane.
- "History": 14/700, its text 44 into the pane.

## A row

- 51 tall in the desktop app (48 in the web client), with a 32 px picture, the name (14) and, under
  it, the direction (12, NeutralForeground3). The time or date and the
  duration are on the right.
- The name is Teams' `resolvedDisplayName`:
  - a group call: its chat's topic, else its people;
  - a 1:1 call: the other person.
- On hover the time is replaced by ··· (More actions) and, when you can call
  the person back, **Call**.

### A call with a phone number

The call log names the person by a `4:` MRI (`targetParticipant`
`{"id": "4:+18056971662", "displayName": null}`). Teams treats the person
as PSTN (`isPstn`), with trust level UNFAMILIAR, reason PSTN.

- **Name.** The number as Teams shows a number it holds: "+1 805-697-1662"
  for a North American number, else the number as given
  (`phone_audio::phone_display`). A caller-ID name in the log is kept.
- **Picture.** Teams' picture for a number: the Person 20 glyph, white, on
  mediumturquoise (#48D1CC). The picture is the same for every number and
  theme. The glyph is 20/32 of the circle (a `data:` SVG, viewBox
  -6 -6 32 32).
- **Trust indicator.** The filled person-warning 16 glyph
  (`people-error-16-filled`) in NeutralForeground3, 4 after the name and
  centred on it. The row's accessible name reads "+1 805-697-1662 External
  unfamiliar, Outgoing, …".
- **Call** on hover only with PSTN calling (Teams' `isPstnCallingAllowed`).
  Call and Call back dial the number as the dial pad does
  (`backend.callPhoneNumber`).

## The row's ··· menu

Teams' order (call history row menu `jt`):

1. Call back: a 1:1 call, not yourself. A phone number needs PSTN calling.
2. Chat: not on a phone number (no SMS chats).
3. Remove from view.
4. Add to speed dial: a 1:1 call, not yourself.
5. Add contact: when they aren't a contact.
6. Block, or Unblock once the number is on your block list: phone numbers
   only.
7. Report call.

So a phone number's menu is Call back | Remove from view | Add to speed dial
| Add contact | Block | Report call.

Add contact on a phone number opens the Add contact form with the number
in Phone ("+1 805-697-1662"), as Teams' contact editor does.

Block and Unblock change Teams' block list, the same one as Settings ▸
Privacy ▸ Blocked contacts: `POST {mt}/beta/userSettings/blocklist/manage`
with `{"add": [mri]}` or `{"remove": [mri]}`. OST reads the list when the
app shows. After an accepted change it updates its own copy, as Teams does
(the service can return the old list for a while). A failure is only
logged, as in Teams. Teams and OST share the list: a number blocked in one
reads as blocked in the other (checked live in both directions).

## Details

A row's Details pane (Teams' history item summary) has:

- The picture: 70, at 20, 61.
- The name: 14/700, 23 after the picture, centred on it with whatever is
  under it.
- For a phone number, the **External** badge 4 under the name and 4 in:
  - 24 tall, radius 4, filled NeutralForeground3;
  - the 16 px glyph 4 in, "External" 12/600 4 after it, 6 after the text;
  - its accessible name is "External unfamiliar".
- The buttons, 32 x 32 from 20, 141: Show conversation, View organization (a
  1:1 call), Video call and Audio call. A phone number has only Audio call
  enabled. The others are drawn disabled (#BDBDBD).
- Send a quick message: 183 down, the box 285 wide, Send at its end. A phone
  number has none.
- The divider: 22 under the quick message box, or 21 under the buttons
  without one. The call's timeline card is 23 under the divider.

## Report a concern

For a phone number not yet blocked (Teams' `showBlockCheckbox`), the dialog
adds a **Block** checkbox:

- 24 under the character counter, 32 tall.
- The 16 px box is 8 in, with a 1 px NeutralForeground3 border and radius 2.
- The label is 14, NeutralForeground3, with its text 12 after the box.
- The notice is 28 under the checkbox.

With Block ticked, Report sends the report (middle tier `beta/reports`) and
then blocks the number. The call card names the number with its trust
glyph.

## Harness

`--calls-pstn-test --shots=<dir>` logs `CALLS pstn` lines:

- the header's geometry;
- the phone row and its menu;
- Details' name, badge and buttons;
- the report dialog's Block.

It captures `pstn-*.png` and never sends a report. Further options:

- `--calls-pstn-block` also blocks the number from the menu, checks that
  the menu reads Unblock, and unblocks it.
- `--calls-pstn-block-only` stops once the number is blocked.
- `--calls-pstn-unblock` only unblocks it.
- `--calls-pstn-contact` captures the Add contact form.
