---
title: Fix audio and video problems
description: When people can't hear or see you.
---

# Fix audio and video problems

- Check **Settings ▸ Devices**: the right microphone, speaker and camera,
  and that the test works.
- In a call, **More (···) ▸ Settings ▸ Audio settings** switches devices.
- Check that you're not muted (the **Mic** button), and that your system's
  sound settings aren't muting OST.
- Sharing your screen needs your desktop's screen-sharing portal
  (xdg-desktop-portal with your desktop's backend).
- With the .deb for Ubuntu 26.04, OST can in rare cases close by itself
  when it starts or when a sound device is added or removed, more easily
  with many sound devices. The fault is in Ubuntu's Qt 6.10.2. OST's
  AppImage brings a newer Qt that doesn't have it.
- Still stuck? Right-click OST's icon in the system tray and select
  **Help ▸ Collect Support Files**, then **Report a problem**.
