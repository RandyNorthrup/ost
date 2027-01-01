---
id: TASK-1333
title: >-
  Recording for the voice profile and the speaker test's tone can hold the
  window for up to 3 seconds while the device opens
status: Done
assignee:
  - '@callbar-agent'
created_date: '2026-12-27T17:50:00Z'
updated_date: '2027-01-01T04:30:00Z'
labels:
  - audio
  - desktop
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Read in main's code on 2026-12-27, not measured; 0.6.9 has it too. Both open their device from a button's handler on the main thread and wait there until it is open, for up to 3 seconds (opened_in_time, src/calling/audio.rs):

- voice_capture_start (desktop/src/backend_calling.rs) for the voice profile's recording.
- The speaker test's tone (play_loop, src/calling/audio_test.rs), as its button is pressed and once the tone is downloaded.

A Bluetooth headset that switches to its call profile can take most of a second; a stopped or stuck sound server takes all three. The device lists' own wait is TASK-1211.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Starting either of them never holds the main thread for more than 200 ms with the sound server stopped
- [x] #2 A device that doesn't open in time is still said, as now
- [x] #3 A test with a device that opens late is red without the fix
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built so far (#1647) on task-1333-devices-open (8a18c5900d): the speaker test's tone, the microphone test, its level meter and the voice profile's recording open their device on a thread of its own (DeviceSlot, desktop/src/device_slot.rs), and the button returns at once.
- #2: a device that doesn't open is said as before: a_device_that_does_not_open_is_said, and tst_voice_capture_dialog.qml for the recording (Teams' text for the microphone).
- #3: a_late_device_holds_nobody, stopped_while_it_opens_it_closes_again_unsaid and another_start_takes_the_place_of_the_one_before. Three faults put back one at a time in a cloud run of 2026-12-28 each turned them red: waiting for the device in the button, keeping a device that opens after its stop, opening it under the lock.
- On main with #1270 (cloud run of 2026-12-31): 1920 desktop, 5311 engine and 157 video-effects tests, both clippy runs, the QML tests; the late-device tests 20 times.

- #1 measured with the real program against ost-mock-services (a cloud machine with PipeWire 1.6.2 and null devices, 2027-01-01, test mode --late-sound-test), a heartbeat of the main thread beside each press. Speaker test, microphone test and the voice recording, first with the sound server running, then with it frozen (three runs) and with it ended (three runs): the longest hold was 20 ms, and the three said their errors. The same program with the fault put back (the button waits for the device) held the main thread for 2022 and 2021 ms with the server frozen; with the server ended 19 ms, so only the frozen server shows the fault.
- Not measured: a real sound card or a Bluetooth headset that is slow by itself.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The speaker test, the microphone test with its level meter and the voice profile's recording open their device on a thread of its own, so the window stays usable when the sound server doesn't answer (#1647). Measured in the program: 20 ms at most with the server frozen or ended, 2.0 s with the fault put back.
<!-- SECTION:FINAL_SUMMARY:END -->
