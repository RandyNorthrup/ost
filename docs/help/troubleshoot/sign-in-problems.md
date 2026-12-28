---
title: Fix sign-in problems
description: When OST asks you to sign in again.
---

# Fix sign-in problems

- If OST shows Microsoft's sign-in page again, sign in as in **Sign in to OST**.
- If the sign-in page stays empty below OST's title bar, your graphics
  driver may not be able to show web pages in OST. This happens mostly under
  WSL on Windows. Start OST from a terminal like this (with the AppImage, its
  file name in place of `ost-desktop`):
  `QTWEBENGINE_CHROMIUM_FLAGS=--disable-gpu-compositing ost-desktop`.
  OST 0.6 and earlier need this each time. Later versions notice such a
  driver and do it by themselves.
- OST keeps its sign-in in your system's keyring. Make sure a keyring
  service (such as GNOME Keyring or KWallet) is running and unlocked.
  Without one, OST keeps you signed in only until it quits, and
  **Settings ▸ Accounts and orgs** says so. There you can turn on **Stay
  signed in without a keyring** to keep the sign-in in a file only you can
  read instead; a keyring protects it better, and OST moves your sign-in
  there once one works.
- Signing out clears OST's web data too, so OST restarts and the next
  sign-in starts fresh: pick your account again.
- A personal account renews its sign-in by itself. If Microsoft no longer
  accepts it, OST shows the sign-in page again: sign in with the same
  account.
- "Multiple personal accounts aren't supported in Teams yet." means another
  personal account is already signed in to OST on this computer. Sign out of
  that one first, or use **Open Teams on the web**.
- If your organisation requires a compliant device or blocks
  third-party clients, ask your IT admin.
