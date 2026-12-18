---
title: Choose your microphone, speaker and camera
description: Set up your audio and video devices.
---

# Choose your microphone, speaker and camera

Open **Settings ▸ Devices** to choose your speaker, microphone and camera,
and to test them. During a call, **More (···) ▸ Settings ▸ Audio settings**
opens the audio choices.

## Headset call buttons

A USB headset's or speakerphone's own buttons (answer, hang up, mute) and
lights work in OST once it can read the headset's buttons. **Settings ▸
Devices ▸ Audio device button controls** says when it can't, and why.

- The .deb, .rpm and AUR packages set this up: plug the headset in again
  after installing OST.
- With the AppImage, run `sh packaging/install-hid-uaccess.sh` from the
  release download (it asks for your password; `--uninstall` undoes it),
  then plug the headset in again.
- The Flatpak also needs the device permission:
  `flatpak override --user --device=all io.github.RandyNorthrup.ost`, and
  the script above on your computer.

This gives the person signed in at the computer access to headsets and
speakerphones only, not to other devices such as keyboards.
